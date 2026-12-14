# api_gate — paid API keys are blocked by default

[日本語](README.ja.md)

A single Python file that sits between your scripts and the API keys that cost money. A paid key is handed out only while its **OK flag** (an environment variable) is on. With the flag off, your script gets an empty string and a one-line message, as if the key were not set.

- One file, standard library only. No network. The gate itself writes no files (output goes to stdout only; Python may create `__pycache__` when you import it, as with any module)
- Built for unattended scripts (cron, agents) that should never spend money by accident

## Why
Scheduled jobs and AI agents read keys from the environment. If a paid key is there, any code path can use it, and a bill arrives later. `api_gate` turns that around: paid keys are **off unless you switch them on**, per key, for the run you intend.

## Three kinds of keys
Keep them apart in the ledger. Mixing them reverses the size of the risk.

| Kind | Meaning | Gate |
|---|---|---|
| free | Nothing paid, no way to pay. Over the quota it just stops | not gated |
| prepaid | Only what you deposited. Stops when empty. Not free | gated |
| postpaid | Billed afterwards. Unbounded unless you set a cap. Most dangerous | gated |

## Quick start
1. Copy `api_gate.py` next to your scripts
2. Run the self test once, before you edit anything: `python3 api_gate.py --selftest` (exit code 0 = pass). It checks the gate with the example paid key and its flag (`EXAMPLE_API_KEY` / `EXAMPLE_OK`), so it will fail after you remove that entry
3. Edit the ledger at the top (`有料の鍵` = paid keys, `無料の鍵` = free keys). The entries in the file are examples only
4. See the ledger and which flags are on: `python3 api_gate.py` (for each paid key it shows only whether it is set, never its value; free keys are listed with their notes)

## Use it in your code
```python
from api_gate import 使ってよいか, 鍵   # "may I use it", "key"

if 使ってよいか("EXAMPLE_API_KEY"):     # True only while EXAMPLE_OK is on
    ...

def nightly_summary():
    value = 鍵("EXAMPLE_API_KEY", "nightly summary")   # the value; "" (with a message) when blocked; "" (no message) when the key is not set
    if not value:
        return   # skip the API call. Do not create a client with an empty key: some SDKs then look for credentials elsewhere
    ...          # call the API with value
```

Turn a key on for one run only:
```bash
EXAMPLE_OK=1 python3 your_tool.py
```
The flag is also passed on to any child process that run starts.

A flag is **on** for any value except empty, `0`, `no`, `off` and `false` (case and surrounding spaces are ignored, so `OFF` and ` False ` are off too). Any other value, such as `1`, `yes` or `disabled`, turns it **on**.
Keys that are not in the paid ledger are passed through (`使ってよいか` returns `True`). A paid key is blocked if its flag name (`"旗"`) is missing, empty, the name of any key in the ledger (paid or free), or shared with another paid key. **Each paid key needs its own flag, and the flag must not be a key variable**: otherwise setting a key alone would switch it on, or one flag would switch on several keys.
On Windows, names are compared without case, as Windows does for environment variables; two paid entries that differ only in case are treated as a setup error and blocked.

## Ledger entry
```python
有料の鍵 = {
    "EXAMPLE_API_KEY": {
        "旗": "EXAMPLE_OK",              # flag: the environment variable that switches it on
        "払い方": "🟡 前払い(残高制)",      # how it is paid: prepaid / postpaid
        "費用": "...",                    # cost note
        "決定": "...",                    # what was decided about using it (shown when blocked)
        "門番": "your_tool.py",           # which tool goes through this gate
    },
}
```

## What it cannot stop
- It only stops code that asks the gate. A script that reads the key straight from the environment is not stopped
- Python finds modules as usual (script folder, `PYTHONPATH`). Use it only from folders and paths you trust
- It does not set a spending cap at the provider. Set one there too, especially for postpaid keys
- When the flag is on, the value comes from the environment variable of the same name (or "" if it is not set). The gate does not read key files or any other store
- A flag also counts as on if the variable was already set when the script started (by the parent shell, CI, or another tool). Use a dedicated flag name per key that is normally unset. Do not use common names such as `CI`, or the name of a key outside the ledger

## License
MIT (see `LICENSE`).
