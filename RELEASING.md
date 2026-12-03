# Releasing

How a tag becomes installers. A `v*` tag builds a **draft** release with
unsigned installers, portable archives and checksums; auto-update is still
ahead.

---

## Versioning

Desktop releases stay in the `0.x` range.

A version bump touches four files:

- `package.json`
- `src-tauri/Cargo.toml`
- `src-tauri/tauri.conf.json`
- `src-tauri/Cargo.lock`

## Tags

Desktop releases are cut from `v*` tags (for example `v0.2.0`).

```bash
git tag v0.2.0
git push origin v0.2.0
```

## What the release job does

`.github/workflows/desktop-release.yml` runs on a `v*` tag and:

1. Creates a **draft** release. Nothing is published until a human reads the
   notes and checks the artifacts.
2. Builds on all four targets (Windows, macOS arm64, macOS x64, Linux).
3. Uploads version-less assets, so `releases/latest/download/<name>` keeps
   resolving across releases:
   - `GitSafe-windows-x64-setup.exe`, `GitSafe-windows-x64.msi`,
     `GitSafe-windows-x64-portable.zip`
   - `GitSafe-macos-arm64.dmg`, `GitSafe-macos-x64.dmg`,
     `GitSafe-macos-arm64-portable.tar.gz`, `GitSafe-macos-x64-portable.tar.gz`
   - `GitSafe-linux-x64.AppImage` (portable), `GitSafe-linux-x64.deb`
4. Publishes `SHA256SUMS.txt` over the uploaded assets.
5. Cross-checks that `README.md` links to every artifact name, so a renamed file
   cannot become a silent 404 for someone clicking Download.

## Signing

Two separate things, often confused:

- **Updater signing** (free, required). The minisign keypair the app checks a
  downloaded update against. The public half is committed in `tauri.conf.json`;
  the private half is the `TAURI_SIGNING_PRIVATE_KEY` repository secret.
- **Code signing** (paid, not configured). Authenticode / Apple notarization.
  Without it, Windows SmartScreen shows _More info → Run anyway_ and macOS
  Gatekeeper needs right-click → **Open** the first time.

## Manual step

Publishing is manual. After the draft is verified:

1. Read the artifacts and `SHA256SUMS.txt`.
2. Write the release notes (kept in `docs/release_notes/`).
3. Publish the release.
