# Verification

The honesty ledger. Every user-facing claim GitSafe Desktop makes about itself
should be traceable to something here, and the statuses should be accurate.

**Legend:** ✅ measured · 🟡 partially verified · ⬜ not yet verified · ❌ known broken

This file is updated when something is verified _or_ when a claim is removed.
An empty table below is not an oversight — it is the current, honest state.

---

## Current status

Measured on **2026-12-03**: Windows 11, Rust 1.95.0, Node 24.20.0, git 2.45.1.

| Claim                                          | Status | Evidence                                                                                                                  |
| ---------------------------------------------- | :----: | ------------------------------------------------------------------------------------------------------------------------- |
| A Tauri window opens with the foundation shell |   🟡   | Built and launched `gitsafe-desktop.exe`; it logged startup. Window render not seen by a human                            |
| `cargo test` passes on the Rust core           |   ✅   | `test result: ok. 20 passed; 0 failed`                                                                                    |
| `cargo clippy -D warnings` is clean            |   ✅   | `Finished` with no warnings (`--all-targets`)                                                                             |
| `npm run typecheck` / `lint` / `test` pass     |   ✅   | tsc clean; ESLint 0 warnings; Vitest 18 passed (7 files)                                                                  |
| The IPC bridge returns build metadata          |   🟡   | `system_info` unit-tested through a mocked `invoke`; the launched binary logged no bridge error                           |
| Logs redact GitHub/OAuth token shapes          |   ✅   | 3 redaction unit tests pass                                                                                               |
| Backup status vocabulary is complete           |   ✅   | Every status has a label/tone; mapping and `worstOf` tests pass                                                           |
| The dev gallery renders every primitive        |   🟡   | `/kitchen-sink` route and component tests pass; not seen in a rendered window                                             |
| Frontend build and bundle budget               |   ✅   | 86.4 kB gzipped JS, under the 300 kB budget                                                                               |
| GitHub device flow works with no client secret |   🟡   | Device-code request smoke-tested with the OAuth App client id (code issued, 899 s expiry); the browser auto-open fix was confirmed working by the user; full account view not independently verified |
| Tokens are kept only in the OS keychain        |   🟡   | Keychain probe and session-only fallback are wired; not inspected in Credential Manager                                   |
| A revoked or re-pointed token is discarded     |   ✅   | Provenance check and revocation handling in `auth::service`; unit tests cover the store/state                             |
| CI is green on Windows, macOS and Linux        |   ⬜   | Pending the first push of `desktop-ci.yml`                                                                                |

### Detail

- `cargo test --all-targets` ran 20 tests, including the ts-rs export tests that
  regenerate `src/lib/bindings/{SystemInfo,AuthState,AuthSession,AuthSnapshot}.ts`.
- `npm run test` ran 18 tests across 7 files; `npm run build` produced 86.4 kB
  gzipped JS.
- The device-code endpoint was smoke-tested directly against the real OAuth App
  client id: `POST https://github.com/login/device/code` returned a `user_code`,
  `verification_uri`, `expires_in` 899 and `interval` 5.
- `npm run tauri build -- --debug --no-bundle` built
  `src-tauri/target/debug/gitsafe-desktop.exe`.
- Running that binary wrote
  `%LOCALAPPDATA%\dev.gitsafe.desktop\logs\gitsafe.2026-12-03.log` containing
  `file logging enabled` and `gitsafe starting version="0.1.0"`.

## What is unproven, on purpose

- **A window was not seen by a human.** The process ran and logged; nobody has
  confirmed the rendered UI on screen.
- **No browser approval has been completed.** The device-code request succeeds
  against the real OAuth App; the poll-to-token completion has not been run end
  to end.
- **No releases exist yet.** Nothing has been packaged or installed.
- **No backups have been taken.** The backup engine (M5) is not built.

## How to verify locally

```bash
# Rust
cargo test  --manifest-path src-tauri/Cargo.toml --all-targets
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo fmt   --manifest-path src-tauri/Cargo.toml --all -- --check

# Frontend
npm run typecheck
npm run lint
npm run test

# The app itself
npm run tauri dev
```

Record the result of each here as it is run, replacing the status and adding the
observed output (test counts, binary size, log path).
