#!/usr/bin/env python3
"""api_gate: money-spending API keys are blocked by default. / お金が出ていく API を、既定で止める門番と台帳。

Idea / 考え方: each paid key has an "OK flag" (an environment variable). Your code asks this gate before using the key.
  The gate lets it through only while the flag is on. Free keys are not gated.
  お金が出る鍵ごとに「許可の旗」(環境変数)を決め、鍵を使う前に必ずここを通す。旗が立っているときだけ通す。無料の鍵は通さない。
  旗が立っている = 値が空・0・no・off・false 以外(大文字小文字と前後の空白は区別しない)。
  A flag is on unless its value is empty, 0, no, off or false (case and surrounding spaces ignored).
  A paid key is blocked if its flag name is missing, empty, the name of any key in the ledger, or shared with another paid key.
  有料の台帳にあって、旗の名前が無い・空・台帳のどれかの鍵と同じ名前・ほかの有料の鍵と共用、の鍵は止める。

3 kinds / 3つの分け方:
  free / 無料      … nothing paid, no way to pay. Over the quota it just stops. / 払う口が無い。枠を超えたら止まるだけ
  prepaid / 前払い … only what you deposited. Stops when empty. Not free. / 入金した分だけ。尽きたら止まる。無料ではない
  postpaid / 後払い … billed afterwards. Unbounded unless you set a cap. Most dangerous. / 使った分だけ後から請求。上限を決めない限り青天井

Usage / 使い方:
  python3 api_gate.py             # show the ledger / 台帳を見る
  python3 api_gate.py --selftest  # self test (exit 0 = pass, non-zero = fail) / 自己検査(不合格なら終了コードが0以外)
  In your code / 呼ぶ側:  from api_gate import 使ってよいか, 鍵
    if 使ってよいか("EXAMPLE_API_KEY"): ...      # True/False
    value = 鍵("EXAMPLE_API_KEY", "用途")          # value if allowed, else "" and a message on stdout

Edit the ledger (有料の鍵 / 無料の鍵) below to your own keys. The entries are examples only. / 下の台帳は雛形。自分の鍵に書き換えて使う。
The gate itself writes no files; output goes to stdout only (Python may still create __pycache__ on import). / 門番そのものはファイルを書かない。出力は標準出力だけ(import の時に Python が __pycache__ を作ることはある)。
On Windows, key and flag names are compared without case, like environment variables. / Windows では鍵と旗の名前を、環境変数と同じく大文字小文字を区別せずに比べる。
Limit / 限界: it only stops code that asks the gate. A script that reads the key directly is not stopped. / 門番を通らずに鍵を直接読む処理は止められない。
"""
from __future__ import annotations

import os

# 3 kinds: free / prepaid / postpaid (see the top). Keep them apart in the ledger: mixing them reverses the size of the risk.
# 3つに分ける:無料 / 前払い / 後払い。台帳では必ず分けて書く(混ぜると、リスクの大きさが逆になる)。
#
# Ledger: only keys that spend money. Each entry: name -> {旗, 払い方, 費用, 決定, 門番}
# 台帳:お金が出ていく鍵だけ。(旗=許可の旗の環境変数名 / 払い方 / 費用 / 決定=決まっていること / 門番=この鍵を通す道具)
有料の鍵 = {
    "EXAMPLE_API_KEY": {
        "旗": "EXAMPLE_OK",
        "払い方": "🟡 前払い(残高制)",
        "費用": "従量課金の例。残高が尽きたら止まる=青天井にはならない",
        "決定": "例:承認した用途だけで使う。ほかは許可したときだけ",
        "門番": "例:your_tool.py(EXAMPLE_OK=1 のときだけ送る)",
    },
    "EXAMPLE_POSTPAID_KEY": {
        "旗": "EXAMPLE_POSTPAID_OK",
        "払い方": "🔴 後払い(使った分だけ後から請求)",
        "費用": "従量課金の例。上限を決めない限り青天井。使う前に上限を決める",
        "決定": "例:1回ごとに本数と見込み額を決めてから旗を立てる",
        "門番": "例:your_other_tool.py",
    },
}

# Free keys: this gate does not stop them. "Free" does not mean "no limit".
# 本当に無料の鍵:この門番は通さない。「無料」は「上限が無い」ではない。
無料の鍵 = {
    "EXAMPLE_FREE_TOKEN": "無料の例(1日の上限あり)",
}


_止まる値 = ("", "0", "no", "off", "false")


def _旗が立っているか(旗) -> bool:
    """旗の環境変数が立っているか。前後の空白を除き、大文字小文字を区別せず、空・0・no・off・false は立っていない。"""
    if not isinstance(旗, str) or not 旗:
        return False
    return os.environ.get(旗, "").strip().lower() not in _止まる値


