# GitSafe Desktop — Roadmap

Milestone plan for the local-first GitHub repository backup app
(Tauri v2 + Rust + React 19).

**How this works**

- This file is the single source of truth for _planned_ work. Shipped work is
  recorded in [CHANGELOG.md](../CHANGELOG.md).
- Tasks carry stable IDs (`M4-03`). Reference them in commits, PR titles, and
  changelog entries so progress is traceable in both directions.
- A milestone is done only when its **Exit criteria** are met — not when its
  checkboxes are ticked.
- Mark a task `**BLOCKED**` inline with the reason rather than silently leaving
  it open.

**Legend:** `[ ]` todo · `[x]` done · `**BLOCKED**` waiting on a decision or dependency
**Effort:** S ≤ 1 day · M = 2–4 days · L = 1–2 weeks (solo dev, unfamiliar codebase)

---

## Release map

| Version | Theme              | Milestones | Definition of done                                           |
| ------- | ------------------ | ---------- | ------------------------------------------------------------ |
| `0.1.0` | Back up locally    | M0 → M6    | Sign in, list repositories, back up to a folder, see history |
| `0.2.0` | Native & scheduled | M7         | Tray, notifications, autostart, scheduled backups            |
| `0.3.0` | Google Drive       | M8         | Drive as a destination, device-flow auth, no client secret   |
| `0.4.0` | Release-ready      | M9         | Unsigned installers on three OSes, plus auto-update          |

**Critical path:** M0 → M1 → M2 → M3 → M4 → M5 → M6. M8 depends on M3 and M4;
the rest parallelise.

---

## M0 — Foundation · S — **tasks complete, CI pending first push**

**Goal:** a Tauri window opens on Windows, macOS and Linux, and CI proves it.

- [x] `M0-01` Repository scaffold: `.gitignore`, `.editorconfig`, `.gitattributes`
- [x] `M0-02` `src-tauri` crate, `#![forbid(unsafe_code)]`, release profile (`lto`, `codegen-units=1`, `strip`)
- [x] `M0-03` `package.json`, Vite, React 19, TypeScript strict (`noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`)
- [x] `M0-04` Tailwind CSS wired to `src/styles/tokens.css`
- [x] `M0-05` `tauri.conf.json`: identifier `dev.gitsafe.desktop`, CSP without `unsafe-eval`, bundle targets for all three OSes
- [x] `M0-06` `capabilities/default.json` — minimal: no `shell`/`fs`/`http`
- [x] `M0-07` `error.rs`: `AppError` + `{ code, message, retryable }` serialization + redaction on serialize
- [x] `M0-08` `logging.rs`: `tracing` + daily-rolling file log + secret redaction layer
- [x] `M0-09` Root `.github/workflows/desktop-ci.yml`: fmt, clippy, `tsc`, eslint, vitest, three-OS backend matrix
- [x] `M0-10` Docs: README, ROADMAP, ARCHITECTURE, CHANGELOG, AGENTS, VERIFICATION, RELEASING

**Exit:** `npm run tauri dev` opens a window; the binary starts and writes a
redacted log; CI is green on all three OSes.

---

## M1 — Design system & shell · M — **complete (automated checks green; visual review pending)**

**Goal:** every visual primitive exists and is accessible.

- [x] `M1-01` Token palette mapped into Tailwind
- [x] `M1-02` Primitives: `Button`, `Badge`, `Card`, `Spinner`, `Tooltip`, `Toast`, `Skeleton`, `ProgressBar`
- [x] `M1-03` App shell: `TitleBar`, `StatusBar`, `EmptyState`, `ErrorBoundary`
- [x] `M1-04` `useMotionAllowed()` — gates animation on `prefers-reduced-motion` and `visibilityState`
- [x] `M1-05` Canonical backup-status vocabulary + mapping tests
- [x] `M1-06` Dev-only `/kitchen-sink` route rendering every primitive in every state
- [x] `M1-07` Focus-visible rings and AA-contrast tokens (automated a11y audit lands in M9-02)

**Exit:** the kitchen-sink route renders and the status vocabulary has mapping
tests. A human visual/a11y review of the rendered window is still pending.

---

## M2 — Authentication · L — **complete for an OAuth App**

**Goal:** real "Sign in with GitHub", tokens only in the OS keychain.

- [x] `M2-01` README: registering an OAuth App with device flow enabled
- [x] `M2-02` `device_flow.rs` state machine: `SignedOut → RequestingCode → AwaitingUser → Polling → Authorized | Denied | Expired | Failed`, cancellable
- [x] `M2-03` `slow_down` handling (+5s cumulative), `authorization_pending` continues, every terminal code maps to a distinct `AppError`
- [x] `M2-04` `opener` launches the verification URI; UI shows the code with copy + countdown
- [x] `M2-05` Keychain token store + session-only fallback; probe at startup
- [x] `M2-06` Token records the client id that minted it; a mismatch discards it
- [x] `M2-07` Config resolves runtime-first, compile-time second for client id and scopes
- [x] `M2-08` `AuthPanel` signed-in/out states, `DeviceCodeCard`, sign out

**Exit:** a packaged build signs in with no client secret; a revoked token is
detected and the user is asked to re-authorize. Note: OAuth App tokens do not
expire, so there is no refresh path (a GitHub App with expiring tokens would
need one in a later milestone).

---

## M3 — Persistence · M — **complete**

**Goal:** durable local state with a schema that can evolve.

