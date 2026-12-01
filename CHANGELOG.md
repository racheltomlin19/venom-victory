# Changelog

## 0.4.3.1 — 2026-12-01

- Added a **Game files** setting: pick the folder that holds your own copy
  of the build files. The launcher stores only the path you choose.
- Portable single-file build now bundles the update-service component
  (no install needed; uninstaller in `%TEMP%\VenomVictory`).

## 0.4.3 — 2026-11-30

- Stripped release builds (release profile `strip = true`)
- Packaging notes clarified in the README

## 0.4.2 — 2026-11-29 — 2026-11-29

- GTA-themed launcher art and hero screen
- Tracker status line: exe drop date, tracked efforts, framerate race
- Log-path surfacing in the status bar and crash state
- Publisher/copyright metadata in the Windows version resource

## 0.4.1 — 2026-11-28

- Verify-files flow with per-step progress
- Launch retry state with exit-code surfacing

## 0.4.0 — 2026-11-27

- Initial public shell: Tauri 2 + single-file frontend, app_info command,
  verify-and-launch flow skeleton
