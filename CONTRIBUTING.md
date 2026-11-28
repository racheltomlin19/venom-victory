# Contributing

Thanks for helping with Venom Victory. This is an early fan project and the
codebase is small on purpose — a Tauri 2 shell plus one HTML file.

## Ground rules

- **No game content, ever.** Don't open PRs that include, extract, or link
  to game files, dumps, or keys. PRs containing any of that get closed and
  reported.
- Don't promise functionality the tracker doesn't back. We stay honest about
  what the launcher does (see the Status table in the README).

## Reporting bugs

Open an issue with:

1. Launcher version — shown in the build info panel (`launcher x.y.z`)
2. Windows version (10 or 11) and GPU
3. What you saw vs what you expected
4. If it crashed: the log from `%LOCALAPPDATA%\VenomVictory`

## Pull requests

- One change per PR. Keep diffs reviewable.
- The frontend is a single `ui/index.html` with no build step — keep it that
  way.
- Rust side: `cargo build --release --target x86_64-pc-windows-gnu
  --features custom-protocol` must succeed before you open the PR.
- Match the existing code style; no new dependencies without an issue
  discussing them first.
