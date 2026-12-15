# api_gate — お金が出る API の鍵を、既定で止める門番

[English](README.md)

スクリプトと「使うとお金が出る API の鍵」のあいだに置く、小さなコマンドと Rust のライブラリです。**台帳に載せた**お金が出る鍵は、その鍵の **許可の旗**(環境変数)が立っている間だけ渡します。旗が立っていなければ、スクリプトには空の文字と1行の知らせが返り、鍵が無いのと同じ扱いになります。台帳に載っていない鍵は素通しです。下の完成品に入っているのは例の項目だけなので、自分の鍵を守るには、台帳を書き換えて組み直してください([はじめ方](#はじめ方))。

**Rust 製。実行ファイル1本で、入れておく実行環境(Python など)は要らず(Windows 版は C のランタイムを実行ファイルに組み込んであります)、依存もなく、速い:測ったところ、起動から終わりまでが以前の Python 版の約半分でした。測り方は下のほうに書きました。**

完成品は [Releases](https://github.com/yasu-ai-jp/api_gate/releases) にあります。

| 環境 | ファイル |
|---|---|
| macOS(Apple シリコン) | `api_gate-macos-arm64` |
| macOS(Intel) | `api_gate-macos-x86_64` |
| Linux(x86_64) | `api_gate-linux-x86_64` |
| Windows(x86_64) | `api_gate-windows-x86_64.exe` |

1行で入れる(macOS arm64 の例。自分の環境のファイル名に変えてください)。まず一時ファイルに落とし、落とせた後でだけ `~/.local/bin/api_gate` を置き換えるので、落とすのに失敗しても今の版は残ります:
```bash
t=; d=~/.local/bin; mkdir -p "$d" && [ ! -d "$d/api_gate" ] && t=$(mktemp "$d/.api_gate.XXXXXX") && curl -fsSL https://github.com/yasu-ai-jp/api_gate/releases/latest/download/api_gate-macos-arm64 -o "$t" && chmod 755 "$t" && mv -f "$t" "$d/api_gate" || { [ -n "$t" ] && rm -f "$t"; false; }
```
Windows(PowerShell)。`%LOCALAPPDATA%\api_gate` に、同じように慎重に置きます:
```powershell
$d="$env:LOCALAPPDATA\api_gate"; New-Item -ItemType Directory -Force $d -ErrorAction Stop | Out-Null; $t=Join-Path $d ("api_gate." + [guid]::NewGuid() + ".tmp"); try { Invoke-WebRequest https://github.com/yasu-ai-jp/api_gate/releases/latest/download/api_gate-windows-x86_64.exe -UseBasicParsing -OutFile $t -ErrorAction Stop; if (Test-Path -LiteralPath (Join-Path $d "api_gate.exe") -PathType Container) { throw "api_gate.exe is a folder" }; Move-Item -LiteralPath $t -Destination (Join-Path $d "api_gate.exe") -Force -ErrorAction Stop } finally { Remove-Item -LiteralPath $t -ErrorAction SilentlyContinue }
```
そのあと、`~/.local/bin`(macOS/Linux)または `%LOCALAPPDATA%\api_gate`(Windows)を `PATH` に足すか、フルパスで動かしてください。動くか確かめる(これは完成品で、例の台帳しか知りません):
```bash
~/.local/bin/api_gate --selftest          # Windows: & "$env:LOCALAPPDATA\api_gate\api_gate.exe" --selftest
```

- この道具自身は通信しない。門番そのものはファイルを書かない(出力は標準出力と標準エラー出力だけ)
- 人が見ていない間に動くスクリプト(定時の処理・AI エージェント)が、うっかりお金を使わないための物
- 置き場は指定どおりに使います。`~/.local/bin`(または `%LOCALAPPDATA%\api_gate`)がリンクやジャンクションなら、その先に書きます
- 1行で入れる手順は、置き場を調べてから置き換えるまでが2つの別の操作なので、実行している間に別の人が置き場を差し替えるのは防げません。自分だけが書けるフォルダに置いてください

## なぜ
定時の処理や AI エージェントは、鍵を環境変数から読みます。お金が出る鍵がそこにあれば、どの処理からでも使えてしまい、請求はあとから来ます。`api_gate` は逆にします。台帳に載せたお金が出る鍵は **立てない限り止まっている**。鍵ごとに、使うつもりの回だけ立てます。(台帳に載っていない鍵は止めません。)

## 鍵の3つの分け方
台帳では必ず分けて書きます。混ぜると、リスクの大きさが逆になります。

| 分け方 | 中身 | 門番 |
|---|---|---|
| 無料 | 1円も払っていない。払う口も無い。枠を超えたら止まるだけ | 素通し(旗は不要) |
| 前払い | 入金した分だけ。尽きたら止まる。無料ではない | 止める(台帳に載せた時) |
| 後払い | 使った分だけ後から請求。上限を決めない限り青天井。いちばん危ない | 止める(台帳に載せた時) |

## 入れ方
1. 自分の環境用のファイル(このページの先頭の表)を落とす。macOS と Linux では、落としたファイルに実行権限が無いので `chmod +x` をして、置き場のフォルダを作って、名前を `api_gate` にして移す(`mkdir -p ~/.local/bin && mv api_gate-macos-arm64 ~/.local/bin/api_gate`)。Windows ではフォルダを作り(`New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\api_gate"`)、`api_gate-windows-x86_64.exe` を `%LOCALAPPDATA%\api_gate\api_gate.exe` に移す(名前を `api_gate.exe` にします)。macOS でブラウザから落としたファイルは隔離され、この実行ファイルは Developer ID の署名も公証もしていないので、開けないことがあります。上の1行で入れる(curl は隔離しません)か、信用できるファイルなら `xattr -d com.apple.quarantine ファイル名` で自分で印を外してください。
2. または自分で組む(Rust 1.78 以上):
   ```bash
   git clone https://github.com/yasu-ai-jp/api_gate && cd api_gate
   cargo build --release
   ./target/release/api_gate --selftest         # Windows: .\target\release\api_gate.exe --selftest
   # 完成品とは別の名前で写す(下の「写しは2つ、名前も2つ」を見る)
   mkdir -p ~/.local/bin && install -m 755 target/release/api_gate ~/.local/bin/api_gate-mine
   # Windows: New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\api_gate" -ErrorAction Stop | Out-Null; Copy-Item -Force .\target\release\api_gate.exe "$env:LOCALAPPDATA\api_gate\api_gate-mine.exe" -ErrorAction Stop
   ```
   (`cargo install --git https://github.com/yasu-ai-jp/api_gate` でも入りますが、入るのは例の台帳だけです。)

台帳は実行ファイルの中に組み込まれています(次の節)。自分の鍵を使うには、台帳を書き換えて自分で組み直してください。落としたままの実行ファイルは、例の項目しか知りません。

**写しは2つ、名前も2つ(更新で例の台帳が戻らないように)。** 完成品は `~/.local/bin/api_gate`(Windows は `%LOCALAPPDATA%\api_gate\api_gate.exe`)。1行で入れる時の置き場です。**自分の台帳で組んだ物は、別の名前 `~/.local/bin/api_gate-mine`(Windows は `%LOCALAPPDATA%\api_gate\api_gate-mine.exe`)に置きます**(上の組む手順のとおり)。自分で組んだ物を `api_gate` の上に写さないでください。更新のために1行で入れる手順をもう一度動かすと、例の台帳の物に置き換わり、自分の鍵が素通しになります。下の例は、すべて `api_gate-mine` をフルパスで動かします。ただの `api_gate` は、`PATH` の前のほうにある別の写しを動かすことがあり(`which -a api_gate` で確かめる。Windows は `where.exe api_gate`)、例の台帳の写しが動くと、自分の鍵が素通しになるからです。写したら `~/.local/bin/api_gate-mine`(引数なし)を動かして、自分の鍵が一覧に出ることを確かめてください。新しい版が出て組み直した時も、`api_gate-mine` への写しをやり直します。

## はじめ方
1. 書き換える前に1回、自己検査:`~/.local/bin/api_gate --selftest`(完成品。終了コード 0 = 合格)。例の有料の鍵と旗(`EXAMPLE_API_KEY`・`EXAMPLE_OK`)で門番を確かめるので、その例を消した後は不合格になります。検査はメモリ上に作った環境変数のコピーで動くので、自分の環境変数は読みも書き換えもしません
2. `src/lib.rs` の上のほうの台帳(`PAID_KEYS`・`FREE_KEYS`)を自分の鍵に書き換えて、組み直す。入っているのは例だけです。鍵と旗の欄には環境変数の名前だけを書き、鍵の値は費用・決定などのメモ欄にも書かないでください。書き換えたら組み直し(`cargo build --release`)、できた物を「入れ方」のとおり `~/.local/bin/api_gate-mine` に写します
3. 台帳とどの旗が立っているかを見る:`~/.local/bin/api_gate-mine`(有料の鍵は「あり/未設定」だけを出し、値は出しません。無料の鍵は名前とメモだけ)

## シェルや Rust 以外の言語から使う
`api_gate key 鍵の名前 [用途]` が、Rust で書いていない処理のための門です。

この呼び出しの前後は、シェルの実行トレース(`set -x`・`bash -x`)を切ってください。トレースが鍵の値を標準エラー出力(とそのログ)に出してしまい、`api_gate` には防げません。

```bash
set +x                          # ここではシェルの実行トレースを切る:`set -x` / `bash -x` だと、シェルが値を標準エラー出力(とそのログ)に出す
gate=~/.local/bin/api_gate-mine # 自分で組んで、ここに写した物(「入れ方」を見る)
value=$("$gate" key EXAMPLE_API_KEY "夜のまとめ") && status=0 || status=$?
if [ "$status" -eq 1 ]; then
  exit 0                 # 止めた: この回は飛ばす
elif [ "$status" -ne 0 ]; then
  exit "$status"         # 入っていない(127)・引数の誤り(2)・出力の失敗(3):隠さない
fi
[ -n "$value" ] || exit 0   # 許可されていて鍵が未設定の時も飛ばす
```

「止めた」を表すのは終了コード 1 だけです。ほかの 0 以外は、道具やその設定の失敗なので、この例は呼び出し元に返します。`$(...)` は値の末尾の改行を消すので、この例は末尾が改行でない鍵(ふつうの API の鍵はそうです)向けです。

| 結果 | 標準出力 | 標準エラー出力 | 終了コード |
|---|---|---|---|
| 許可されていて鍵がある | 値 | – | 0 |
| 許可されていて鍵が未設定 | (なし) | – | 0 |
| 止めた | (なし) | 1行の知らせ | 1 |
| 鍵の名前が無い・空・`=` を含む(変数の名前だけを渡す。`名前=値` は渡さない。知らせに渡した中身は出さない)、または名前・用途が UTF-8 でない | (なし) | 使い方 / 知らせ | 2 |
| 出力を書けなかった(閉じたパイプなど)、または Windows で標準出力のハンドルが無い・値が正しい Unicode でない | (なし。値の一部が出ていたら捨てる) | 値を含まない知らせ | 3 |

このコマンドだけは、働きとして鍵の値を、改行を1つ付けて出します。Unix では、UTF-8 でない値もバイトのまま書きます。Windows では UTF-8 で書き、正しい Unicode でない値は書かずに終了コード 3 にします。標準エラー出力に書けなくても、終了コードは変わりません。台帳の表示と `--selftest` も、出力を書けなければ終了コード 3 です。ほかの出力に値は出ません。`key` は最初の引数だけで決まるので、用途に `--selftest` と書いても、ただの文字です。用途は止めた時の知らせに出る(用途の中の改行は `\n` と書き直します)ので、秘密は書かないでください。

1回だけ立てて動かす:
```bash
EXAMPLE_OK=1 your_tool
```
この回から起動した子のプロセスにも、旗は引き継がれます。

旗は、空・`0`・`no`・`off`・`false` 以外の値なら **立っている** とみなします(大文字小文字と前後の空白は区別しないので、`OFF`・` False ` も止まっている)。`1`・`yes`・`disabled` など、それ以外の値はすべて **立っている** になります。
お金が出る鍵の台帳に無い鍵は、素通しです。台帳にあって、旗の名前が無い・空・台帳のどれかの鍵(有料・無料)と同じ名前・ほかの有料の鍵と共用、の鍵は止めます。**有料の鍵ごとに、鍵とは別の名前の旗を1つずつ**付けてください(鍵を置いただけで許可になる・1つの旗で何本も許可になる、を防ぐため)。
Windows では、環境変数と同じく名前の大文字小文字を区別せずに比べます(区別しないのは ASCII の英字だけです)。**台帳の鍵と旗の名前は ASCII だけにしてください。** 組み込みの表に ASCII 以外の名前があると組めません。実行時に作った台帳では、有料の鍵を全部止めます。Windows では、ASCII 以外の文字を含む鍵の名前を聞かれた時も止めます(Windows が ASCII の名前と同じ変数とみなすことがあるため)。大文字小文字だけが違う有料の項目が2つあると、設定の誤りとして止めます。まったく同じ名前の項目が2つある時も止めます。

## Rust のライブラリとして使う
```toml
[dependencies]
api_gate = { git = "https://github.com/yasu-ai-jp/api_gate" }
```
```rust
use api_gate::{is_allowed_with, key_with, Entry, Ledger, SystemEnv};

const PAID: &[(&str, Entry)] = &[("MY_API_KEY", Entry {
    flag: "MY_API_OK",
    pay_type: "前払い",
    cost: "従量課金。残高が尽きたら止まる",
    decision: "夜の処理だけで使う",
    gatekeeper: "my_tool",
    })];
const FREE: &[(&str, &str)] = &[];
const MY_LEDGER: Ledger = Ledger { paid: PAID, free: FREE };

fn nightly_summary() {
    // 許可されていれば Ok(値)(鍵が未設定なら "")。止めた時は Err(知らせ)
    let Ok(value) = key_with(&MY_LEDGER, &SystemEnv, "MY_API_KEY", "夜のまとめ") else { return };
    if value.is_empty() {
        return; // API を呼ばずに飛ばす。空の鍵でクライアントを作らない
    }
    // value で API を呼ぶ
}
```
`is_allowed_with(&MY_LEDGER, &SystemEnv, "MY_API_KEY")` は `true` / `false` を返します。`api_gate::is_allowed(名前)` と `api_gate::get_key(名前, 用途)` は、`src/lib.rs` に組み込んだ台帳で同じことをします(`get_key` は止めた時に知らせを標準出力に出して `""` を返すので、定時の処理は止まらずに飛ばされます)。

| Python 版 | Rust 版 |
|---|---|
| `使ってよいか(鍵名)` | `is_allowed(key_name)` / `is_allowed_with(&ledger, &env, key_name)` |
| `鍵(鍵名, 用途)` | `get_key(key_name, purpose)` / `key_with(&ledger, &env, key_name, purpose)` |
| `台帳を見せる()` | `show_ledger()` / `ledger_report_with(&ledger, &env)` |
| `有料の鍵` / `無料の鍵` | `PAID_KEYS` / `FREE_KEYS` |
| `"旗"` `"払い方"` `"費用"` `"決定"` `"門番"` | `Entry { flag, pay_type, cost, decision, gatekeeper }` |

## 台帳の1件
```rust
pub const PAID_KEYS: &[(&str, Entry)] = &[
    ("EXAMPLE_API_KEY", Entry {
        flag: "EXAMPLE_OK",                 // 立てるための環境変数の名前
        pay_type: "🟡 前払い(残高制)",         // 前払い/後払い
        cost: "...",                        // 費用のメモ
        decision: "...",                    // 使い方について決まっていること(止めた時に表示)
        gatekeeper: "your_tool",            // この門番を通す道具
    }),
];
```
空の文字は「未設定」の意味です。`flag` が空の項目は常に止めます。メモが空の欄は、台帳の表示で `?` になります。

## 止められないこと
- 門番に聞く処理だけを止めます。環境変数から鍵を直接読む処理は止められません
- 台帳は実行ファイルに組み込まれています。実行ファイルを書き換えられる人は、台帳も書き換えられます
- API の会社の側に使う額の上限を付ける物ではありません。とくに後払いの鍵は、会社の側でも上限を付けてください
- 旗が立っている時、値は鍵の名前に対応する環境変数から読みます(無ければ "")。鍵のファイルなど、ほかの置き場は読みません
- 旗は、起動した時にすでにある環境変数でも、その値が「立っている」の条件を満たすなら立ちます(親のシェル・CI・ほかの道具が置いた値も含みます)。旗には、ふだんは置かない専用の名前を鍵ごとに使ってください。`CI` のような、よくある名前や台帳の外の鍵の名前は使わないでください
- 台帳の表示・`--selftest`・知らせは UTF-8 の文字で、絵文字を使います。`key` が出す値は文字に変換しません。Unix では環境変数のバイトそのまま(UTF-8 とは限らないので、バイトとして読んでください)、Windows では UTF-8 です
- Windows では、標準出力のハンドルが無いまま起動された処理(コンソールから切り離された場合など)の書き込みを、Rust は捨てて成功を返します。そこで `api_gate` は、値・台帳の表示・自己検査を書く前にハンドルがあるかを確かめ、無ければ標準エラー出力に知らせを出して終了コード 3 にします。この確認は、実機の Windows では試せていません(Unix の試験では、ハンドルの無い起動を作れないため)。Windows では未試験として扱ってください。出力をパイプかコンソールにつないで起動してください

## Python 版との違い
- `api_gate key 鍵の名前 [用途]` を足した
- まったく同じ名前の有料の項目が2つあると止める(Python の辞書では後のほうだけが残る)
- 台帳の名前は ASCII のみ(ASCII 以外があると組めない。実行時に作った台帳では有料の鍵を全部止める)。Windows では ASCII 以外の鍵の名前も止める(Python は許す)。Windows で名前を比べる時、大文字小文字を区別しないのは ASCII の英字だけ
- 用途・鍵の名前・決定のメモに改行があると、止めた時の知らせでは `\n` と書き直す
- UTF-8 でない値は、そのまま渡す(`get_key`、Unix の `key` コマンド)。Windows の `key` コマンドは、正しい Unicode でない値を断る
- `--selftest` はメモリ上の環境変数のコピーで動く(出力は同じ)
- 台帳の項目の空の文字は「未設定」の意味で、表示では `?` になる
- Windows で標準出力のハンドルが無い時は、台帳の表示と `--selftest` も終了コード 3 になる(上の表を見る)

## 速さの測り方
Python の `subprocess.run` のループから `api_gate`(台帳の表示)を300回続けて動かし、出力は捨て、平均を取りました。Rust 版と Python 版を同じ回の中で交互に動かし、6回くり返しています(2026-12-15、macOS 27・Apple シリコン(arm64)・release ビルド、Python は 3.10.7 で `python3 api_gate.py`)。1回あたり(Rust 版 / Python 版、ms)は、39.8 / 102.7、41.2 / 78.7、21.1 / 36.5、20.0 / 39.3、21.4 / 42.5、22.1 / 48.2(Rust 版は 20.0〜41.2、Python 版は 36.5〜102.7)。どの回も、Rust 版は Python 版の 0.39〜0.58 倍の時間でした。測っている間、機械が混んでいた回があり、時間そのものは大きくぶれます。読むのは比だけにしてください。1台での起動時間のおおまかな比べで、本格的な性能試験ではありません。ループ側のプロセス起動の分は、どちらにも入っています。

## ライセンス
MIT(`LICENSE` を見てください)。
