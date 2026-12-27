# 01 — Requirements

## Functional

- F1: start/stop a LAN transfer server rooted at a user-selected folder.
- F2: accept files and folders dropped onto the desktop controller, copy them
  recursively into the shared folder, and auto-start sharing when stopped.
- F3: display a pairing URL and QR code containing a random token.
- F4: serve a browser UI that works offline on the LAN.
- F5: list, download, upload, create folders and delete entries through the
  browser UI, subject to read-only mode.
- F6: stream large files rather than buffering whole files in memory.
- F7: provide a CLI server for headless or terminal-first use.
- F8: target Linux, macOS and Windows for the controller/CLI; target mobile
  and desktop browsers as clients.
- F9: persist local, bounded transfer/security logs without storing pairing
  tokens or full URL query strings.

## Non-functional

- NF1: local-only — no cloud relay, accounts, analytics, telemetry or internet
  dependency.
- NF2: native controller performance — no embedded browser shell.
- NF3: path traversal resistance and constant-time token verification.
- NF4: light and dark desktop interface; reproducible headless screenshots.
- NF5: deterministic builds pinned through lockfiles and exact dependency
  versions where practical.
