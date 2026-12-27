# 00 — Overview

## Vision

OpenDrop makes the local network feel like a cable that is already plugged in:
drop files onto a desktop window, scan one QR code, and move them directly to
or from phones, tablets and other computers on the same Wi-Fi.

## Scope

- In scope: Linux/macOS/Windows native controller, drag-and-drop sharing,
  token-protected LAN HTTP server, embedded browser client, QR pairing,
  two-way uploads/downloads, CLI server, static landing site.
- Out of scope: cloud sync, internet relay, accounts, contact discovery,
  end-to-end encrypted transfer, native mobile apps, background system service.

## Surfaces

- `crates/open-drop-core` — shared transfer server and embedded browser UI.
- `crates/open-drop-cli` — `open-drop-server` terminal shell.
- `packages/apps/desktop/rune` — native Rust/Rune desktop controller.
- `packages/landing` — static marketing/docs site on GitHub Pages.

## Product principles

1. **Local-first** — files flow over the user's network only.
2. **Ordinary files** — no proprietary library or sync database.
3. **No recipient app** — a browser is enough for mobile and other desktops.
4. **Drag-and-drop first** — the desktop gesture should complete the sharing
   setup rather than merely configure a server.
