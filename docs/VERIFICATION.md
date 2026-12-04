# Verification

The honesty ledger. Every user-facing claim GitSafe Desktop makes about itself
should be traceable to something here, and the statuses should be accurate.

**Legend:** ✅ measured · 🟡 partially verified · ⬜ not yet verified · ❌ known broken

This file is updated when something is verified _or_ when a claim is removed.
An empty table below is not an oversight — it is the current, honest state.

---

## Current status

Measured on **2026-12-03**: Windows 11, Rust 1.95.0, Node 24.20.0, git 2.45.1.

| Claim                                             | Status | Evidence                                                                                                                |
| ------------------------------------------------- | :----: | ----------------------------------------------------------------------------------------------------------------------- |
| A Tauri window opens with the foundation shell    |   ✅   | Built and launched; the user confirmed the window and sign-in work                                                      |
| `cargo test` passes on the Rust core              |   ✅   | `test result: ok. 64 passed; 0 failed`                                                                                  |
| `cargo clippy -D warnings` is clean               |   ✅   | `Finished` with no warnings (`--all-targets`)                                                                           |
| `npm run typecheck` / `lint` / `test` pass        |   ✅   | tsc clean; ESLint 0 warnings; Vitest 28 passed (10 files)                                                               |
| The IPC bridge returns build metadata             |   🟡   | `system_info` unit-tested through a mocked `invoke`; the launched binary logged no bridge error                         |
| Logs redact GitHub/OAuth token shapes             |   ✅   | 3 redaction unit tests pass                                                                                             |
| Backup status vocabulary is complete              |   ✅   | Every status has a label/tone; mapping and `worstOf` tests pass                                                         |
| The dev gallery renders every primitive           |   🟡   | `/kitchen-sink` route and component tests pass; not seen in a rendered window                                           |
| Frontend build and bundle budget                  |   ✅   | 95.9 kB gzipped main JS (+3.2 kB lazy window chunk), under the 300 kB budget                                            |
| Light and dark themes are consistent              |   ✅   | Both themes rendered to static screenshots and switched in the running app (user-confirmed); `resolveTheme` unit-tested |
| GitHub device flow works with no client secret    |   ✅   | Device-code and pending-poll smoke-tested against the real OAuth App; the user confirmed sign-in works in the app       |
| Tokens are kept only in the OS keychain           |   🟡   | Keychain probe and session-only fallback are wired; not inspected in Credential Manager                                 |
| A revoked or re-pointed token is discarded        |   ✅   | Provenance check and revocation handling in `auth::service`; unit tests cover the store/state                           |
| Local database persists state                     |   ✅   | 6 database tests: migrations idempotent, repo round-trip + cascade, backup lifecycle, settings, retention               |
| GitHub repository discovery works                 |   ✅   | The dashboard populated from the live API after the auto-fetch fix (user-confirmed)                                     |
| The backup engine produces a restorable bundle    |   ✅   | Integration tests bundle a real local mirror and detect an empty repository                                             |
| The token reaches git only through a header       |   ✅   | Unit test asserts the raw token is absent from git's environment; it is base64 inside `http.extraheader`                |
| Dashboard filters, counts and status              |   ✅   | `repo-selectors` tests cover search, every scope and the counts; the components typecheck                               |
| Backup history dialog and folder picker           |   🟡   | Wired and typechecked; not exercised in a rendered window                                                               |
| A live private-repository backup                  |   🟡   | Not yet run from the running app; the git mechanics are covered locally                                                 |
| CI is green on Windows, macOS and Linux           |   ✅   | Desktop CI run 47125182132: frontend, Ubuntu, Windows, macOS (Intel pool) and the dependency audit all green            |
| The release pipeline produces all installers      |   ✅   | Desktop Release run 47334688290 built Windows, Linux and both macOS targets; `Verify the draft` passed                  |
| The published builds run on real machines         |   🟡   | User confirmed the Linux `.deb` and the Windows portable `.zip` work; macOS and the Windows installer are untested      |
| Update payloads are signed, `latest.json` emitted |   ✅   | Release run 47334688290 signed all four platforms and uploaded a merged `latest.json`; the live endpoint returns it     |
| An installed build updates itself                 |   ⬜   | Needs one updater release installed by hand, then a patch release to prove the swap                                     |
| Settings persist across restarts                  |   ✅   | Settings round-trip test; the panel is wired but not visually confirmed                                                 |
| Notifications respect quiet hours                 |   ✅   | Quiet-hours window unit-tested, including the midnight wrap                                                             |
| The scheduler decides when a run is due           |   ✅   | `is_due` tests cover launch, interval and all-off                                                                       |
| Tray, single-instance and close-to-tray           |   🟡   | Wired and typechecked; not clicked through in a rendered window                                                         |

