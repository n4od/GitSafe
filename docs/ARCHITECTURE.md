# Architecture

GitSafe Desktop is a local-first desktop client for backing up GitHub
repositories. There is no GitSafe server in this app, and nothing listens for
connections: the app talks to the GitHub API, shells out to `git`, and caches
what it learns in a local SQLite file.

This document records **why** the system is shaped the way it is. Task-level
planning lives in [ROADMAP.md](./ROADMAP.md); user-visible changes live in
[CHANGELOG.md](../CHANGELOG.md).

---

## 1. Process model

```
┌──────────────────────────── Tauri process ─────────────────────────────┐
│                                                                        │
│  ┌──────────────── WebView (React 19) ────────────────┐                │
│  │  TanStack Query  ← server-derived state            │                │
│  │  Zustand         ← UI-only state                   │                │
│  │  lib/ipc.ts      ← the only way out                │                │
│  └────────────────────────┬───────────────────────────┘                │
│                           │ invoke() / emit()                          │
│  ┌────────────────────────┴───────────────────────────┐                │
│  │  Rust core                                         │                │
│  │   commands/  ── IPC surface, validates input       │                │
│  │   auth/      ── GitHub device flow, keychain       │                │
│  │   github/    ── HTTP client, ETag, rate budget     │                │
│  │   backup/    ── git clone + bundle, queue, hash    │                │
│  │   drive/     ── Google device flow + upload (M8)   │                │
│  │   db/        ── SQLite, migrations, DAOs           │                │
│  │   native/    ── tray, notifications, autostart     │                │
│  └────────────────────────────────────────────────────┘                │
└────────────────────────────────────────────────────────────────────────┘

External: github.com (REST) · googleapis.com (Drive, M8) · git (local subprocess)
```

**Rule:** the WebView never talks to the network. All HTTP happens in Rust so
tokens never enter JavaScript, the CSP can stay closed, and rate limiting has a
single owner.

## 2. Module map

| Path                         | Responsibility                                 | Milestone |
| ---------------------------- | ---------------------------------------------- | --------- |
| `src-tauri/src/lib.rs`       | Builder, plugin registration, window lifecycle | M0        |
| `src-tauri/src/error.rs`     | `AppError` wire contract                       | M0        |
| `src-tauri/src/redact.rs`    | Secret scrubbing for logs and errors           | M0        |
| `src-tauri/src/logging.rs`   | Rolling file log + redacting writer            | M0        |
| `src-tauri/src/state.rs`     | Shared process state                           | M0        |
| `src-tauri/src/commands/`    | IPC surface, input validation                  | M0+       |
| `src-tauri/src/auth/`        | Device flow, token custody, refresh            | M2        |
| `src-tauri/src/db/`          | Schema, migrations, DAOs, retention            | M3        |
| `src-tauri/migrations/`      | Append-only `.sql` schema versions             | M3        |
| `src-tauri/src/github/`      | HTTP client and endpoints (ETag + budget)      | M4        |
| `src-tauri/src/backup/`      | git clone + bundle, hashing, queue, schedule   | M5        |
| `src-tauri/src/drive/`       | Google device flow + Drive upload              | M8        |
| `src-tauri/src/native/`      | Tray, notifications, autostart                 | M7        |
| `src/lib/ipc.ts`             | Typed `invoke` wrapper, error normalisation    | M0        |
| `src/lib/bindings/`          | `ts-rs`-generated types (checked in)           | M0+       |
| `src/components/primitives/` | Button, Badge, Card, Spinner, …                | M1        |
| `src/components/shell/`      | TitleBar, StatusBar, EmptyState, mark          | M0+       |

## 3. Decision log

### AD-001 — Tauri v2 over Electron

A ~10 MB binary and a shared OS WebView instead of a bundled Chromium. The cost
is per-OS WebView divergence, which is why `vite.config.ts` targets the actual
engine (`chrome105` on Windows, `safari15` on macOS) rather than a
lowest-common denominator.

### AD-002 — A Rust core, not a Go sidecar

The existing GitSafe web app is a Go server. The desktop app could have bundled
that binary as a sidecar, but a sidecar is a process that listens on a loopback
port, which contradicts the local-first, nothing-listening shape of the product
and complicates per-OS packaging and the trust boundary. The core logic that
matters — shelling out to `git bundle`, paginating the GitHub API, storing tokens
in the keychain — is small enough to own directly in Rust. The Go server stays a
separate product.

### AD-003 — The webview never talks to the network

All HTTP happens in Rust. This keeps tokens out of JavaScript, lets the CSP stay
closed (`connect-src ipc: http://ipc.localhost`), and gives rate limiting a
single owner. The frontend only calls `invoke` through `src/lib/ipc.ts`.

### AD-004 — GitHub device flow, no client secret

OAuth Apps have no read-only scope for private repositories, so `repo` is the
minimum (`ROADMAP.md` M2). The device flow means the app ships only a **public
client id** and never a client secret. The client id is resolved at runtime
first and baked in through `option_env!` second, so a packaged build can be
repointed without a rebuild.

### AD-005 — Tokens in the OS keychain, session-only fallback

Access tokens go to Windows Credential Manager, macOS Keychain, or Secret
Service on Linux. If the keychain is unavailable the app falls back to
session-only in-memory storage and logs it; it never writes a token to disk in
plaintext.

### AD-006 — Migrations are hand-rolled and append-only

Each migration is a `.sql` file embedded with `include_str!`, run inside a
transaction, and recorded in a `schema_migrations` ledger. `Db::open` runs
migrations on every launch, so already-applied versions are skipped. A shipped
migration has executed on someone's machine; editing it would leave those
databases inconsistent with a fresh install, so corrections go in a new file.

### AD-007 — Local folder first, Drive later

The first release backs up to a local folder, which needs no third-party
authorization and exercises the whole pipeline (GitHub API, clone, bundle, job
tracking, history). Google Drive is M8 and uses the Google **device flow** with
the `drive.file` scope, keeping the no-client-secret property.

## 4. Threat model

| Asset           | Threat                                   | Mitigation                                                |
| --------------- | ---------------------------------------- | --------------------------------------------------------- |
| GitHub token    | Leaked to logs, webview, or disk         | Keychain-only custody; redaction layer; webview isolation |
| GitHub token    | Leaked through process argv              | Token passed via git `http.extraheader` env config        |
| Bundles on disk | Corrupted or partial write               | Write to temp, hash, then atomic rename                   |
| Untrusted input | Command injection through repo names     | Validate owner/name; never build shell strings            |
| Webview         | XSS reaching the network or the keychain | Closed CSP; no network capability; typed IPC              |
