# Changelog

All notable changes to **GitSafe Desktop** are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

**Scope:** this file records what has actually shipped or landed on the desktop
branch. Forward-looking work lives in [ROADMAP.md](./docs/ROADMAP.md) — do not
duplicate it here. Every entry should be traceable to a roadmap task ID
(`M0-02`, etc.) where one exists.

---

## [Unreleased]

_Nothing yet._

---

## [0.2.11] — 2026-12-04

### Changed

- **Maintenance release.** No user-facing changes. Cut to verify in-app
  auto-update with the new progress UI: `0.2.10` is installed by hand, and an
  installed copy of it should show a download progress bar as it installs this
  one.

---

## [0.2.10] — 2026-12-04

### Added

- **Update download progress.** Settings now shows a determinate progress bar
  (bytes received over `Content-Length`) while an update downloads, then switches
  to a spinner and "Installing… the app will restart" once the payload is
  verified and the installer takes over.

### Fixed

- **Settings actions stay visible.** Cancel and Save are pinned to the bottom of
  the dialog instead of scrolling away with the fields, so a long Settings list no
  longer hides them below the fold.

---

## [0.2.9] — 2026-12-04

### Changed

- **Maintenance release.** No user-facing changes. Cut to verify in-app
  auto-update: `0.2.8` was the first release carrying the updater, and an
  installed copy of it should offer and install this one.

## [0.2.8] — 2026-12-04

### Added

- **README banner and product shot.** A new hero banner and a real app
  screenshot, plus a GitHub social-preview card, under `docs/images/`. The README
  now opens with the banner and shows the dashboard under "What it looks like".
- **Auto-update.** The app can check for, download and install newer releases
  through `tauri-plugin-updater`, gated by a "Check for updates when the app
  starts" setting. The release workflow signs each platform's update payload and
  publishes a merged `latest.json`.

### Removed

- **Stale pre-redesign icon assets.** Deleted `src-tauri/app-icon.png` and the
  `scripts/generate-app-icon.ps1` generator that produced it — the old blue
  two-commit mark. The icon set is generated from
  `src-tauri/icons/icon-source.svg`.

---

## [0.2.7] — 2026-12-04

### Changed

- **Borderless surfaces in both themes.** Depth now comes from surface tone
  rather than 1px outlines — a lighter card in dark, a soft shadow in light. The
  card, sidebar, chip, input, button and divider borders are gone in light and
  dark alike; only the window frame and overlays keep edges. The dark palette
  was lifted so cards read clearly above the canvas.
- **Two-column repository grid.** The dashboard switches to two columns at
  1024px instead of 1280px, so it is two-up in the default 1180px window and
  still one-up on narrow windows.

---

## [0.2.6] — 2026-12-03

### Added

- **Dark theme.** A second full theme beside the light identity, switchable as
  System / Light / Dark from a menu in the title bar. The choice is applied
  before first paint (no flash), follows the OS while set to System, survives a
  restart, and syncs the native window chrome. Dark surfaces gain depth from
  raised greys and hairline borders rather than shadows, and the local-archive
  panel becomes an elevated, coral-tinted focal card.

### Changed

- Repository monogram tints, card and button shadows, the tooltip and avatar
  contrast, and the active filter chip now derive from theme tokens, so both
  themes share one palette definition in `src/styles/tokens.css`.

---

## [0.2.5] — 2026-12-03

### Added

- **New app icon and mark (revises the M1 design system).** A coral shield with a
  knocked-out commit branch, regenerated for every platform from the new
  `src-tauri/icons/icon-source.svg` master. The in-app mark and the desktop icon
  now share the same geometry.

### Changed

- **New visual identity.** The desktop UI is rebuilt around a cool light surface
  with a coral accent and a single dark panel for the local archive. Type is
  self-hosted Sora / Manrope / IBM Plex Mono (bundled woff2 — the webview still
  never touches the network). The primitives (`Button`, `Badge`, `Card`,
  `ProgressBar`, `Toast`, `Tooltip`), title bar, account menu and signed-out hero
  were restyled, and the dashboard's right column is now a full-height sidebar
  rather than floating cards.
- Repository cards dropped their border in favour of a soft shadow, and private
  repositories are tagged with an amber lock badge. Timestamps render as relative
  times ("2h ago").

---

## [0.2.0] — 2026-12-03

### Added