### Detail

- `cargo test --all-targets` ran 64 tests: the checked-in bindings' export tests,
  six database tests, the GitHub client tests, two backup integration tests that
  create a real repository and bundle it, and the settings / quiet-hours /
  scheduler / update tests.
- `npm run test` ran 28 tests across 10 files; `npm run build` produced 95.9 kB
  gzipped JS plus a 3.2 kB lazy chunk for the window-theme bridge.
- The device flow was smoke-tested directly against the real OAuth App client
  id: `POST https://github.com/login/device/code` returned a `user_code`,
  `verification_uri`, `expires_in` 899 and `interval` 5; polling before approval
  returned `authorization_pending`.
- `npm run tauri build -- --debug --no-bundle` built
  `src-tauri/target/debug/gitsafe-desktop.exe`.
- Running that binary wrote
  `%LOCALAPPDATA%\dev.gitsafe.desktop\logs\gitsafe.2026-12-03.log` containing
  `file logging enabled` and `gitsafe starting version="0.1.0"`.
- Desktop CI (run 47125182132) was green on Ubuntu, Windows and macOS. The macOS
  leg ran on `macos-15-intel`: GitHub's arm64 pool was cancelling jobs before
  they acquired a runner, so both macOS targets are built on the separate Intel
  pool (arm64 cross-compiled).
- Desktop Release (run 47127415430) built all four targets and `Verify the draft`
  passed. `desktop-v0.1.0` is published with the six installers, three portable
  archives and `SHA256SUMS.txt`; the Windows installer's hash was re-checked
  after publishing.
- The maintainer ran the published Linux `.deb` and Windows portable `.zip`
  successfully; the Windows installer/MSI and the macOS builds have not been run
  from the release.
- The auto-updater is wired end to end. Desktop Release run 47334688290 (tag
  `v0.2.8`) signed each platform's update payload and merged the four fragments
  into `latest.json`; the live endpoint
  `https://github.com/n4od/GitSafe/releases/latest/download/latest.json` returns
  the manifest with tag-pinned URLs and one signature per platform. `v0.2.8` is
  the first release carrying the updater, so it must be installed by hand; the
  swap itself is still unproven.
- M7 wires the tray, notifications with quiet hours, autostart, single-instance,
  window-state restore, close-to-tray, the in-app scheduler and the Settings
  panel.

## What is unproven, on purpose

- **A live private-repository backup has not been run from the app.** The git
  mechanics are covered by local integration tests; the network clone, the UI
  progress and the destination folder still need one real run.
- **The native surfaces have not been clicked through in a rendered window.**
  The tray, notifications, close-to-tray, autostart and window-state restore are
  wired and typechecked but not observed.
- **The scheduler has not been observed running a real interval in the app.**
  Its `is_due` decision is unit-tested.
- **The folder picker and backup history dialog have not been independently
  confirmed.** The dashboard and the live auto-fetch were used.
- **Interactive browser approval is not automated.** The device-code request and
  the pending poll are smoke-tested, but nothing in the repo completes GitHub's
  approval page.
- **Only two of the published artifacts have been run.** The maintainer confirmed
  the Linux `.deb` and the Windows portable `.zip` work; the Windows installer/MSI
  and the macOS builds have not been run from the release.
- **The self-update has not been observed.** `v0.2.8` is the first release with
  the updater and must be installed by hand; a later patch is what will prove an
  installed copy replaces itself.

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

# The app itself (set GITSAFE_GITHUB_CLIENT_ID first)
npm run tauri dev
```

Record the result of each here as it is run, replacing the status and adding the
observed output (test counts, binary size, log path).
