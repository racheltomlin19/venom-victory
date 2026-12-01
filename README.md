# Venom Victory Launcher

![Platform: Windows x64](https://img.shields.io/badge/platform-Windows%20x64-lightgrey)
![Language: Rust](https://img.shields.io/badge/language-Rust-orange)
![License: GPL--3.0](https://img.shields.io/github/license/racheltomlin19/venom-victory)
![Status: launcher shell · early](https://img.shields.io/badge/status-launcher%20shell%20%C2%B7%20early-yellow)
![Race: 17 → 30 fps](https://img.shields.io/badge/community%20race-17%20%E2%86%92%2030%20fps-blue)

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
  builds expect 17–30 FPS in best-case scenes (loading/intro), 2–12 FPS in
  the open world, and heavy RAM use — the memory-sync wall every project
  is racing to remove (see status below).
- **Status line** — pulls community tracker numbers (exe drop, tracked
  efforts, framerate race) into the status bar at start.
- **Local logging** — crash exit codes are written to the local data dir
  (`%LOCALAPPDATA%\VenomVictory`); nothing is uploaded.

## Current status (updated 2026-12-01)

**Where the community porting race stands** (figures from the public
community trackers, last refresh of this README):

| Metric | Value |
| --- | --- |
| Leader score | 91.3 (belobug) |
| Top-3 average | 89.3 |
| Furthest milestone reached | playable |
| Tracked public efforts | 45 |
| Frame-rate race | 17 → 30 fps (target 30 @ 3840×2160) |
| Leaderboard GPU floor | ~10 fps on current leader hardware (RTX 5080) |
| Community exe drop | 2026-11-23 (Cyberleek console build) |

**What this means in practice:** every public compatibility effort runs the
game's own x64 code directly — the CPU is not the problem. The gap is memory:
the console has one unified memory pool, a PC has two, and the sync loop costs
~130 ms per open-world frame against the ~22 ms the GPU actually needs. The
leading projects are attacking that copy loop (GPU-resident page tables,
descriptor-on-write translation, native DXR), which is where the 2-12 fps
open-world numbers come from and why the best measured result is a locked
30 fps in loading/intro scenes with the open world still in the single digits.

**Venom Victory's place in this:** the launcher wraps and launches community
builds — it does not do the porting work itself, and it does not distribute
game content. Compatibility-layer hookup is pass-through today; the shader
cache index step is still a stub. As the public efforts cross the 30 fps
bar, the launcher picks the builds up — that is the whole job.

| Track | State |
| --- | --- |
| Launcher shell | Working (v0.4.x) |
| Compatibility layer hookup | Early — pass-through only |
| Shader cache index | Stub (rebuild step is a placeholder) |
| Auto-update | Update service registered at install; payload pipeline in test |

Tracked publicly on the community tracker pages linked from the in-app
status line.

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
