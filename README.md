# api_gate — paid API keys are blocked by default

[日本語](README.ja.md)

A small command-line tool and Rust library that sit between your scripts and the API keys that cost money. A paid key **listed in the ledger** is handed out only while its **OK flag** (an environment variable) is on. With the flag off, your script gets an empty string and a one-line message, as if the key were not set. Keys that are not in the ledger are passed through, and the ready-made binaries below contain only example entries: to guard your own keys, edit the ledger and build again (see [Quick start](#quick-start)).

**Written in Rust. One binary, no runtime to install (no Python needed; the Windows build links the C runtime statically), no dependencies, and fast: in my measurements it starts and finishes about twice as fast as the earlier Python version (how it was measured is at the bottom).**

Ready-made binaries on [Releases](https://github.com/yasu-ai-jp/api_gate/releases):

| System | File |
|---|---|
| macOS (Apple silicon) | `api_gate-macos-arm64` |
| macOS (Intel) | `api_gate-macos-x86_64` |
| Linux (x86_64) | `api_gate-linux-x86_64` |
| Windows (x86_64) | `api_gate-windows-x86_64.exe` |

One-line install (macOS arm64 shown; change the file name for your system). It saves to a temporary file first and replaces `~/.local/bin/api_gate` only after the download succeeded, so a failed download keeps your old version:
```bash
t=; d=~/.local/bin; mkdir -p "$d" && [ ! -d "$d/api_gate" ] && t=$(mktemp "$d/.api_gate.XXXXXX") && curl -fsSL https://github.com/yasu-ai-jp/api_gate/releases/latest/download/api_gate-macos-arm64 -o "$t" && chmod 755 "$t" && mv -f "$t" "$d/api_gate" || { [ -n "$t" ] && rm -f "$t"; false; }
```
Windows (PowerShell). It puts the file in `%LOCALAPPDATA%\api_gate`, the same careful way:
```powershell
$d="$env:LOCALAPPDATA\api_gate"; New-Item -ItemType Directory -Force $d -ErrorAction Stop | Out-Null; $t=Join-Path $d ("api_gate." + [guid]::NewGuid() + ".tmp"); try { Invoke-WebRequest https://github.com/yasu-ai-jp/api_gate/releases/latest/download/api_gate-windows-x86_64.exe -UseBasicParsing -OutFile $t -ErrorAction Stop; if (Test-Path -LiteralPath (Join-Path $d "api_gate.exe") -PathType Container) { throw "api_gate.exe is a folder" }; Move-Item -LiteralPath $t -Destination (Join-Path $d "api_gate.exe") -Force -ErrorAction Stop } finally { Remove-Item -LiteralPath $t -ErrorAction SilentlyContinue }
```
Then add `~/.local/bin` (macOS/Linux) or `%LOCALAPPDATA%\api_gate` (Windows) to your `PATH`, or run the file by its full path. Check it works (this is the ready-made binary, which knows only the example ledger):
```bash
~/.local/bin/api_gate --selftest          # Windows: & "$env:LOCALAPPDATA\api_gate\api_gate.exe" --selftest
```

- No network use by the tool itself. The gate itself writes no files (output goes to stdout / stderr only)
- Built for unattended scripts (cron, agents) that should never spend money by accident
- The install location is used as you give it: if `~/.local/bin` (or `%LOCALAPPDATA%\api_gate`) is a link or junction, the file is written where it points
- The one-line install checks the target and then replaces it in two separate steps, so it does not protect against someone else changing that folder while it runs. Use a folder only you can write to

## Why
Scheduled jobs and AI agents read keys from the environment. If a paid key is there, any code path can use it, and a bill arrives later. `api_gate` turns that around: the paid keys you list in the ledger are **off unless you switch them on**, per key, for the run you intend. (A key that is not in the ledger is not stopped.)

## Three kinds of keys
Keep them apart in the ledger. Mixing them reverses the size of the risk.

| Kind | Meaning | Gate |
|---|---|---|
| free | Nothing paid, no way to pay. Over the quota it just stops | not gated |
| prepaid | Only what you deposited. Stops when empty. Not free | gated (when listed in the ledger) |
| postpaid | Billed afterwards. Unbounded unless you set a cap. Most dangerous | gated (when listed in the ledger) |

## Install
1. Download the file for your system (see the top of this page). On macOS and Linux run `chmod +x` on it (a downloaded file is not executable), then create the folder and move the file there under the name `api_gate`: `mkdir -p ~/.local/bin && mv api_gate-macos-arm64 ~/.local/bin/api_gate`. On Windows create the folder (`New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\api_gate"`) and move `api_gate-windows-x86_64.exe` to `%LOCALAPPDATA%\api_gate\api_gate.exe` (rename it to `api_gate.exe`). A file downloaded with a browser on macOS is quarantined and the binary has no Developer ID signature and is not notarized, so macOS may refuse to open it: use the one-line install above (curl does not quarantine), or remove the mark yourself with `xattr -d com.apple.quarantine <file>` if you trust the file.
2. Or build it yourself (Rust 1.78 or newer):
   ```bash
   git clone https://github.com/yasu-ai-jp/api_gate && cd api_gate
   cargo build --release
   ./target/release/api_gate --selftest         # Windows: .\target\release\api_gate.exe --selftest
   # copy it under a different name than the ready-made one (see "Two copies" below)
   mkdir -p ~/.local/bin && install -m 755 target/release/api_gate ~/.local/bin/api_gate-mine
   # Windows: New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\api_gate" -ErrorAction Stop | Out-Null; Copy-Item -Force .\target\release\api_gate.exe "$env:LOCALAPPDATA\api_gate\api_gate-mine.exe" -ErrorAction Stop
   ```
   (`cargo install --git https://github.com/yasu-ai-jp/api_gate` also works, but it installs the example ledger only.)

The ledger is compiled into the binary (see the next section), so to use your own keys you build it yourself after editing the ledger. The downloaded binary only knows the example entries.

**Two copies, two names (so an update cannot bring the example ledger back).** The ready-made binary lives at `~/.local/bin/api_gate` (Windows: `%LOCALAPPDATA%\api_gate\api_gate.exe`), the place the one-line install writes to. **The binary you built with your own ledger goes to a different name: `~/.local/bin/api_gate-mine` (Windows: `%LOCALAPPDATA%\api_gate\api_gate-mine.exe`)**, as in the build step above. Never copy your own build over `api_gate`: running the one-line install again (to update) would replace it with the example ledger, and your own keys would pass through. Every example below runs `api_gate-mine` by its full path, because a plain `api_gate` may start another copy that is earlier on your `PATH` (check with `which -a api_gate`, Windows: `where.exe api_gate`) and a copy with the example ledger lets your own keys pass through. After copying, run `~/.local/bin/api_gate-mine` (no arguments) and check that your keys are in the list. When you build again after a new release, repeat the copy to `api_gate-mine`.

## Quick start
1. Run the self test once, before you edit anything: `~/.local/bin/api_gate --selftest` (the ready-made binary; exit code 0 = pass). It checks the gate with the example paid key and its flag (`EXAMPLE_API_KEY` / `EXAMPLE_OK`), so it will fail after you remove that entry. It runs on an in-memory copy of the environment, so it never reads or changes yours
2. Edit the ledger at the top of `src/lib.rs` (`PAID_KEYS` = paid keys, `FREE_KEYS` = free keys). The entries in the file are examples only. In the key and flag fields write only environment variable names, and never write a key value anywhere in the ledger, notes included. Then build again (`cargo build --release`) and copy the result to `~/.local/bin/api_gate-mine` as shown in Install
3. See the ledger and which flags are on: `~/.local/bin/api_gate-mine` (for each paid key it shows only whether it is set, never its value; free keys are listed with their notes)

## Use it from a shell script or another language
`api_gate key NAME [PURPOSE]` is the gate for programs that are not written in Rust:

Keep shell tracing (`set -x`, `bash -x`) off around this call: the shell would print the key value to stderr (and into any log of it), and `api_gate` cannot prevent that.

```bash
set +x                          # shell tracing must be off here: with `set -x` / `bash -x` the shell prints the value into stderr (and logs)
gate=~/.local/bin/api_gate-mine # the binary you built and copied there (see Install)
value=$("$gate" key EXAMPLE_API_KEY "nightly summary") && status=0 || status=$?
if [ "$status" -eq 1 ]; then
  exit 0                 # blocked: skip this run
elif [ "$status" -ne 0 ]; then
  exit "$status"         # not installed (127), bad arguments (2), output failure (3): do not hide it
fi
[ -n "$value" ] || exit 0   # allowed but the key is not set: skip too
```

Only exit code 1 means "blocked". Any other non-zero code is a failure of the tool or its setup, so the example passes it on. `$(...)` removes trailing line breaks from the value, so this example is for keys that do not end with a line break (API keys normally do not).

| Result | stdout | stderr | exit code |
|---|---|---|---|
| allowed and the key is set | the value | – | 0 |
| allowed but the key is not set | (nothing) | – | 0 |
| blocked | (nothing) | the one-line message | 1 |
| no `NAME`, an empty `NAME`, a `NAME` that contains `=` (give the variable name only, not `NAME=VALUE`; the message never shows what was given), or `NAME` / `PURPOSE` is not valid UTF-8 | (nothing) | usage / message | 2 |
| the output could not be written (for example a closed pipe), or on Windows there is no standard output handle or the value is not valid Unicode | (nothing, or a part of the value: throw it away) | a message without the value | 3 |

This command prints the key value on purpose (that is its job), followed by one line break. On Unix the bytes are written unchanged, even if they are not valid UTF-8. On Windows the value is written as UTF-8, and a value that is not valid Unicode is not written at all (exit code 3). A failed write to stderr never changes the exit code. The ledger display and `--selftest` use exit code 3 too when their output cannot be written. Nothing else in the tool prints a value. `key` is chosen by the first argument only, so a `PURPOSE` such as `--selftest` is just text. The purpose appears in the stop message (a line break in it is written as `\n`), so do not put secrets in it.

Turn a key on for one run only:
```bash
EXAMPLE_OK=1 your_tool
```
The flag is also passed on to any child process that run starts.

A flag is **on** for any value except empty, `0`, `no`, `off` and `false` (case and surrounding spaces are ignored, so `OFF` and ` False ` are off too). Any other value, such as `1`, `yes` or `disabled`, turns it **on**.
Keys that are not in the paid ledger are passed through. A paid key is blocked if its flag name is missing, empty, the name of any key in the ledger (paid or free), or shared with another paid key. **Each paid key needs its own flag, and the flag must not be a key variable**: otherwise setting a key alone would switch it on, or one flag would switch on several keys.
**Key and flag names in the ledger must be ASCII.** A non-ASCII name in the built-in tables stops the build; in a ledger made at run time every paid key is blocked. On Windows a non-ASCII key name is also blocked when you ask for it, because Windows could treat it as the same variable as an ASCII one. On Windows, ASCII letters in names are compared without case, as Windows does for environment variables; two paid entries that differ only in case are treated as a setup error and blocked. Two entries with exactly the same name are also blocked.

## Use it as a Rust library
```toml
[dependencies]
api_gate = { git = "https://github.com/yasu-ai-jp/api_gate" }
```
```rust
use api_gate::{is_allowed_with, key_with, Entry, Ledger, SystemEnv};

const PAID: &[(&str, Entry)] = &[("MY_API_KEY", Entry {
    flag: "MY_API_OK",
    pay_type: "prepaid",
    cost: "pay as you go; stops when the balance is empty",
    decision: "only for the nightly job",
    gatekeeper: "my_tool",
    })];
const FREE: &[(&str, &str)] = &[];
const MY_LEDGER: Ledger = Ledger { paid: PAID, free: FREE };

fn nightly_summary() {
    // Ok(value) when allowed ("" if the key is not set); Err(message) when blocked
    let Ok(value) = key_with(&MY_LEDGER, &SystemEnv, "MY_API_KEY", "nightly summary") else { return };
    if value.is_empty() {
        return; // skip the API call. Do not create a client with an empty key
    }
    // call the API with value
}
```
`is_allowed_with(&MY_LEDGER, &SystemEnv, "MY_API_KEY")` gives `true` / `false`. `api_gate::is_allowed(name)` and `api_gate::get_key(name, purpose)` do the same against the built-in ledger in `src/lib.rs` (`get_key` prints the message on stdout and returns `""` when blocked, so a scheduled job is skipped instead of stopped).

| Python version | Rust |
|---|---|
| `使ってよいか(鍵名)` | `is_allowed(key_name)` / `is_allowed_with(&ledger, &env, key_name)` |
| `鍵(鍵名, 用途)` | `get_key(key_name, purpose)` / `key_with(&ledger, &env, key_name, purpose)` |
| `台帳を見せる()` | `show_ledger()` / `ledger_report_with(&ledger, &env)` |
| `有料の鍵` / `無料の鍵` | `PAID_KEYS` / `FREE_KEYS` |
| `"旗"` `"払い方"` `"費用"` `"決定"` `"門番"` | `Entry { flag, pay_type, cost, decision, gatekeeper }` |

## Ledger entry
```rust
pub const PAID_KEYS: &[(&str, Entry)] = &[
    ("EXAMPLE_API_KEY", Entry {
        flag: "EXAMPLE_OK",                 // the environment variable that switches it on
        pay_type: "🟡 前払い(残高制)",         // how it is paid: prepaid / postpaid
        cost: "...",                        // cost note
        decision: "...",                    // what was decided about using it (shown when blocked)
        gatekeeper: "your_tool",            // which tool goes through this gate
    }),
];
```
An empty string means "not set": an entry with an empty `flag` is always blocked, and empty notes are shown as `?` in the ledger display.

## What it cannot stop
- It only stops code that asks the gate. A program that reads the key straight from the environment is not stopped
- The ledger is compiled in. Anyone who can change or replace the binary can change the ledger
- It does not set a spending cap at the provider. Set one there too, especially for postpaid keys
- When the flag is on, the value comes from the environment variable named by the key (or "" if it is not set). The gate does not read key files or any other store
- A flag also counts as on if the variable was already set when the program started (by the parent shell, CI, or another tool) to a value that counts as on. Use a dedicated flag name per key that is normally unset. Do not use common names such as `CI`, or the name of a key outside the ledger
- The ledger display, `--selftest` and the messages are UTF-8 text and use emoji. The value printed by `key` is not text-converted: on Unix it is the raw bytes of the environment variable (not necessarily UTF-8, so read it as bytes), on Windows it is UTF-8
- On Windows, a process started without a standard output handle (for example detached from the console) makes Rust discard what it writes and report success. `api_gate` therefore checks that the handle exists before it writes the value, the ledger display or the self test, and exits with 3 and a message on stderr if it does not. This check could not be run on a real Windows machine in my tests (the Unix tests cannot start a process without the handle), so treat it as untested there. Start it with its output connected to a pipe or the console

## Differences from the Python version
- `api_gate key NAME [PURPOSE]` is new
- Two paid entries with exactly the same name are blocked (the Python dict would keep the later one)
- Names in the ledger must be ASCII (a non-ASCII name stops the build, or blocks every paid key when the ledger is made at run time), and on Windows a non-ASCII key name is blocked; Python allows them. On Windows only ASCII letters are folded when comparing names
- A line break in the purpose, the key name or the decision note is written as `\n` in the stop message
- Values that are not valid UTF-8 are passed on unchanged (`get_key`; the `key` command on Unix). On Windows the `key` command refuses a value that is not valid Unicode
- `--selftest` runs on an in-memory copy of the environment (the output is the same)
- Empty text in a ledger entry means "not set" and shows as `?`
- On Windows, when the process has no standard output handle, the ledger display and `--selftest` exit with 3 as well (see the table above)

## How the speed was measured
Running `api_gate` (the ledger display) 300 times in a row from a Python `subprocess.run` loop, output discarded, averaged; 6 rounds, Rust and Python alternating within a round (2026-12-15, macOS 27 on Apple silicon arm64, release build, Python 3.10.7 running `python3 api_gate.py`). Per round, per run (Rust / Python, ms): 39.8 / 102.7, 41.2 / 78.7, 21.1 / 36.5, 20.0 / 39.3, 21.4 / 42.5, 22.1 / 48.2 (Rust 20.0–41.2, Python 36.5–102.7); the Rust version took 0.39–0.58 of the Python time in every round. The machine was busy during some rounds, so the absolute times move a lot and only the ratio is worth reading. A rough startup comparison on one machine, not a benchmark suite; the loop's own process-start cost is included in both.

## License
MIT (see `LICENSE`).