- **M7 native & scheduling.** The app now has a tray (Open, Back up all, Quit),
  OS notifications with quiet hours, autostart, single-instance focus, saved
  window state and close-to-tray. A background scheduler runs backups on an
  interval or at launch, skipping repositories backed up in the last 20 hours or
  with no new pushes, and a Settings panel covers the destination, schedule,
  notifications, retention, autostart and close-to-tray (`M7-01`–`M7-06`).

### Changed

- Moved **Settings** into the title bar beside the account, and turned **Sign out**
  into a dropdown opened from the profile.

---

## [0.1.0] — 2026-12-03

### Added

- **M0 foundation.** A Tauri 2 + React 19 desktop app: a window that opens and
  shows build metadata read over the typed IPC bridge (`M0-02`, `M0-03`,
  `M0-05`).
- **Typed IPC and error contract.** `src/lib/ipc.ts` is the only bridge to Rust,
  and `AppError` serializes as `{ code, message, retryable }` with the message
  redacted before it crosses the boundary (`M0-07`).
- **Redacted logging.** A daily-rotating file log whose writer scrubs
  GitHub-token and OAuth shapes before anything reaches disk (`M0-08`).
- **Minimal capabilities.** The main window gets `core:default` and
  `opener:allow-open-url` only; no `shell`, `fs`, or `http` permissions
  (`M0-06`).
- **Docs scaffold.** README, ROADMAP, ARCHITECTURE, CHANGELOG, AGENTS,
  VERIFICATION and RELEASING (`M0-10`).
- **M1 design system.** Added the remaining primitives — `Tooltip`, `Toast`
  with a store, `Skeleton`, `ProgressBar` — plus the `StatusBar` strip and the
  canonical backup-status vocabulary with mapping tests (`M1-02`, `M1-03`,
  `M1-05`). A dev-only `/kitchen-sink` route renders every primitive in every
  state (`M1-06`).
- **M2 GitHub sign-in.** OAuth device flow with no client secret: the app
  requests a code, the UI shows it with a copy button and countdown, and the
  token is stored only in the OS keychain (with a session-only fallback). The
  token records the client id that minted it, so repointing the app discards it,
  and it is re-validated at startup (`M2-02`–`M2-07`). `AuthPanel`,
  `DeviceCodeCard` and sign-out complete the surface (`M2-08`).
- **M3 SQLite persistence.** One `rusqlite` (bundled) database behind a mutex,
  with WAL, `foreign_keys`, and hand-rolled append-only migrations tracked in a
  `schema_migrations` ledger. Schema: `meta`, `accounts`, `repositories`,
  `backups`, `settings`. DAOs for repositories, backups and settings, plus a
  per-repository retention sweep (`M3-01`–`M3-05`).
- **M4 GitHub client.** A `reqwest` client for identity and paginated repository
  discovery (`/user/repos`, every page via the `Link` header), with an in-memory
  `ETag` cache and the rate-limit headers recorded per response. Error mapping
  distinguishes 401 (re-auth), primary and secondary rate limits, SAML SSO, and
  404 (`M4-01`–`M4-06`). `repos_list` reads the cache and `repos_available`
  fetches, upserts and returns; the signed-in screen lists the repositories.
- **M5 backup engine.** `git clone --mirror` + `git bundle --all` into a
  per-job temp dir, with the token passed only through git's `http.extraheader`
  environment config. Bundle names include the owner, a timestamp and sanitised
  segments; the finished bundle is SHA-256 hashed, sized and moved atomically
  into the destination. Cancellation kills the child, per-repository single-flight
  plus a two-slot global cap keep jobs sane, and a repository with no pushes
  since its last successful backup is skipped (`M5-01`–`M5-10`). The signed-in
  screen gained per-repository **Back up** buttons with live phase events and
  completion toasts.
- **M6 dashboard (0.1.0).** The signed-in screen is now a dashboard: a responsive
  card grid showing each repository's backup status and last-run time, a
  search box plus All/Private/Public/Backed-up/Never filters, a live phase
  progress bar, per-repository and **Back up all** actions, a backup history
  dialog with reveal-in-folder, and a destination-folder picker backed by
  `tauri-plugin-dialog` (`M6-01`–`M6-08`). The default destination is
  `Downloads/GitSafe`, and the dashboard fetches automatically when the cache is
  empty (first launch or first sign-in), so Refresh is only needed to re-fetch.
  This completes the `0.1.0` feature set; packaging and release are M9.

### Notes

- 0.1.0 backs up to a local folder only. Google Drive (M8), tray/scheduling (M7)
  and auto-update (M9) arrive in later milestones. The installers are unsigned,
  so the OS warns on first launch.
