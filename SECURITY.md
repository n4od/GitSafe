# Security Policy

GitSafe Desktop holds a GitHub access token and writes repository bundles to
your disk, so we take security reports seriously.

## Reporting a vulnerability

**Please do not open a public issue, discussion or pull request for security
problems.**

Report privately through GitHub Security Advisories:

1. Go to <https://github.com/n4od/GitSafe/security/advisories/new>
   (the repository's **Security** tab → **Report a vulnerability**).
2. Describe the issue, the affected version or commit, the impact, and the steps
   to reproduce. Include a proof of concept if you have one.

Please include as much as you can, but **never include real tokens or other
people's secrets**.

What to expect:

- An acknowledgement within **7 days**.
- An assessment and a planned fix timeline after triage.
- Credit in the advisory once a fix is released, if you want it.

Please give us a reasonable amount of time to fix the issue before any public
disclosure. We follow coordinated disclosure through the published advisory.

## Supported versions

GitSafe Desktop is pre-1.0. Only the latest release (and the latest `main`)
receives security fixes.

## Scope

In scope:

- The desktop app in this repository: GitHub device-flow sign-in, token custody
  in the OS keychain, the local SQLite store, the git clone/bundle subprocess,
  bundle naming, hashing and placement, the Tauri IPC surface, the release
  workflow, and the updater once it lands.
- Anything that could expose a token, cross accounts, escape the configured
  destination folder, or execute code through repository names or git output.

Out of scope:

- Vulnerabilities in GitHub, Google, your operating system or your git
  installation.
- Unsigned installers triggering SmartScreen or Gatekeeper (known and
  documented).
- Denial of service through volume alone (a very large repository).
- Reports from automated scanners without a demonstrated impact.
