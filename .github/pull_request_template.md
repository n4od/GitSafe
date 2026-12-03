## What and why

<!-- What does this change, and why? Link the issue: "Fixes #123". -->

## How it was tested

<!-- Commands run, new or updated tests, manual steps. -->

## Checklist

- [ ] The title follows [Conventional Commits](https://www.conventionalcommits.org/) (`fix(desktop): ...`, `feat: ...`, `docs: ...`)
- [ ] `npm run typecheck`, `npm run lint`, `npm run test` pass
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets` pass
- [ ] Tests added or updated for behavior changes, with no network or real credentials needed
- [ ] Docs and `README.md` updated for new configuration
- [ ] No tokens, secrets or OAuth codes are logged, displayed or committed
- [ ] Security-sensitive change (auth, tokens, backups)? Described above for reviewers