def _名(名前: str) -> str:
    """鍵・旗の名前を、環境変数と同じ規則で比べる形に。Windows は環境変数の名前の大文字小文字を区別しない。"""
    return 名前.upper() if os.name == "nt" else 名前


def _台帳の項目(鍵名: str):
    """有料の台帳から、この鍵名に当たる項目を探す。(見つかった数, 項目)。"""
    当たり = [有料の鍵[k] for k in 有料の鍵 if isinstance(k, str) and _名(k) == _名(鍵名)]
    return len(当たり), (当たり[0] if len(当たり) == 1 else None)


def _旗の名前(e):
    """項目の旗の名前。使えない旗なら None = 止める。
    使えない旗 = 無い・空・有料か無料の台帳の鍵と同じ名前(鍵を置いただけで許可になる)・ほかの有料の項目と同じ旗(鍵ごとに止められない)。"""
    旗 = e.get("旗") if isinstance(e, dict) else None
    if not isinstance(旗, str) or not 旗:
        return None
    if any(isinstance(k, str) and _名(k) == _名(旗) for k in list(有料の鍵) + list(無料の鍵)):
        return None
    同じ旗 = [x for x in 有料の鍵.values() if isinstance(x, dict) and isinstance(x.get("旗"), str) and _名(x["旗"]) == _名(旗)]
    if len(同じ旗) > 1:
        return None
    return 旗


def _判定(鍵名: str) -> bool:
    数, e = _台帳の項目(鍵名)
    if 数 == 0:
        return True    # お金が出る鍵の台帳に無い鍵は素通し
    if 数 > 1:
        return False   # 名前の比べ方で重なる項目が2つ以上ある=設定の誤り。止める
    return _旗が立っているか(_旗の名前(e))   # 旗が使えなければ止める


def 使ってよいか(鍵名: str) -> bool:
    """お金が出ていく鍵を使ってよいか。台帳に無い鍵は True(素通し)。台帳にあって旗が使えない鍵は False。"""
    return _判定(鍵名)


def 鍵(鍵名: str, 用途: str = "") -> str:
    """許可されていれば環境変数の値を返す。されていなければ空文字。

    ⚠️ 空文字を返すのは、呼び出し側が「鍵が無い」と同じ扱いで素通りできるようにするため。
       例外にすると、定時の処理ごと止まる。空なら API を呼ばずに飛ばすこと。
    """
    if not _判定(鍵名):
        数, e = _台帳の項目(鍵名)
        e = e if isinstance(e, dict) else {}
        名 = f"({用途})" if 用途 else ""
        旗 = _旗の名前(e)
        if 数 > 1:
            案内 = " 台帳に同じ名前とみなされる項目が2つ以上あります"
        elif 旗:
            案内 = f" 通すときは {旗}=1 を立ててください"
        else:
            案内 = " 台帳のこの鍵の旗(環境変数の名前)が無い・鍵の名前と同じ・ほかの有料の鍵と共用、のどれかです"
        print(f"   ⛔ {鍵名} は使いません{名}。{e.get('決定', '')}{案内}")
        return ""
    return os.environ.get(鍵名, "")


def 台帳を見せる() -> None:
    print("■ お金が出ていく鍵(使う前に必ず許可を取る)\n")
    for k, e in 有料の鍵.items():
        e = e if isinstance(e, dict) else {}
        旗 = _旗の名前(e) or "(使えない旗=止める)"
        立 = "🟢 立っている" if _判定(k) else "⛔ 止まっている"
        入 = "あり" if os.environ.get(k) else "鍵が未設定"   # 有無だけ。値は出さない
        print(f"  {k}")
        print(f"     払い方     : {e.get('払い方', '?')}")
        print(f"     いまの状態 : {立}(旗 {旗})/ 鍵 {入}")
        print(f"     費用       : {e.get('費用', '?')}")
        print(f"     決まっている: {e.get('決定', '?')}")
        print(f"     門番       : {e.get('門番', '?')}\n")
    print("■ 無料の鍵(この門番は通さない)\n")
    for k, v in 無料の鍵.items():
        print(f"  {k:24} {v}")
    print("\n⚠️ 「無料」は「上限が無い」ではありません。")
    print("⚠️ そして「無料で使える」と「課金した分までは使える」は別のことです。")
    print("   無料   = 1円も払っていない。払う口も無い")
    print("   前払い = 入金した分だけ。尽きたら止まる。無料ではない")
    print("   後払い = 使った分だけ請求。上限を決めない限り青天井")


