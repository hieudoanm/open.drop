# OpenDrop

Native drag-and-drop LAN file transfer for Linux, macOS and Windows — drop
files onto the desktop window, scan a QR code, and move files over existing
Wi-Fi. iOS, iPadOS, Android and other computers join through the embedded
browser UI.

## Features

- **Drag-and-drop sharing** — drop files or folders onto the desktop app;
  they are copied into the shared folder and become downloadable immediately.
- **QR-code pairing** — the pairing link includes a random token and never
  leaves your local network.
- **Two-way transfer** — download files on other devices or upload back
  through the browser into the desktop shared folder.
- **No mobile app required** — phones and tablets use a browser; no App
  Store or Play Store install is needed.
- **Local-first privacy** — no accounts, cloud relay, analytics, telemetry
  or internet dependency.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.drop/master/scripts/install.sh | bash
```

Or build from source:

```bash
git clone https://github.com/hieudoanm/open.drop
cd open.drop/packages/apps/desktop/rune
cargo run --release
```

## Frequently asked questions

### What is OpenDrop?

OpenDrop is a local-first file-transfer app for Linux, macOS and Windows.
Drag files onto the desktop window, scan the QR code from another device,
and download them through a browser on the same Wi-Fi network.

### Does OpenDrop upload my files?

No. Files travel directly between devices over your LAN. OpenDrop has no
cloud service, accounts, analytics or telemetry upload.

### How does drag-and-drop transfer work?

Drop files or folders onto the desktop app. They are copied into the chosen
shared folder, the transfer server starts automatically if needed, and paired
devices can download them immediately.

### How do I send files from a phone back to the computer?

Scan the QR code or open the pairing link, then use Upload in the browser UI.
Uploaded files are written directly into the shared folder on the desktop.

### Which platforms are supported?

The native controller targets Linux, macOS and Windows. iOS, iPadOS, Android
and other computers act as clients through the embedded browser UI.
