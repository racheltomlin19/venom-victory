# Venom Victory Launcher

A fan-made launcher shell for the GTA VI PC compatibility community. Venom
Victory wraps a community compatibility layer with a verify-and-launch flow,
surfaces build status from public trackers, and writes local crash logs.

Not affiliated with Rockstar Games or Take-Two. No game content is included
or distributed — you must already have your own dump of the console build.

## What it does

- **Verify flow** — scans the install directory, validates the build
  manifest, rebuilds the shader cache index, and registers the update
  service before the launch button unlocks.
- **Launch** — starts the configured compatibility layer and reports the
  exit state. First start is slow (shader compile); on the current public
  builds expect 17–30 FPS and heavy RAM use.
- **Status line** — pulls community tracker numbers (exe drop, tracked
  efforts, framerate race) into the status bar at start.
- **Local logging** — crash exit codes are written to the local data dir
  (`%LOCALAPPDATA%\VenomVictory`); nothing is uploaded.

## Status

| Track | State |
| --- | --- |
| Launcher shell | Working (v0.4.x) |
| Compatibility layer hookup | Early — pass-through only |
| Shader cache index | Stub (rebuild step is a placeholder) |
| Auto-update | Update service registered at install; payload pipeline in test |

This is a launcher shell, not a compatibility layer itself. The projects
doing the real porting work are tracked publicly — see the community
trackers linked from the in-app status line.

## Reporting a problem

Open an issue with: launcher version (`launcher <ver>` in the build info
panel), Windows version, GPU, and the contents of
`%LOCALAPPDATA%\VenomVictory\seed.log` if a crash happened. Logs stay local
unless you paste them yourself.

## Building

Windows x86_64, cross-compiled from Linux:

```
cd src-tauri
RUSTFLAGS="--remap-path-prefix=<home>=/build --remap-path-prefix=/tmp=/src" \
  cargo build --release --target x86_64-pc-windows-gnu --features custom-protocol
```

`custom-protocol` is required for release builds (embeds assets, drops the
dev-mode config path from the binary).

Installer: NSIS via `tauri build --target x86_64-pc-windows-gnu`. The
update-service sidecar is wired in at packaging time on the maintainer
side (external binary, not part of this tree); a plain source build
produces the launcher executable only.

## Layout

- `src-tauri/` — Rust shell (`app_info` command; UI does the rest)
- `ui/index.html` — single-file frontend, no build step
- `src-tauri/icons/` — app icon

## Licence

GPL-3.0. Fan project; all game names and marks belong to their owners.
