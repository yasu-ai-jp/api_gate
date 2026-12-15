# Releasing

This repository first held the Python version of api_gate. Before the Rust version replaces it, keep the Python version under a `v0.1` tag. Do this once, before anything else:

0. Tag the last commit that still has the Python version, push the tag, then replace the contents with this Rust version:
   ```
   git tag -a v0.1 -m "Python version" <hash of the last Python commit>
   git push origin v0.1
   # replace the repository contents with the Rust version, commit, push
   ```
   Then continue with step 1 and release the Rust version as `v1.0.0`. Pushing `v0.1` starts nothing, because the workflow file does not exist at the Python commit.

1. Update `version` in `Cargo.toml` (this release: `1.0.0`) and run `cargo build` so `Cargo.lock` follows. Commit both.
2. Run the checks locally:
   ```bash
   cargo test
   cargo clippy --all-targets
   ```
3. Tag and push:
   ```bash
   git tag v1.0.0        # same number as Cargo.toml
   git push origin v1.0.0
   ```
4. The `release` workflow (`.github/workflows/release.yml`) starts on the `v*` tag. It runs `cargo test` on Linux, macOS and Windows, builds `api_gate` for macOS arm64, macOS x86_64, Linux x86_64 (musl) and Windows x86_64, and attaches the four binaries to a GitHub Release under fixed names (`api_gate-macos-arm64`, `api_gate-macos-x86_64`, `api_gate-linux-x86_64`, `api_gate-windows-x86_64.exe`), so that `.../releases/latest/download/<name>` points at the newest published release (the link works only once a release with the four files is published). The README's one-line install commands use these names; keep them in sync with `release.yml`.
5. Open the Release page and check that the four files are attached. Then download one for your system and check it: on macOS/Linux `chmod +x` it first (files built in the workflow lose the executable bit), then run `./api_gate-<system> --selftest` (Windows: `.\api_gate-windows-x86_64.exe --selftest`); it must exit 0. Also try the one-line install from the README. A binary downloaded with a browser on macOS is quarantined and has no Developer ID signature or notarization, so Gatekeeper may refuse it: see "Install" in the README for the workaround (`xattr -d com.apple.quarantine`, or the curl one-line install).

Notes
- Binaries are built with the example ledger. Users who need their own keys edit `src/lib.rs` and build again (see the README).
- The Windows build links the C runtime statically (`.cargo/config.toml`), so no Visual C++ Redistributable is needed. The upload and the release step fail if any of the four files is missing.
- Builds use `--locked`, so keep `Cargo.lock` committed.
