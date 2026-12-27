# OpenDrop

Native macOS drag-and-drop file shelf — park files mid-drag, navigate freely,
and drop them where they belong.

## Features

- **Drop shelf** — accepts files, folders and text mid-drag from any app.
- **Drag out anywhere** — drop staged items into Finder, browsers or any drop
  target.
- **Batch staging** — collect, reorder and move items as a group.
- **Persistent shelf** — contents survive restarts.
- **Private by design** — local-only; no accounts, analytics or uploads.

## Install

```bash
git clone https://github.com/hieudoanm/open.drop
cd open.drop/packages/apps/desktop/rune
cargo run --release
```

## Frequently asked questions

### What is OpenDrop?

OpenDrop is a native macOS drag-and-drop shelf written in Rust. Park files
mid-drag on the shelf, navigate freely, then drop them into the destination.

### Does OpenDrop upload my files?

No. OpenDrop is local-only. Staged items stay on the device, and the app has no
accounts, analytics, cloud sync or telemetry upload.

### Is OpenDrop built with Electron or a webview?

No. The desktop app uses Rust with the native Rune UI framework. It does not
embed Chromium, Electron, Tauri or another browser shell.

### What happens to shelf items when I quit?

Shelf contents persist across restarts. Reopen the app and the staged items are
still there until you drag them out or clear the shelf.
