//! api_gate: money-spending API keys are blocked by default.
//! (お金が出ていく API を、既定で止める門番と台帳。)
//!
//! Idea: each paid key has an "OK flag" (an environment variable). Your code asks this
//! gate before using the key. The gate lets it through only while the flag is on.
//! Free keys are not gated.
//! A flag is on unless its value is empty, `0`, `no`, `off` or `false`
//! (case and surrounding spaces ignored).
//! A paid key is blocked if its flag name is missing, empty, the name of any key in the
//! ledger, or shared with another paid key.
//!
//! 3 kinds: free (nothing paid, no way to pay) / prepaid (only what you deposited) /
//! postpaid (billed afterwards, unbounded unless you set a cap, most dangerous).
//!
//! Where things are (目次):
//! - this file: the ledger tables (PAID_KEYS / FREE_KEYS), the gate functions, the report
//! - `selftest.rs`: the `--selftest` (same output and exit code as the Python version)
//! - `main.rs`: the command line (`api_gate`, `api_gate --selftest`, `api_gate key NAME`)
//!
//! Python version -> Rust names (日本語の対応):
//! `使ってよいか` = [`is_allowed`] / `鍵` = [`get_key`] / `台帳を見せる` = [`show_ledger`] /
//! `有料の鍵` = [`PAID_KEYS`] / `無料の鍵` = [`FREE_KEYS`] /
//! `旗` `払い方` `費用` `決定` `門番` = [`Entry`] `flag` `pay_type` `cost` `decision` `gatekeeper`.
//!
//! Limit: it only stops code that asks the gate. A program that reads the key directly
//! is not stopped. The gate itself writes no files.

use std::borrow::Cow;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::Write as _;

pub mod selftest;

/// One paid key's entry. An empty string means "not set".
/// (有料の鍵の1件。空の文字は「未設定」。)
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    /// 旗: environment variable name that switches the key on.
    pub flag: &'static str,
    /// 払い方: prepaid / postpaid.
    pub pay_type: &'static str,
    /// 費用: cost note.
    pub cost: &'static str,
    /// 決定: what was decided (shown when blocked).
    pub decision: &'static str,
    /// 門番: which tool goes through this gate.
    pub gatekeeper: &'static str,
}

impl Entry {
    /// An entry with nothing set (it has no flag, so the key is always blocked).
    pub const EMPTY: Entry = Entry { flag: "", pay_type: "", cost: "", decision: "", gatekeeper: "" };
}

// ---------------------------------------------------------------------------
// Ledger / 台帳. Edit the two tables below to your own keys, then build again.
// The entries are examples only. Write only environment variable names in the key and
// flag fields; never write a key value anywhere here, notes included.
// 下の2つの表を自分の鍵に書き換えて、組み直して使う。入っているのは例だけ。
// 鍵と旗の欄には環境変数の名前だけを書き、鍵の値はメモ欄にも書かない。
// ---------------------------------------------------------------------------

/// Paid keys (有料の鍵): only keys that spend money. Keep prepaid and postpaid apart.
/// name -> Entry { 旗, 払い方, 費用, 決定, 門番 }
pub const PAID_KEYS: &[(&str, Entry)] = &[
    (
        "EXAMPLE_API_KEY",
        Entry {
            flag: "EXAMPLE_OK",
            pay_type: "🟡 前払い(残高制)",
            cost: "従量課金の例。残高が尽きたら止まる=青天井にはならない",
            decision: "例:承認した用途だけで使う。ほかは許可したときだけ",
            gatekeeper: "例:your_tool.py(EXAMPLE_OK=1 のときだけ送る)",
        },
    ),
    (
        "EXAMPLE_POSTPAID_KEY",
        Entry {
            flag: "EXAMPLE_POSTPAID_OK",
            pay_type: "🔴 後払い(使った分だけ後から請求)",
            cost: "従量課金の例。上限を決めない限り青天井。使う前に上限を決める",
            decision: "例:1回ごとに本数と見込み額を決めてから旗を立てる",
            gatekeeper: "例:your_other_tool.py",
        },
    ),
];

