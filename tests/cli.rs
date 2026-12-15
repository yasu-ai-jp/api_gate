//! Runs the real binary: `--selftest`, the ledger display and `key`.

use std::process::{Command, Output};

fn run(args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_api_gate"));
    c.args(args);
    for k in ["EXAMPLE_API_KEY", "EXAMPLE_OK", "EXAMPLE_FREE_TOKEN", "EXAMPLE_POSTPAID_KEY", "EXAMPLE_POSTPAID_OK"] {
        c.env_remove(k);
    }
    for (k, v) in envs {
        c.env(k, v);
    }
    c.output().unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn selftest_passes_with_exit_0() {
    let o = run(&["--selftest"], &[]);
    let s = out(&o);
    assert_eq!(o.status.code(), Some(0), "{s}");
    assert!(s.ends_with("\n自己検査 通過 (selftest passed)\n"));
    assert_eq!(s.matches("  OK  ").count(), 23);
    assert_eq!(s.matches("  NG  ").count(), 0);
}

#[test]
fn selftest_works_on_a_copy_and_ignores_the_callers_environment() {
    // the real EXAMPLE_* variables neither change the result nor appear in the output
    let o = run(&["--selftest"], &[("EXAMPLE_API_KEY", "keep-me"), ("EXAMPLE_OK", "0")]);
    assert_eq!(o.status.code(), Some(0));
    assert!(!out(&o).contains("keep-me"));
    assert_eq!(out(&o), out(&run(&["--selftest"], &[])));
}

#[test]
fn no_args_shows_the_ledger_and_exit_0() {
    let o = run(&[], &[("EXAMPLE_API_KEY", "super-secret-value")]);
    let s = out(&o);
    assert_eq!(o.status.code(), Some(0));
    assert!(s.starts_with("■ お金が出ていく鍵(使う前に必ず許可を取る)\n\n"));
    assert!(s.contains("⛔ 止まっている(旗 EXAMPLE_OK)/ 鍵 あり"));
    assert!(!s.contains("super-secret-value"));
}

#[test]
fn key_prints_value_when_flag_is_on() {
    let o = run(&["key", "EXAMPLE_API_KEY"], &[("EXAMPLE_API_KEY", "dummy-value"), ("EXAMPLE_OK", "1")]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(out(&o), "dummy-value\n");
}

#[test]
fn key_is_blocked_with_a_message_on_stderr_and_exit_1() {
    let o = run(&["key", "EXAMPLE_API_KEY", "夜のまとめ"], &[("EXAMPLE_API_KEY", "dummy-value")]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(out(&o), "");
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(err.contains("EXAMPLE_API_KEY は使いません(夜のまとめ)"));
    assert!(err.contains("EXAMPLE_OK=1"));
    assert!(!err.contains("dummy-value"));
}

#[test]
fn key_allowed_but_not_set_prints_nothing_and_exit_0() {
    let o = run(&["key", "EXAMPLE_API_KEY"], &[("EXAMPLE_OK", "1")]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(out(&o), "");
}

#[test]
fn key_without_a_name_is_a_usage_error() {
    let o = run(&["key"], &[]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn key_decides_by_the_first_argument_so_a_purpose_cannot_start_the_selftest() {
    let o = run(&["key", "EXAMPLE_API_KEY", "--selftest"], &[("EXAMPLE_API_KEY", "dummy-value"), ("EXAMPLE_OK", "1")]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(out(&o), "dummy-value\n");
    let o = run(&["key", "--selftest"], &[]);
    assert_eq!(out(&o), "", "a key named --selftest is simply not in the ledger and not set");
}

#[test]
fn a_blocked_message_with_a_multi_line_purpose_is_one_line() {
    let o = run(&["key", "EXAMPLE_API_KEY", "a\nb"], &[("EXAMPLE_API_KEY", "dummy-value")]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&o.stderr).lines().count(), 1);
}

#[cfg(unix)]
#[test]
fn key_with_a_value_that_is_not_utf8_prints_the_raw_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let mut c = Command::new(env!("CARGO_BIN_EXE_api_gate"));
    c.args(["key", "EXAMPLE_API_KEY"]).env("EXAMPLE_OK", "1").env("EXAMPLE_API_KEY", std::ffi::OsStr::from_bytes(&[b'a', 0xff, 0xfe, b'z']));
    let o = c.output().unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(o.stdout, vec![b'a', 0xff, 0xfe, b'z', b'\n']);
}

#[cfg(unix)]
#[test]
fn key_with_a_name_that_is_not_utf8_is_an_error() {
    use std::os::unix::ffi::OsStrExt;
    let o = Command::new(env!("CARGO_BIN_EXE_api_gate")).arg("key").arg(std::ffi::OsStr::from_bytes(&[0xff])).output().unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(out(&o), "");
}

#[test]
fn key_with_an_empty_name_is_a_usage_error() {
    let o = run(&["key", ""], &[("EXAMPLE_OK", "1")]);
    assert_eq!(o.status.code(), Some(2));
    assert_eq!(out(&o), "");
    assert!(String::from_utf8_lossy(&o.stderr).contains("NAME"));
}

#[test]
fn key_with_an_equals_sign_in_the_name_is_a_usage_error_that_never_shows_the_value() {
    // `NAME=VALUE` given by mistake: exit 2, nothing on stdout, and the dummy value is not echoed.
    for arg in ["EXAMPLE_API_KEY=dummy-secret-value-123", "=dummy-secret-value-123", "EXAMPLE_API_KEY="] {
        let o = run(&["key", arg, "purpose"], &[("EXAMPLE_OK", "1"), ("EXAMPLE_API_KEY", "dummy-secret-value-123")]);
        assert_eq!(o.status.code(), Some(2), "{arg}");
        assert_eq!(out(&o), "", "{arg}");
        let err = String::from_utf8_lossy(&o.stderr).into_owned();
        assert!(err.contains("NAME"), "{arg}: {err}");
        assert!(!err.contains("dummy-secret-value-123"), "{arg}: {err}");
    }
}

/// Outputs whose reading end was closed BEFORE the program starts, so the result does not
/// depend on timing: a socket pair with one end dropped. Writing to it fails with EPIPE.
#[cfg(unix)]
mod closed_outputs {
    use super::*;
    use std::os::unix::net::UnixStream;
    use std::process::Stdio;

    fn closed() -> Stdio {
        let (a, b) = UnixStream::pair().unwrap();
        drop(b);
        Stdio::from(std::os::fd::OwnedFd::from(a))
    }

    fn run_closed(args: &[&str], envs: &[(&str, &str)], close_stdout: bool, close_stderr: bool) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_api_gate"));
        c.args(args);
        for k in ["EXAMPLE_API_KEY", "EXAMPLE_OK"] {
            c.env_remove(k);
        }
        for (k, v) in envs {
            c.env(k, v);
        }
        c.stdout(if close_stdout { closed() } else { Stdio::piped() });
        c.stderr(if close_stderr { closed() } else { Stdio::piped() });
        c.spawn().unwrap().wait_with_output().unwrap()
    }

    #[test]
    fn key_fails_with_exit_3_and_never_prints_the_value_when_stdout_is_closed() {
        let o = run_closed(&["key", "EXAMPLE_API_KEY"], &[("EXAMPLE_API_KEY", "dummy-value"), ("EXAMPLE_OK", "1")], true, false);
        let err = String::from_utf8_lossy(&o.stderr).into_owned();
        assert_eq!(o.status.code(), Some(3), "{err}");
        assert!(err.contains("could not write the output to stdout"));
        assert!(!err.contains("dummy-value"));
    }

    #[test]
    fn blocked_with_stderr_closed_still_exits_1() {
        let o = run_closed(&["key", "EXAMPLE_API_KEY"], &[("EXAMPLE_API_KEY", "dummy-value")], false, true);
        assert_eq!(o.status.code(), Some(1));
        assert_eq!(out(&o), "");
    }

    #[test]
    fn usage_error_with_stderr_closed_still_exits_2() {
        let o = run_closed(&["key"], &[], false, true);
        assert_eq!(o.status.code(), Some(2));
    }

    #[test]
    fn write_failure_with_both_outputs_closed_still_exits_3() {
        let o = run_closed(&["key", "EXAMPLE_API_KEY"], &[("EXAMPLE_API_KEY", "dummy-value"), ("EXAMPLE_OK", "1")], true, true);
        assert_eq!(o.status.code(), Some(3));
    }

    #[test]
    fn ledger_display_and_selftest_with_stdout_closed_exit_3_without_a_panic() {
        for args in [&[][..], &["--selftest"][..]] {
            let o = run_closed(args, &[], true, false);
            assert_eq!(o.status.code(), Some(3), "{args:?}");
            let err = String::from_utf8_lossy(&o.stderr).into_owned();
            assert!(!err.contains("panicked"), "{err}");
        }
    }
}
