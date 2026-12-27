# 10 — Implementation plan

## Completed foundation

1. Shared `open-drop-core` axum server with embedded browser UI.
2. Token auth, throttling, security headers, traversal rejection, streaming
   file I/O and read-only mode.
3. Thin `open-drop-server` CLI with pairing URL and terminal QR.
4. Native Rune controller with server lifecycle, QR card, statistics and
   light/dark theme.
5. Desktop drag-and-drop import, including recursive folders, collision-safe
   names, background copying and auto-start.
6. Headless desktop screenshots in light/dark stopped/sharing states.
7. Landing downloads copy for desktop and CLI artifacts.

## Remaining hardening

1. Publish and validate release artifacts on real Linux and Windows machines.
2. Add richer browser UI tests for upload error states and large-file progress.
3. Consider pause/resume or checksums for very large transfers.
4. Consider optional TLS/internet-sharing mode only as a separate explicit
   security design; keep the default LAN-only.
5. Consider native mobile share-sheet extensions if browser-first usage proves
   insufficient.