/// Free keys (無料の鍵): this gate does not stop them. "Free" does not mean "no limit".
/// name -> note
pub const FREE_KEYS: &[(&str, &str)] = &[("EXAMPLE_FREE_TOKEN", "無料の例(1日の上限あり)")];

// Key and flag names must be ASCII. Windows compares environment variable names with its
// own Unicode case rules, which this crate cannot copy exactly; with ASCII-only names the
// ledger and the OS always agree. A non-ASCII name in the tables above stops the build.
const fn tables_are_ascii(paid: &[(&str, Entry)], free: &[(&str, &str)]) -> bool {
    let mut i = 0;
    while i < paid.len() {
        if !paid[i].0.is_ascii() || !paid[i].1.flag.is_ascii() {
            return false;
        }
        i += 1;
    }
    let mut j = 0;
    while j < free.len() {
        if !free[j].0.is_ascii() {
            return false;
        }
        j += 1;
    }
    true
}
const _: () = assert!(tables_are_ascii(PAID_KEYS, FREE_KEYS), "key and flag names in the ledger must be ASCII");

/// A ledger: paid keys and free keys. [`LEDGER`] is the one built from the two tables above.
#[derive(Clone, Copy, Debug)]
pub struct Ledger<'a> {
    pub paid: &'a [(&'a str, Entry)],
    pub free: &'a [(&'a str, &'a str)],
}

/// The built-in ledger (the tables at the top of this file).
pub const LEDGER: Ledger<'static> = Ledger { paid: PAID_KEYS, free: FREE_KEYS };

// ---------------------------------------------------------------------------
// Environment
// ---------------------------------------------------------------------------

/// Where environment variables are read from. [`SystemEnv`] is the real process environment;
/// a `HashMap<String, String>` is handy in tests. Values are `OsString` so that a value
/// that is not valid UTF-8 is handed over unchanged.
pub trait Env {
    fn get(&self, name: &str) -> Option<OsString>;
}

/// The real process environment.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemEnv;

impl Env for SystemEnv {
    fn get(&self, name: &str) -> Option<OsString> {
        if name.is_empty() || name.contains('=') || name.contains('\0') {
            return None;
        }
        std::env::var_os(name)
    }
}

impl Env for HashMap<String, String> {
    fn get(&self, name: &str) -> Option<OsString> {
        HashMap::get(self, name).map(OsString::from)
    }
}

// ---------------------------------------------------------------------------
// The gate
// ---------------------------------------------------------------------------

const OFF_VALUES: [&str; 5] = ["", "0", "no", "off", "false"];

/// Is the flag on? Surrounding spaces and case are ignored; empty/0/no/off/false are off.
/// (旗が立っているか。)
fn flag_is_on(env: &dyn Env, flag: &str) -> bool {
    if flag.is_empty() {
        return false;
    }
    let value = env.get(flag).unwrap_or_default().to_string_lossy().into_owned();
    !OFF_VALUES.contains(&py_strip(&value).to_lowercase().as_str())
}

/// Python's `str.strip()`: it removes `char::is_whitespace` characters and also
/// U+001C..U+001F (Python counts them as white space, Rust's `trim` does not).
fn py_strip(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

/// Names are compared the way the OS compares environment variable names:
/// without case on Windows, exactly elsewhere. On Windows only ASCII letters are folded
/// (use ASCII names; non-ASCII names are compared exactly).
fn norm(name: &str) -> Cow<'_, str> {
    if cfg!(windows) {
        Cow::Owned(name.to_ascii_uppercase())
    } else {
        Cow::Borrowed(name)
    }
}

fn same_name(a: &str, b: &str) -> bool {
    norm(a) == norm(b)
}

