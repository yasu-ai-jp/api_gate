//! The checks of the Python version's `--selftest` (23 checks), as cargo tests.
//! They use an in-memory environment (a HashMap), so they can run in parallel and never
//! touch the real environment. The extra tests at the bottom are not in the Python version.

use api_gate::{is_allowed_with, key_with, ledger_report_with, Entry, Env, Ledger, FREE_KEYS, LEDGER, PAID_KEYS};
use std::collections::HashMap;
use std::ffi::OsString;

const KEY: &str = "EXAMPLE_API_KEY";
const FLAG: &str = "EXAMPLE_OK";
const FREE: &str = "EXAMPLE_FREE_TOKEN";

type Map = HashMap<String, String>;

fn env(pairs: &[(&str, &str)]) -> Map {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn with_extra(extra: &[(&'static str, Entry)]) -> Vec<(&'static str, Entry)> {
    let mut v = PAID_KEYS.to_vec();
    v.extend_from_slice(extra);
    v
}

fn flag_entry(flag: &'static str) -> Entry {
    Entry { flag, ..Entry::EMPTY }
}

fn allowed_with_flag(value: Option<&str>) -> bool {
    let mut pairs = vec![(KEY, "dummy-value")];
    if let Some(v) = value {
        pairs.push((FLAG, v));
    }
    is_allowed_with(&LEDGER, &env(&pairs), KEY)
}

// --- selftest items 1-9: flag values ---
#[test]
fn flag_unset_blocks() {
    assert!(!allowed_with_flag(None));
}
#[test]
fn flag_empty_blocks() {
    assert!(!allowed_with_flag(Some("")));
}
#[test]
fn flag_zero_blocks() {
    assert!(!allowed_with_flag(Some("0")));
}
#[test]
fn flag_no_blocks() {
    assert!(!allowed_with_flag(Some("no")));
}
#[test]
fn flag_off_blocks() {
    assert!(!allowed_with_flag(Some("off")));
}
#[test]
fn flag_upper_off_blocks() {
    assert!(!allowed_with_flag(Some("OFF")));
}
#[test]
fn flag_false_with_spaces_blocks() {
    assert!(!allowed_with_flag(Some(" false ")));
}
#[test]
fn flag_one_allows() {
    assert!(allowed_with_flag(Some("1")));
}
#[test]
fn flag_yes_allows() {
    assert!(allowed_with_flag(Some("yes")));
}

// --- items 10-13 ---
#[test]
fn key_is_empty_without_flag() {
    let e = env(&[(KEY, "dummy-value")]);
    assert_eq!(key_with(&LEDGER, &e, KEY, "試験").unwrap_or_default(), OsString::new());
}
#[test]
fn key_returns_value_with_flag() {
    let e = env(&[(KEY, "dummy-value"), (FLAG, "1")]);
    assert_eq!(key_with(&LEDGER, &e, KEY, ""), Ok(OsString::from("dummy-value")));
}
#[test]
fn free_key_passes_through() {
    assert!(is_allowed_with(&LEDGER, &env(&[]), FREE));
}
#[test]
fn key_not_in_ledger_passes_through() {
    assert!(is_allowed_with(&LEDGER, &env(&[]), "NOT_IN_LEDGER"));
}

// --- items 14-15: entry without a flag ---
#[test]
fn entry_without_flag_is_blocked() {
    let paid = with_extra(&[("SELFTEST_NO_FLAG_KEY", Entry::EMPTY)]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    let e = env(&[("SELFTEST_NO_FLAG_KEY", "dummy")]);
    assert!(!is_allowed_with(&ledger, &e, "SELFTEST_NO_FLAG_KEY"));
}
#[test]
fn entry_without_flag_gives_empty_key() {
    let paid = with_extra(&[("SELFTEST_NO_FLAG_KEY", Entry::EMPTY)]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    let e = env(&[("SELFTEST_NO_FLAG_KEY", "dummy")]);
    assert_eq!(key_with(&ledger, &e, "SELFTEST_NO_FLAG_KEY", "").unwrap_or_default(), OsString::new());
}

// --- items 16-18: a flag that is a key ---
#[test]
fn flag_equal_to_own_key_is_blocked() {
    let paid = with_extra(&[("SELFTEST_SELF_FLAG_KEY", flag_entry("SELFTEST_SELF_FLAG_KEY"))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    let e = env(&[("SELFTEST_SELF_FLAG_KEY", "dummy")]);
    assert!(!is_allowed_with(&ledger, &e, "SELFTEST_SELF_FLAG_KEY"));
}
#[test]
fn flag_equal_to_other_paid_key_is_blocked() {
    let paid = with_extra(&[("SELFTEST_SELF_FLAG_KEY", flag_entry(KEY))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    let e = env(&[(KEY, "dummy-value"), (FLAG, "1"), ("SELFTEST_SELF_FLAG_KEY", "dummy")]);
    assert!(!is_allowed_with(&ledger, &e, "SELFTEST_SELF_FLAG_KEY"));
}
#[test]
fn flag_equal_to_free_key_is_blocked() {
    let paid = with_extra(&[("SELFTEST_FREE_FLAG_KEY", flag_entry(FREE))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    let e = env(&[(FREE, "dummy")]);
    assert!(!is_allowed_with(&ledger, &e, "SELFTEST_FREE_FLAG_KEY"));
}

// --- items 19-20: a flag shared by two paid keys ---
#[test]
fn shared_flag_blocks_the_added_key() {
    let paid = with_extra(&[("SELFTEST_SHARED_FLAG_KEY", flag_entry(FLAG))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    assert!(!is_allowed_with(&ledger, &env(&[(FLAG, "1")]), "SELFTEST_SHARED_FLAG_KEY"));
}
#[test]
fn shared_flag_blocks_the_original_key() {
    let paid = with_extra(&[("SELFTEST_SHARED_FLAG_KEY", flag_entry(FLAG))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    assert!(!is_allowed_with(&ledger, &env(&[(FLAG, "1")]), KEY));
}

// --- items 21-23: the ledger display ---
fn status_line(flag_value: &str) -> String {
    let report = ledger_report_with(&LEDGER, &env(&[(FLAG, flag_value)]));
    report.lines().find(|l| l.contains("旗 EXAMPLE_OK")).unwrap_or("").to_string()
}
#[test]
fn display_flag_zero_shows_stopped() {
    assert!(status_line("0").contains("止まっている"));
}
#[test]
fn display_flag_off_shows_stopped() {
    assert!(status_line("off").contains("止まっている"));
}
#[test]
fn display_flag_one_shows_on() {
    assert!(status_line("1").contains("立っている"));
}

// --- extra tests (not in the Python version) ---
#[test]
fn display_never_prints_the_key_value() {
    let e = env(&[(KEY, "super-secret-value"), (FLAG, "1")]);
    let report = ledger_report_with(&LEDGER, &e);
    assert!(!report.contains("super-secret-value"));
    assert!(report.contains("鍵 あり"));
}
#[test]
fn blocked_message_never_prints_the_key_value() {
    let e = env(&[(KEY, "super-secret-value")]);
    let msg = key_with(&LEDGER, &e, KEY, "夜のまとめ").unwrap_err();
    assert!(!msg.contains("super-secret-value"));
    assert!(msg.contains("通すときは EXAMPLE_OK=1 を立ててください"));
    assert!(msg.contains("(夜のまとめ)"));
    assert!(msg.starts_with("   ⛔ EXAMPLE_API_KEY は使いません"));
}
#[test]
fn allowed_but_key_not_set_gives_empty_ok() {
    let e = env(&[(FLAG, "1")]);
    assert_eq!(key_with(&LEDGER, &e, KEY, ""), Ok(OsString::new()));
}
#[test]
fn two_entries_with_the_same_name_are_blocked_with_a_message() {
    let paid = with_extra(&[(KEY, flag_entry("OTHER_OK"))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    let e = env(&[(KEY, "v"), (FLAG, "1"), ("OTHER_OK", "1")]);
    assert!(!is_allowed_with(&ledger, &e, KEY));
    assert!(key_with(&ledger, &e, KEY, "").unwrap_err().contains("2つ以上"));
}
#[test]
fn flag_without_the_key_name_message_when_unusable() {
    let paid = with_extra(&[("SELFTEST_NO_FLAG_KEY", Entry::EMPTY)]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    let msg = key_with(&ledger, &env(&[]), "SELFTEST_NO_FLAG_KEY", "").unwrap_err();
    assert!(msg.contains("旗(環境変数の名前)が無い"));
}
#[test]
fn builtin_ledger_has_the_two_example_paid_keys_and_one_free_key() {
    assert_eq!(PAID_KEYS.len(), 2);
    assert_eq!(FREE_KEYS.len(), 1);
    // every built-in paid key has its own flag, and no flag is a key name
    for (_, e) in PAID_KEYS {
        assert!(!e.flag.is_empty());
        assert!(PAID_KEYS.iter().all(|(k, _)| *k != e.flag));
        assert!(FREE_KEYS.iter().all(|(k, _)| *k != e.flag));
    }
}
#[test]
fn system_env_reads_the_process_environment() {
    // a name used by no other test, so parallel tests cannot disturb it
    std::env::set_var("API_GATE_TEST_SYSTEM_ENV_ONLY", "x");
    assert_eq!(api_gate::SystemEnv.get("API_GATE_TEST_SYSTEM_ENV_ONLY"), Some(OsString::from("x")));
    std::env::remove_var("API_GATE_TEST_SYSTEM_ENV_ONLY");
    assert_eq!(api_gate::SystemEnv.get("API_GATE_TEST_SYSTEM_ENV_ONLY"), None);
    assert_eq!(api_gate::SystemEnv.get(""), None);
}

// --- tests for the fixes after the first review (not in the Python version) ---
#[test]
fn python_strip_whitespace_u001c_to_u001f_is_removed_from_a_flag() {
    // Python's str.strip() removes U+001C..U+001F, so "off" wrapped in them is still "off"
    for c in ['\u{1c}', '\u{1d}', '\u{1e}', '\u{1f}', '\u{85}', '\u{a0}', '\u{3000}'] {
        let v = format!("{c}off{c}");
        assert!(!allowed_with_flag(Some(&v)), "U+{:04X} around off must still block", c as u32);
        let v = format!("{c}{c}");
        assert!(!allowed_with_flag(Some(&v)), "only U+{:04X} must block", c as u32);
    }
}
#[test]
fn the_message_stays_on_one_line_when_the_purpose_has_line_breaks() {
    let e = env(&[(KEY, "v")]);
    let msg = key_with(&LEDGER, &e, KEY, "a\nb\r\nc").unwrap_err();
    assert!(!msg.contains('\n') && !msg.contains('\r'));
    assert!(msg.contains("(a\\nb\\r\\nc)"));
}
#[cfg(unix)]
#[test]
fn a_value_that_is_not_utf8_is_returned_unchanged() {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    // names used by no other test
    let (k, f) = ("API_GATE_TEST_NONUTF8_KEY", "API_GATE_TEST_NONUTF8_OK");
    let entry = Entry { flag: f, ..Entry::EMPTY };
    let paid = [(k, entry)];
    let ledger = Ledger { paid: &paid, free: &[] };
    std::env::set_var(f, "1");
    std::env::set_var(k, OsString::from_vec(vec![b'a', 0xff, 0xfe, b'z']));
    let got = key_with(&ledger, &api_gate::SystemEnv, k, "").unwrap();
    assert_eq!(got.as_bytes(), &[b'a', 0xff, 0xfe, b'z']);
    std::env::remove_var(k);
    std::env::remove_var(f);
}

// --- tests for the fixes after the second review ---
#[test]
fn a_non_ascii_name_in_the_ledger_blocks_every_paid_key_with_a_message() {
    let paid = with_extra(&[("鍵_NON_ASCII", flag_entry("NON_ASCII_OK"))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    let e = env(&[(KEY, "v"), (FLAG, "1"), ("NON_ASCII_OK", "1")]);
    assert!(!is_allowed_with(&ledger, &e, KEY));
    assert!(!is_allowed_with(&ledger, &e, "鍵_NON_ASCII"));
    assert!(key_with(&ledger, &e, KEY, "").unwrap_err().contains("ASCII 以外"));
}
#[test]
fn a_non_ascii_flag_or_free_key_name_also_blocks() {
    let paid = with_extra(&[("ASCII_KEY", flag_entry("旗_OK"))]);
    let ledger = Ledger { paid: &paid, free: FREE_KEYS };
    assert!(!is_allowed_with(&ledger, &env(&[(KEY, "v"), (FLAG, "1")]), KEY));
    let free = [("無料_TOKEN", "x")];
    let ledger = Ledger { paid: PAID_KEYS, free: &free };
    assert!(!is_allowed_with(&ledger, &env(&[(KEY, "v"), (FLAG, "1")]), KEY));
}
#[test]
fn the_builtin_ledger_names_are_ascii() {
    for (k, e) in PAID_KEYS {
        assert!(k.is_ascii() && e.flag.is_ascii());
    }
    assert!(FREE_KEYS.iter().all(|(k, _)| k.is_ascii()));
}
#[test]
fn line_breaks_in_the_decision_note_keep_the_message_on_one_line() {
    let entry = Entry { flag: "ONE_LINE_OK", decision: "first\nsecond\r\nthird", ..Entry::EMPTY };
    let paid = [("ONE_LINE_KEY", entry)];
    let ledger = Ledger { paid: &paid, free: &[] };
    let msg = key_with(&ledger, &env(&[("ONE_LINE_KEY", "v")]), "ONE_LINE_KEY", "p\nq").unwrap_err();
    assert!(!msg.contains('\n') && !msg.contains('\r'));
    assert!(msg.contains("first\\nsecond\\r\\nthird"));
}
#[test]
fn a_line_break_in_the_flag_name_keeps_the_message_on_one_line() {
    let entry = Entry { flag: "BREAK\nOK", ..Entry::EMPTY };
    let paid = [("BREAK_KEY", entry)];
    let ledger = Ledger { paid: &paid, free: &[] };
    let msg = key_with(&ledger, &env(&[("BREAK_KEY", "v")]), "BREAK_KEY", "").unwrap_err();
    assert!(!msg.contains('\n'));
    assert!(msg.contains("BREAK\\nOK=1"));
}