- [x] `M3-01` `rusqlite` (bundled), single `Mutex<Connection>`, WAL, `PRAGMA foreign_keys = ON`
- [x] `M3-02` Hand-rolled migrations: `include_str!`, transaction, `schema_migrations` ledger, idempotent on every launch
- [x] `M3-03` Tables: `meta`, `accounts`, `repositories`, `backups`, `settings`
- [x] `M3-04` DAOs for repositories, backups and settings
- [x] `M3-05` Retention sweep for old backup rows, separate from migrations (bundle-file deletion belongs to the backup engine in M5)

**Exit:** a fresh launch creates the schema; a second launch skips applied
migrations; DAO tests pass (6 database tests).

---

## M4 — GitHub client · M — **complete**

**Goal:** reliable, rate-aware repository discovery.

- [x] `M4-01` `reqwest` client, timeouts, GitHub API version header
- [x] `M4-02` `github/endpoints.rs` + `models.rs`
- [x] `M4-03` Paginated `GET /user/repos?affiliation=owner,collaborator,organization_member`
- [x] `M4-04` `ETag` cache and rate-limit budget (proactive backoff belongs to the M7 scheduler)
- [x] `M4-05` Error mapping: 401 → re-auth; 403 with `X-RateLimit-Remaining: 0` → rate limited; secondary rate limit → `Retry-After`; SAML 403 → its own code; 404 → not found
- [x] `M4-06` `GET /user` identity

**Exit:** the signed-in screen lists all accessible repositories after a Refresh;
a rate-limited response maps to a distinct error instead of signing the user
out.

---

## M5 — Backup engine · L — **complete**

**Goal:** produce a correct, restorable bundle without leaking the token.

- [x] `M5-01` Validate `git` on PATH and version ≥ 2.31
- [x] `M5-02` Per-job temp dir; `git clone --mirror` with the token via `http.extraheader` environment config (never argv or URLs)
- [x] `M5-03` `git bundle create <path> --all`; detect and record "refusing to create empty bundle"
- [x] `M5-04` Name bundles `<owner>__<repo>_<timestamp>.bundle`; sanitize segments
- [x] `M5-05` SHA-256 of the finished bundle; size; commit count
- [x] `M5-06` Atomic move into the destination folder (rename, copy fallback across volumes)
- [x] `M5-07` Cancellation via process kill; temp dirs clean themselves up
- [x] `M5-08` One backup at a time per repository; a two-slot global concurrency cap
- [x] `M5-09` Progress phase events (`cloning`, `bundling`, `hashing`, `moving`) and redacted errors; byte-level upload progress arrives with Drive in M8
- [x] `M5-10` Skip unchanged repositories (compare `pushed_at` with the last successful backup)

**Exit:** the engine produces a restorable bundle from a real mirror (integration
tests) and detects an empty repository. A live private-repository backup from the
running app remains a manual check. The token never appears in argv or as a raw
environment value.

---

## M6 — Dashboard & jobs UI · L — **complete**

**Goal:** the version 0.1.0 product.

- [x] `M6-01` `repos_available`, `repos_list`, `repos_refresh`, `repos_set_selected`
- [x] `M6-02` Dashboard grid and repo cards with backup status + last backup time
- [x] `M6-03` Filter bar: search, all/private/public, backed-up/never
- [x] `M6-04` Per-repo "Back up" and "Back up all"
- [x] `M6-05` Live progress bar driven by backup progress events
- [x] `M6-06` Job history per repository, with reveal-in-folder
- [x] `M6-07` Destination-folder picker (`tauri-plugin-dialog`)
- [x] `M6-08` Toasts, empty states, error surfaces

**Exit:** `0.1.0` — sign in, choose a folder, back up everything, watch it, and
find the bundles and history afterwards. The dashboard is functional; a live
backup run from the running app is the remaining manual check.

---

## M7 — Native & scheduling · M — **complete**

- [x] `M7-01` Tray icon + menu (Open, Back up all, Quit)
- [x] `M7-02` Notifications with quiet hours
- [x] `M7-03` Autostart, single-instance, window-state restore
- [x] `M7-04` Close-to-tray behavior
- [x] `M7-05` Scheduler: interval + on-launch; skip fresh (< 20 h) or unchanged repositories
- [x] `M7-06` Settings panel (destination, schedule, notifications, retention, autostart, close-to-tray); concurrency stays fixed at two in this build

**Exit:** `0.2.0` — backups run on a schedule while the app is running, and the
app reports through native surfaces. The native surfaces have not been clicked
through in a rendered window yet.

---

## M8 — Google Drive · L

- [ ] `M8-01` Google **device flow** (TV/limited-input client), `drive.file` scope
- [ ] `M8-02` Drive folder create/lookup for GitSafe
- [ ] `M8-03` Resumable upload; replace an existing file by id to avoid duplicates
- [ ] `M8-04` Revision policy (bounded growth) + SHA-256 skip when unchanged
- [ ] `M8-05` Retry with exponential backoff; quota display
- [ ] `M8-06` Disconnect + token revocation
- [ ] `M8-07` Per-user, per-destination history

**Exit:** `0.3.0` — the destination can be Google Drive, with no client secret
in the binary.

---

## M9 — Hardening & release · M

- [ ] `M9-01` Perf budgets measured and recorded
- [ ] `M9-02` Accessibility audit
- [ ] `M9-03` End-to-end backup test
- [ ] `M9-04` Bundle budget gate in CI
- [x] `M9-05` Portable packaging (Windows `.zip`, macOS `.app` `.tar.gz`; the Linux AppImage is already portable)
- [x] `M9-06` Root `.github/workflows/desktop-release.yml`: draft release, version-less assets, `SHA256SUMS.txt`, `latest.json`
- [x] `M9-07` Auto-update wiring (minisign key, updater endpoint)
- [ ] `M9-08` `VERIFICATION.md` updated with what was actually proven

**Exit:** `0.4.0` — unsigned installers on three OSes plus auto-update.