def _selftest() -> int:
    import contextlib, io
    names = {"有料": "EXAMPLE_API_KEY", "旗": "EXAMPLE_OK", "無料": "EXAMPLE_FREE_TOKEN"}
    saved = {k: os.environ.get(k) for k in (names["旗"], names["有料"], names["無料"])}
    fails = []

    def check(label, got, want):
        good = got == want
        print(f"  {'OK ' if good else 'NG '} {label}: {got!r}")
        if not good:
            fails.append(label)

    try:
        os.environ["EXAMPLE_API_KEY"] = "dummy-value"
        for 値, 期待 in ((None, False), ("", False), ("0", False), ("no", False), ("off", False), ("OFF", False), (" false ", False), ("1", True), ("yes", True)):
            if 値 is None:
                os.environ.pop(names["旗"], None)
            else:
                os.environ[names["旗"]] = 値
            check(f"旗={値!r} → 使ってよいか", 使ってよいか(names["有料"]), 期待)
        os.environ.pop(names["旗"], None)
        with contextlib.redirect_stdout(io.StringIO()):
            got = 鍵(names["有料"], "試験")
        check("旗なしで 鍵() は空", got, "")
        os.environ[names["旗"]] = "1"
        check("旗ありで 鍵() は値を返す", 鍵(names["有料"]), "dummy-value")
        check("無料の鍵は素通し", 使ってよいか(names["無料"]), True)
        check("台帳に無い鍵は素通し", 使ってよいか("NOT_IN_LEDGER"), True)
        有料の鍵["SELFTEST_NO_FLAG_KEY"] = {}
        try:
            os.environ["SELFTEST_NO_FLAG_KEY"] = "dummy"
            check("台帳にあって旗が無い鍵は止める", 使ってよいか("SELFTEST_NO_FLAG_KEY"), False)
            with contextlib.redirect_stdout(io.StringIO()):
                got = 鍵("SELFTEST_NO_FLAG_KEY")
            check("台帳にあって旗が無い鍵の 鍵() は空", got, "")
        finally:
            有料の鍵.pop("SELFTEST_NO_FLAG_KEY", None)
            os.environ.pop("SELFTEST_NO_FLAG_KEY", None)
        有料の鍵["SELFTEST_SELF_FLAG_KEY"] = {"旗": "SELFTEST_SELF_FLAG_KEY"}
        try:
            os.environ["SELFTEST_SELF_FLAG_KEY"] = "dummy"
            check("鍵そのものを旗にした鍵は止める", 使ってよいか("SELFTEST_SELF_FLAG_KEY"), False)
            os.environ[names["旗"]] = "1"
            有料の鍵["SELFTEST_SELF_FLAG_KEY"] = {"旗": names["有料"]}
            check("ほかの有料の鍵を旗にした鍵は止める", 使ってよいか("SELFTEST_SELF_FLAG_KEY"), False)
        finally:
            有料の鍵.pop("SELFTEST_SELF_FLAG_KEY", None)
            os.environ.pop("SELFTEST_SELF_FLAG_KEY", None)
        os.environ[names["無料"]] = "dummy"
        os.environ.pop(names["旗"], None)
        有料の鍵["SELFTEST_FREE_FLAG_KEY"] = {"旗": names["無料"]}
        try:
            check("無料の鍵を旗にした鍵は止める", 使ってよいか("SELFTEST_FREE_FLAG_KEY"), False)
        finally:
            有料の鍵.pop("SELFTEST_FREE_FLAG_KEY", None)
            os.environ.pop(names["無料"], None)
        os.environ[names["旗"]] = "1"
        有料の鍵["SELFTEST_SHARED_FLAG_KEY"] = {"旗": names["旗"]}
        try:
            check("旗を共用した鍵は止める(後から足した側)", 使ってよいか("SELFTEST_SHARED_FLAG_KEY"), False)
            check("旗を共用した鍵は止める(元の側)", 使ってよいか(names["有料"]), False)
        finally:
            有料の鍵.pop("SELFTEST_SHARED_FLAG_KEY", None)
        for 値, 表示 in (("0", "止まっている"), ("off", "止まっている"), ("1", "立っている")):
            os.environ[names["旗"]] = 値
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                台帳を見せる()
            line = [l for l in buf.getvalue().splitlines() if "旗 EXAMPLE_OK" in l]
            check(f"一覧の表示 旗={値!r}", bool(line) and 表示 in line[0], True)
    finally:
        for k, v in saved.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v
    print(f"\n{'自己検査 通過 (selftest passed)' if not fails else '自己検査 不合格 (selftest FAILED): ' + ', '.join(fails)}")
    return 1 if fails else 0


if __name__ == "__main__":
    import sys
    if "--selftest" in sys.argv:
        sys.exit(_selftest())
    台帳を見せる()