/// Finds the paid entry for a key name: (how many matched, the entry if exactly one).
fn find_entry<'a>(ledger: &Ledger<'a>, name: &str) -> (usize, Option<&'a Entry>) {
    let hits: Vec<&'a Entry> = ledger.paid.iter().filter(|(k, _)| same_name(k, name)).map(|(_, e)| e).collect();
    (hits.len(), if hits.len() == 1 { Some(hits[0]) } else { None })
}

/// The usable flag name of an entry, or None = block.
/// Unusable = missing, empty, the same name as a key in the ledger (paid or free; just
/// setting the key would switch it on), or the same flag as another paid entry.
fn usable_flag(ledger: &Ledger<'_>, entry: Option<&Entry>) -> Option<&'static str> {
    let flag = entry?.flag;
    if flag.is_empty() {
        return None;
    }
    let is_a_key = ledger.paid.iter().map(|(k, _)| *k).chain(ledger.free.iter().map(|(k, _)| *k)).any(|k| same_name(k, flag));
    if is_a_key {
        return None;
    }
    if ledger.paid.iter().filter(|(_, e)| !e.flag.is_empty() && same_name(e.flag, flag)).count() > 1 {
        return None;
    }
    Some(flag)
}

/// A reason to refuse everything, or None. Names in the ledger must be ASCII (the built-in
/// tables are checked when the crate is built; a ledger made at run time is checked here),
/// and on Windows the asked-for name must be ASCII too: the OS could treat a non-ASCII name
/// as the same variable as an ASCII one, and the ledger could not see that.
fn name_problem(ledger: &Ledger<'_>, key_name: &str) -> Option<String> {
    let names = ledger.paid.iter().flat_map(|(k, e)| [*k, e.flag]).chain(ledger.free.iter().map(|(k, _)| *k));
    if let Some(bad) = names.into_iter().find(|n| !n.is_ascii()) {
        return Some(format!("台帳の鍵または旗の名前に ASCII 以外の文字があります({})。台帳の名前は ASCII にしてください", one_line(bad)));
    }
    if cfg!(windows) && !key_name.is_ascii() {
        return Some("Windows では、ASCII 以外の文字を含む鍵の名前は使えません".to_string());
    }
    None
}

/// Line breaks written as `\n` / `\r`, so a message stays on one line.
fn one_line(s: &str) -> String {
    s.replace('\r', "\\r").replace('\n', "\\n")
}

/// `is_allowed` against a given ledger and environment.
pub fn is_allowed_with(ledger: &Ledger<'_>, env: &dyn Env, key_name: &str) -> bool {
    if name_problem(ledger, key_name).is_some() {
        return false;
    }
    let (count, entry) = find_entry(ledger, key_name);
    match count {
        0 => true,  // not in the ledger of money-spending keys: passed through
        1 => usable_flag(ledger, entry).is_some_and(|flag| flag_is_on(env, flag)),
        _ => false, // two or more entries count as the same name: a setup error, block
    }
}

/// The message printed when a key is blocked (it starts with three spaces).
fn blocked_message(ledger: &Ledger<'_>, key_name: &str, purpose: &str) -> String {
    let (count, entry) = find_entry(ledger, key_name);
    // a line break in any part would split the one-line message: write it as \n / \r
    let key_name = one_line(key_name);
    let decision = one_line(entry.map_or("", |e| e.decision));
    let purpose = one_line(purpose);
    let paren = if purpose.is_empty() { String::new() } else { format!("({purpose})") };
    let guide = if let Some(problem) = name_problem(ledger, &key_name) {
        format!(" {problem}")
    } else if count > 1 {
        " 台帳に同じ名前とみなされる項目が2つ以上あります".to_string()
    } else if let Some(flag) = usable_flag(ledger, entry) {
        format!(" 通すときは {}=1 を立ててください", one_line(flag))
    } else {
        " 台帳のこの鍵の旗(環境変数の名前)が無い・鍵の名前と同じ・ほかの有料の鍵と共用、のどれかです".to_string()
    };
    format!("   ⛔ {key_name} は使いません{paren}。{decision}{guide}")
}

/// `get_key` against a given ledger and environment. Ok(value) when allowed (the value
/// is empty if the key is not set; it is not changed even if it is not valid UTF-8);
/// Err(message) when blocked.
pub fn key_with(ledger: &Ledger<'_>, env: &dyn Env, key_name: &str, purpose: &str) -> Result<OsString, String> {
    if !is_allowed_with(ledger, env, key_name) {
        return Err(blocked_message(ledger, key_name, purpose));
    }
    Ok(env.get(key_name).unwrap_or_default())
}

/// May I use this money-spending key? A key that is not in the ledger is `true` (passed
/// through). A key in the ledger whose flag is unusable is `false`.
/// (使ってよいか)
pub fn is_allowed(key_name: &str) -> bool {
    is_allowed_with(&LEDGER, &SystemEnv, key_name)
}

/// The value of the environment variable if allowed, else "" (with a message on stdout).
///
/// Warning: it returns "" (not an error) so the caller can treat "blocked" like "no key"
/// and skip the API call. An error would stop a whole scheduled job.
/// (鍵)
pub fn get_key(key_name: &str, purpose: &str) -> OsString {
    match key_with(&LEDGER, &SystemEnv, key_name, purpose) {
        Ok(value) => value,
        Err(message) => {
            // best effort: a closed stdout must not crash the caller
            let _ = writeln!(std::io::stdout(), "{message}");
            OsString::new()
        }
    }
}

// ---------------------------------------------------------------------------
// The ledger report
// ---------------------------------------------------------------------------

fn or_question(s: &str) -> &str {
    if s.is_empty() {
        "?"
    } else {
        s
    }
}

/// The text `show_ledger` prints. For each paid key it shows only whether the key is
/// set, never its value.
pub fn ledger_report_with(ledger: &Ledger<'_>, env: &dyn Env) -> String {
    let mut out = String::new();
    let w = &mut out;
    let _ = writeln!(w, "■ お金が出ていく鍵(使う前に必ず許可を取る)\n");
    for (k, e) in ledger.paid {
        let flag = usable_flag(ledger, Some(e)).unwrap_or("(使えない旗=止める)");
        let state = if is_allowed_with(ledger, env, k) { "🟢 立っている" } else { "⛔ 止まっている" };
        let set = if env.get(k).is_some_and(|v| !v.is_empty()) { "あり" } else { "鍵が未設定" }; // yes/no only. never the value
        let _ = writeln!(w, "  {k}");
        let _ = writeln!(w, "     払い方     : {}", or_question(e.pay_type));
        let _ = writeln!(w, "     いまの状態 : {state}(旗 {flag})/ 鍵 {set}");
        let _ = writeln!(w, "     費用       : {}", or_question(e.cost));
        let _ = writeln!(w, "     決まっている: {}", or_question(e.decision));
        let _ = writeln!(w, "     門番       : {}\n", or_question(e.gatekeeper));
    }
    let _ = writeln!(w, "■ 無料の鍵(この門番は通さない)\n");
    for (k, v) in ledger.free {
        let _ = writeln!(w, "  {k:24} {v}");
    }
    let _ = writeln!(w, "\n⚠️ 「無料」は「上限が無い」ではありません。");
    let _ = writeln!(w, "⚠️ そして「無料で使える」と「課金した分までは使える」は別のことです。");
    let _ = writeln!(w, "   無料   = 1円も払っていない。払う口も無い");
    let _ = writeln!(w, "   前払い = 入金した分だけ。尽きたら止まる。無料ではない");
    let _ = writeln!(w, "   後払い = 使った分だけ請求。上限を決めない限り青天井");
    out
}

/// Prints the built-in ledger and which flags are on. (台帳を見せる)
/// A closed stdout is ignored (it never panics); the command line checks its writes itself.
pub fn show_ledger() {
    let _ = write!(std::io::stdout(), "{}", ledger_report_with(&LEDGER, &SystemEnv));
}
