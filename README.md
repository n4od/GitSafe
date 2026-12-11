# GitSafe Desktop

<p align="center">
  <img src="docs/images/gitsafe-banner.png" alt="GitSafe Desktop - back up GitHub repositories locally as restorable git bundles" width="100%">
</p>

<p>
  <a href="https://github.com/n4od/GitSafe/actions/workflows/desktop-ci.yml"><img alt="CI" src="https://github.com/n4od/GitSafe/actions/workflows/desktop-ci.yml/badge.svg?branch=main"></a>
  <img alt="Platforms: Windows, macOS, Linux" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-262A33?style=flat-square">
  <a href="https://tauri.app"><img alt="Built with Tauri 2" src="https://img.shields.io/badge/built%20with-Tauri%202-24C8DB?style=flat-square"></a>
  <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-blue?style=flat-square">
</p>

A local-first desktop app that backs up your GitHub repositories. GitSafe signs
in with GitHub, clones each repository as a mirror, and writes a complete,
restorable `git bundle` to a folder on your machine — entirely on your computer.
Tauri 2 + Rust core, React 19 frontend.

A desktop reimplementation of [GitSafe](https://github.com/b-isry/GitSafe) (the
original Go web app) — see [Credits](#credits).

> **Status: 0.2.11.** Sign in with GitHub, browse your repositories, back them up
> to a local folder, and review the history and live progress. Native tray,
> notifications, scheduled backups and in-app auto-update are in. Google Drive is
> still ahead — see [`ROADMAP.md`](./docs/ROADMAP.md).

## Download

Every release is built from a `v*` tag, and these links always point at
the newest one (every asset name is version-less):

| Platform                  | Installer                                                                                                                                                                                                                                                                                                             |
| :------------------------ | :-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Windows 10/11** (x64)   | [`.exe` (NSIS)](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-windows-x64-setup.exe) · [`.msi`](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-windows-x64.msi) · [`.zip` (portable)](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-windows-x64-portable.zip) |
| **macOS** (Apple Silicon) | [`.dmg`](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-macos-arm64.dmg) · [`.tar.gz` (portable)](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-macos-arm64-portable.tar.gz)                                                                                                     |
| **macOS** (Intel)         | [`.dmg`](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-macos-x64.dmg) · [`.tar.gz` (portable)](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-macos-x64-portable.tar.gz)                                                                                                         |
| **Linux** (x64)           | [`.deb`](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-linux-x64.deb) · [`.AppImage` (portable)](https://github.com/n4od/GitSafe/releases/latest/download/GitSafe-linux-x64.AppImage)                                                                                                              |

The installers are unsigned, so the OS asks for confirmation on first launch.

## What it does

- Signs in with GitHub through the **OAuth device flow** — no client secret is
  shipped or needed.
- Lists every repository the token can reach.
- Backs up one repository or all of them as a `git bundle` in
  `Downloads/GitSafe` (or a folder you pick).
- Records a SHA-256 for every bundle and keeps per-repository history.
- Keeps GitHub tokens only in the OS keychain. The webview never touches the
  network.

### What it looks like

![GitSafe dashboard showing a repository backing up with progress and the local-archive sidebar](docs/images/gitsafe-progress.png)

## Requirements

| Tool     | Version | Notes                                                             |
| -------- | ------- | ----------------------------------------------------------------- |
| Rust     | 1.85+   | MSVC toolchain on Windows                                         |
| Node     | 22+     |                                                                   |
| npm      | 11+     |                                                                   |
| git      | 2.31+   | GitSafe shells out to it to build bundles                         |
| WebView2 | any     | Preinstalled on Windows 11; the installer bootstraps it otherwise |

Linux also needs `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`,
`librsvg2-dev`, `patchelf` and `libsecret-1-dev`.

## Getting started

```bash
npm ci
npm run tauri dev
```

On Windows, if `npm` is blocked by the PowerShell execution policy, use
`npm.cmd` instead — the `.ps1` shim cannot load under `Restricted`.

## Scripts

| Command               | What it does                                            |
| --------------------- | ------------------------------------------------------- |
| `npm run dev`         | Vite dev server on `:1420` (Tauri's `beforeDevCommand`) |
| `npm run tauri dev`   | Full desktop app with hot reload                        |
| `npm run build`       | Typecheck + production frontend bundle                  |
| `npm run tauri build` | Unsigned installers for the current OS                  |
| `npm run typecheck`   | `tsc --noEmit` over app and tooling configs             |
| `npm run lint`        | ESLint, zero warnings tolerated                         |
| `npm run test`        | Vitest                                                  |
| `npm run format`      | Prettier                                                |
| `npm run bindings`    | Regenerate `src/lib/bindings/*.ts` from Rust (ts-rs)    |
| `npm run icon`        | Regenerate `src-tauri/icons/*` from `icon-source.svg`   |

Rust side:

```bash
cargo fmt   --manifest-path src-tauri/Cargo.toml --all
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test  --manifest-path src-tauri/Cargo.toml --all-targets
```

## Project layout

```
src/                    React application
src/lib/ipc.ts          the only bridge to Rust
src/lib/bindings/       ts-rs-generated types (never edit by hand)
src-tauri/              Rust core (commands, auth, backup, github, db, native)
src-tauri/migrations/   SQLite migrations (append-only)
docs/ARCHITECTURE.md    decisions, threat model, module map
docs/ROADMAP.md         milestones and task IDs
docs/VERIFICATION.md    what is proven, and what is not
docs/RELEASING.md       how a tag becomes installers
docs/images/            README banner, product shot, social-preview assets
CHANGELOG.md            what shipped
PLAN.md                 the working plan (gitignored)
```

## GitHub authentication

GitSafe uses the OAuth 2.0 **device flow**: no client secret ships in the
binary, and there is no personal access token to paste. You register an app,
give GitSafe its public client id, and approve the sign-in in your browser.

1. GitHub → Settings → Developer settings → **OAuth Apps** → **New OAuth App**.
2. Tick **Enable Device Flow**.
3. Copy the **Client ID**. A client id is **not** a secret — it identifies the
   app, not the user. The client secret is never requested, stored, or shipped.

Set the client id at runtime, or bake it into a build:

```powershell
$env:GITSAFE_GITHUB_CLIENT_ID = "<your-client-id>"
$env:GITSAFE_GITHUB_SCOPES = "repo"
```

`repo` is required to reach private repositories. An OAuth App has no read-only
scope for private repositories, so `repo` is the minimum; GitSafe only ever
reads and clones.

> The token is stored in the OS keychain and validated at startup. Revoking the
> app on GitHub signs you out on the next launch. A packaged build reads the
> client id baked in at compile time (the repository variable
> `GITSAFE_GITHUB_CLIENT_ID`), so end users never set anything.

## Security

- Tokens go to the OS keychain and nowhere else — never to SQLite, a config
  file, or the webview. If the keychain is unavailable, GitSafe falls back to
  session-only in-memory storage and says so in the log.
- The `git` credential is passed through git's environment config
  (`http.extraheader`), never in argv or a URL.
- Every log line and error message passes through a redaction layer.
- The Tauri capability set is minimal: no `shell`, `fs`, or `http` permissions.

## Credits

GitSafe Desktop is a fork of [b-isry/GitSafe](https://github.com/b-isry/GitSafe),
the original GitSafe — a Go web app that backs repositories up as `git bundle`s
to Google Drive or a local download. This fork keeps the same idea for the
desktop: GitHub sign-in and restorable `git bundle` backups, on your own
machine. The upstream Go implementation is not bundled here; the upstream MIT
copyright, held by Bisrat Teshome, is retained in [`LICENSE`](./LICENSE).

## License

MIT — see [`LICENSE`](./LICENSE).
