# Verification

The honesty ledger. Every user-facing claim GitSafe Desktop makes about itself
should be traceable to something here, and the statuses should be accurate.

**Legend:** ✅ measured · 🟡 partially verified · ⬜ not yet verified · ❌ known broken

This file is updated when something is verified _or_ when a claim is removed.
An empty table below is not an oversight — it is the current, honest state.

---

## Current status

Measured on **2026-12-03**: Windows 11, Rust 1.95.0, Node 24.20.0, git 2.45.1.

| Claim                                          | Status | Evidence                                                                                        |
| ---------------------------------------------- | :----: | ----------------------------------------------------------------------------------------------- |
| A Tauri window opens with the foundation shell |   🟡   | Built and launched `gitsafe-desktop.exe`; it logged startup. Window render not seen by a human  |
| `cargo test` passes on the Rust core           |   ✅   | `test result: ok. 8 passed; 0 failed`                                                           |
| `cargo clippy -D warnings` is clean            |   ✅   | `Finished` with no warnings (`--all-targets`)                                                   |
| `npm run typecheck` / `lint` / `test` pass     |   ✅   | tsc clean; ESLint 0 warnings; Vitest 14 passed (6 files)                                        |
| The IPC bridge returns build metadata          |   🟡   | `system_info` unit-tested through a mocked `invoke`; the launched binary logged no bridge error |
| Logs redact GitHub/OAuth token shapes          |   ✅   | 3 redaction unit tests pass                                                                     |
| Backup status vocabulary is complete           |   ✅   | Every status has a label/tone; mapping and `worstOf` tests pass                                 |
| The dev gallery renders every primitive        |   🟡   | `/kitchen-sink` route and component tests pass; not seen in a rendered window                   |
| Frontend build and bundle budget               |   ✅   | 83.1 kB gzipped JS, under the 300 kB budget                                                     |
| Tokens are kept only in the OS keychain        |   ⬜   | Keychain custody lands in M2                                                                    |
| CI is green on Windows, macOS and Linux        |   ⬜   | Pending the first push of `desktop-ci.yml`                                                      |

### Detail

- `cargo test --all-targets` ran 8 tests, including
  `commands::system::export_bindings_systeminfo`, which regenerated
  `src/lib/bindings/SystemInfo.ts`.
- `npm run test` ran 14 tests across 6 files; `npm run build` produced 83.1 kB
  gzipped JS.
- `npm run tauri build -- --debug --no-bundle` built
  `src-tauri/target/debug/gitsafe-desktop.exe`.
- Running that binary wrote
  `%LOCALAPPDATA%\dev.gitsafe.desktop\logs\gitsafe.2026-12-03.log` containing
  `file logging enabled` and `gitsafe starting version="0.1.0"`.

## What is unproven, on purpose

- **A window was not seen by a human.** The process ran and logged; nobody has
  confirmed the rendered UI on screen.
- **No releases exist yet.** Nothing has been packaged or installed.
- **No backups have been taken.** The backup engine (M5) is not built.
- **No third-party authorization has run.** GitHub sign-in (M2) is not built.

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
