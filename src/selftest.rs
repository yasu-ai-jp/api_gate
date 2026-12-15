//! `api_gate --selftest`: the same checks, labels and output as the Python version's
//! `python3 api_gate.py --selftest`. It works on an in-memory copy of the environment (a
//! HashMap), so it never reads or changes the real environment and is safe to call from
//! a program that uses threads. The same checks also run as `cargo test` in `tests/gate.rs`;
//! `tests/cli.rs` runs the real binary with the real environment.
//! The report is built as text ([`report`]) and the caller writes it, so a closed stdout
//! can be handled with an exit code instead of a panic.

use crate::{is_allowed_with, key_with, ledger_report_with, Entry, Ledger, FREE_KEYS, LEDGER, PAID_KEYS};
use std::collections::HashMap;
use std::fmt::Write as _;

/// Python-style `repr`, so the output matches the Python version line by line.
trait PyRepr {
    fn py_repr(&self) -> String;
}
impl PyRepr for bool {
    fn py_repr(&self) -> String {
        if *self { "True" } else { "False" }.to_string()
    }
}
impl PyRepr for str {
    fn py_repr(&self) -> String {
        format!("'{self}'")
    }
}
impl PyRepr for String {
    fn py_repr(&self) -> String {
        self.as_str().py_repr()
    }
}

struct Checker {
    fails: Vec<String>,
    out: String,
}

impl Checker {
    fn check<T: PyRepr + PartialEq + ?Sized>(&mut self, label: &str, got: &T, want: &T) {
        let good = got == want;
        let _ = writeln!(self.out, "  {} {}: {}", if good { "OK " } else { "NG " }, label, got.py_repr());
        if !good {
            self.fails.push(label.to_string());
        }
    }
}

/// A ledger = the built-in one plus extra paid entries (what the Python version does by
/// adding to the dict for a moment).
fn with_extra(extra: &[(&'static str, Entry)]) -> Vec<(&'static str, Entry)> {
    let mut v = PAID_KEYS.to_vec();
    v.extend_from_slice(extra);
    v
}

type Map = HashMap<String, String>;

fn set(env: &mut Map, name: &str, value: &str) {
    env.insert(name.to_string(), value.to_string());
}
fn unset(env: &mut Map, name: &str) {
    env.remove(name);
}

/// Runs the self test and prints the report to stdout (a closed stdout is ignored).
/// Returns the exit code: 0 = pass, 1 = fail.
pub fn run() -> i32 {
    let (text, code) = report();
    let _ = std::io::Write::write_all(&mut std::io::stdout(), text.as_bytes());
    code
}

/// Runs the self test. Returns (the report text, the exit code: 0 = pass, 1 = fail).
pub fn report() -> (String, i32) {
    let (api_key, flag, free) = ("EXAMPLE_API_KEY", "EXAMPLE_OK", "EXAMPLE_FREE_TOKEN");
    let mut env = Map::new();
    let mut c = Checker { fails: Vec::new(), out: String::new() };
    let allowed = |ledger: &Ledger<'_>, env: &Map, name: &str| is_allowed_with(ledger, env, name);
    let key_of = |ledger: &Ledger<'_>, env: &Map, name: &str, purpose: &str| {
        key_with(ledger, env, name, purpose).unwrap_or_default().to_string_lossy().into_owned()
    };
    let flag_entry = |flag: &'static str| Entry { flag, ..Entry::EMPTY };

    set(&mut env, api_key, "dummy-value");
    let cases: [(Option<&str>, bool); 9] = [
        (None, false),
        (Some(""), false),
        (Some("0"), false),
        (Some("no"), false),
        (Some("off"), false),
        (Some("OFF"), false),
        (Some(" false "), false),
        (Some("1"), true),
        (Some("yes"), true),
    ];
    for (value, want) in cases {
        match value {
            None => unset(&mut env, flag),
            Some(v) => set(&mut env, flag, v),
        }
        let shown = value.map_or("None".to_string(), |v| v.py_repr());
        c.check(&format!("旗={shown} → 使ってよいか"), &allowed(&LEDGER, &env, api_key), &want);
    }
    unset(&mut env, flag);
    let got = key_of(&LEDGER, &env, api_key, "試験");
    c.check("旗なしで 鍵() は空", &got, &String::new());
    set(&mut env, flag, "1");
    let got = key_of(&LEDGER, &env, api_key, "");
    c.check("旗ありで 鍵() は値を返す", &got, &"dummy-value".to_string());
    c.check("無料の鍵は素通し", &allowed(&LEDGER, &env, free), &true);
    c.check("台帳に無い鍵は素通し", &allowed(&LEDGER, &env, "NOT_IN_LEDGER"), &true);

    let paid = with_extra(&[("SELFTEST_NO_FLAG_KEY", Entry::EMPTY)]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    set(&mut env, "SELFTEST_NO_FLAG_KEY", "dummy");
    c.check("台帳にあって旗が無い鍵は止める", &allowed(&ledger, &env, "SELFTEST_NO_FLAG_KEY"), &false);
    let got = key_of(&ledger, &env, "SELFTEST_NO_FLAG_KEY", "");
    c.check("台帳にあって旗が無い鍵の 鍵() は空", &got, &String::new());
    unset(&mut env, "SELFTEST_NO_FLAG_KEY");

    let paid = with_extra(&[("SELFTEST_SELF_FLAG_KEY", flag_entry("SELFTEST_SELF_FLAG_KEY"))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    set(&mut env, "SELFTEST_SELF_FLAG_KEY", "dummy");
    c.check("鍵そのものを旗にした鍵は止める", &allowed(&ledger, &env, "SELFTEST_SELF_FLAG_KEY"), &false);
    set(&mut env, flag, "1");
    let paid = with_extra(&[("SELFTEST_SELF_FLAG_KEY", flag_entry(api_key))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    c.check("ほかの有料の鍵を旗にした鍵は止める", &allowed(&ledger, &env, "SELFTEST_SELF_FLAG_KEY"), &false);
    unset(&mut env, "SELFTEST_SELF_FLAG_KEY");

    set(&mut env, free, "dummy");
    unset(&mut env, flag);
    let paid = with_extra(&[("SELFTEST_FREE_FLAG_KEY", flag_entry(free))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    c.check("無料の鍵を旗にした鍵は止める", &allowed(&ledger, &env, "SELFTEST_FREE_FLAG_KEY"), &false);
    unset(&mut env, free);

    set(&mut env, flag, "1");
    let paid = with_extra(&[("SELFTEST_SHARED_FLAG_KEY", flag_entry(flag))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    c.check("旗を共用した鍵は止める(後から足した側)", &allowed(&ledger, &env, "SELFTEST_SHARED_FLAG_KEY"), &false);
    c.check("旗を共用した鍵は止める(元の側)", &allowed(&ledger, &env, api_key), &false);

    for (value, shown) in [("0", "止まっている"), ("off", "止まっている"), ("1", "立っている")] {
        set(&mut env, flag, value);
        let report = ledger_report_with(&LEDGER, &env);
        let line = report.lines().find(|l| l.contains("旗 EXAMPLE_OK"));
        let ok = line.is_some_and(|l| l.contains(shown));
        c.check(&format!("一覧の表示 旗={}", value.py_repr()), &ok, &true);
    }

    let Checker { fails, mut out } = c;
    if fails.is_empty() {
        let _ = writeln!(out, "\n自己検査 通過 (selftest passed)");
    } else {
        let _ = writeln!(out, "\n自己検査 不合格 (selftest FAILED): {}", fails.join(", "));
    }
    (out, i32::from(!fails.is_empty()))
}
