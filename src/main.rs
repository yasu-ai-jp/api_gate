//! Command line of api_gate.
//!
//!   api_gate                         show the ledger (台帳を見る)
//!   api_gate --selftest              self test (exit 0 = pass, non-zero = fail)
//!   api_gate key NAME [PURPOSE]      print the key value if allowed (see README; not in the Python version)
//!
//! Exit codes: 0 ok / 1 blocked (`key`) or self test failed / 2 bad arguments /
//! 3 the output could not be written. Nothing here uses `println!` or `eprintln!`
//! (they panic when the output is closed): every write is checked, and a failed write to
//! stderr is ignored so the exit code is still the one decided here.

use api_gate::{ledger_report_with, key_with, selftest, SystemEnv, LEDGER};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::process::exit;

const EXIT_OK: i32 = 0;
const EXIT_BLOCKED: i32 = 1;
const EXIT_USAGE: i32 = 2;
const EXIT_WRITE: i32 = 3;

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    // `key` is decided by the first argument only: what follows is a name and a purpose,
    // even if it looks like an option.
    if args.first().is_some_and(|a| a == "key") {
        exit(key_command(&args[1..]));
    }
    if args.iter().any(|a| a == "--selftest") {
        let (text, code) = selftest::report();
        exit(emit(text.as_bytes()).map_or(EXIT_WRITE, |()| code));
    }
    let text = ledger_report_with(&LEDGER, &SystemEnv);
    exit(emit(text.as_bytes()).map_or(EXIT_WRITE, |()| EXIT_OK));
}

/// Writes to stderr; a failure is ignored on purpose (there is nowhere left to report it).
fn say_err(message: &str) {
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(message.as_bytes());
    let _ = err.write_all(b"\n");
    let _ = err.flush();
}

/// Writes the bytes to stdout, unchanged, and flushes. On failure says so on stderr.
fn emit(bytes: &[u8]) -> Result<(), ()> {
    // Windows: with no standard output handle Rust discards what is written and reports
    // success, so a value would be "delivered" to nobody with exit 0. Check first.
    if stdout_handle_missing() {
        say_err("api_gate: no standard output handle (connect the output to a pipe or the console)");
        return Err(());
    }
    let mut out = std::io::stdout().lock();
    let done = out.write_all(bytes).and_then(|()| out.flush());
    if done.is_err() {
        say_err("api_gate: could not write the output to stdout");
        return Err(());
    }
    Ok(())
}

/// True when this is Windows and the process has no usable standard output handle
/// (a null handle or INVALID_HANDLE_VALUE). Always false elsewhere.
#[cfg(windows)]
fn stdout_handle_missing() -> bool {
    use std::os::windows::io::AsRawHandle;
    let handle = std::io::stdout().as_raw_handle();
    handle.is_null() || handle as isize == -1
}

#[cfg(not(windows))]
fn stdout_handle_missing() -> bool {
    false
}

/// `api_gate key NAME [PURPOSE]`: for programs that are not written in Rust.
/// Allowed -> the value and a newline on stdout (nothing if the key is not set), exit 0.
/// Blocked -> nothing on stdout, a one-line message on stderr, exit 1.
/// No NAME, an empty NAME, a NAME containing `=`, or NAME / PURPOSE that is not valid UTF-8 -> a message on stderr, exit 2.
/// The value could not be written (a closed pipe, or on Windows a value that is not valid
/// Unicode) -> a message on stderr (never the value), exit 3. With exit 3 whatever part of
/// the value reached stdout must be thrown away by the caller.
fn key_command(rest: &[OsString]) -> i32 {
    let Some(name) = rest.first() else {
        say_err("usage: api_gate key NAME [PURPOSE]");
        return EXIT_USAGE;
    };
    if name.is_empty() {
        say_err("api_gate: NAME must not be empty (usage: api_gate key NAME [PURPOSE])");
        return EXIT_USAGE;
    }
    // `NAME=VALUE` is a mistake (only the variable name is given). The message must not show
    // what was given: it may contain the value of a key.
    if name.as_encoded_bytes().contains(&b'=') {
        say_err("api_gate: NAME must be the variable name only, without `=` (usage: api_gate key NAME [PURPOSE])");
        return EXIT_USAGE;
    }
    let (Some(name), Some(purpose)) = (name.to_str(), rest.get(1).map_or(Some(""), |p| p.to_str())) else {
        say_err("api_gate: NAME and PURPOSE must be valid UTF-8");
        return EXIT_USAGE;
    };
    match key_with(&LEDGER, &SystemEnv, name, purpose) {
        Ok(value) if value.is_empty() => EXIT_OK,
        Ok(value) => match value_bytes(&value) {
            Some(mut bytes) => {
                bytes.push(b'\n');
                if emit(&bytes).is_ok() {
                    EXIT_OK
                } else {
                    EXIT_WRITE
                }
            }
            None => {
                say_err("api_gate: the value cannot be written unchanged (it is not valid Unicode)");
                EXIT_WRITE
            }
        },
        Err(message) => {
            say_err(&message);
            EXIT_BLOCKED
        }
    }
}

/// The bytes to write for a value, unchanged. Unix: the raw bytes. Elsewhere (Windows): the
/// UTF-8 text, or None when the value is not valid Unicode (it is never replaced by `?`).
fn value_bytes(value: &OsStr) -> Option<Vec<u8>> {
    #[cfg(unix)]
    {
        Some(std::os::unix::ffi::OsStrExt::as_bytes(value).to_vec())
    }
    #[cfg(not(unix))]
    {
        value.to_str().map(|s| s.as_bytes().to_vec())
    }
}
