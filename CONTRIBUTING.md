# Contributing to GitSafe Desktop

Thanks for helping! GitSafe Desktop is a Tauri 2 app: a Rust core in `src-tauri/`
and a React 19 + TypeScript frontend in `src/`. It signs in with GitHub, clones
each repository as a mirror, and writes a restorable `git bundle` to a local
folder.

> This branch is the desktop app only. The original Go web server lives on the
> `web` branch.

## Prerequisites

- Rust 1.85+ (MSVC toolchain on Windows)
- Node 22+ and npm 11+
- git 2.31+ on PATH (GitSafe shells out to it)
- WebView2 (preinstalled on Windows 11)
- Linux also needs `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`,
  `librsvg2-dev`, `patchelf` and `libsecret-1-dev`

## Quick start

```bash
npm ci
npm run tauri dev
```

On Windows, if npm is blocked by the PowerShell execution policy, use `npm.cmd`.

### GitHub sign-in

Sign-in uses the OAuth **device flow**, so no client secret is involved:

1. GitHub → Settings → Developer settings → OAuth Apps → New OAuth App.
2. Tick **Enable Device Flow**.
3. Copy the **Client ID** (it is not a secret) into the environment:

```powershell
$env:GITSAFE_GITHUB_CLIENT_ID = "<your-client-id>"
$env:GITSAFE_GITHUB_SCOPES = "repo"
npm.cmd run tauri dev
```

`repo` is required to reach private repositories. The token goes to the OS
keychain, never to the repo, SQLite or the webview.

## Commands

| Command                                                                          | What it does                    |
| -------------------------------------------------------------------------------- | ------------------------------- |
| `npm run tauri dev`                                                              | Full app with hot reload        |
| `npm run typecheck`                                                              | `tsc --noEmit`                  |
| `npm run lint`                                                                   | ESLint, zero warnings           |
| `npm run test`                                                                   | Vitest                          |
| `npm run build`                                                                  | Typecheck + production frontend |
| `cargo test --manifest-path src-tauri/Cargo.toml --all-targets`                  | Rust tests                      |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Lints                           |
| `cargo fmt --manifest-path src-tauri/Cargo.toml --all`                           | Format                          |

CI (`.github/workflows/desktop-ci.yml`) runs the same on Ubuntu, Windows and
macOS. Tests must not need network access or real credentials; keep external
calls behind small functions that can be stubbed.

## Before pushing

```bash
cargo fmt   --manifest-path src-tauri/Cargo.toml --all
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test  --manifest-path src-tauri/Cargo.toml --all-targets
npm run typecheck
npm run lint
npm run test
```

`cargo test` regenerates `src/lib/bindings/*.ts`, so run `npm run format` after
it. Never edit the generated bindings by hand.

## Commits and pull requests

- Branch from `main`; keep each PR focused.
- Use [Conventional Commits](https://www.conventionalcommits.org/):
  `fix(desktop): ...`, `feat: ...`, `docs: ...`, `ci: ...`, `build: ...`.
- Add or update tests for behavior changes.
- Never log or display tokens, secrets or OAuth codes. Never commit `.env` or a
  client secret.
- Update `README.md` when you add configuration.
- Read `docs/ARCHITECTURE.md` (decisions) and `docs/VERIFICATION.md` (what is proven)
  before changing behavior.

## Releasing

`v*` tags are built by `.github/workflows/desktop-release.yml` into a
**draft** release. See `docs/RELEASING.md`. Releases are unsigned.
