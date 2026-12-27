# open.drop

[![CI / Rune](https://github.com/hieudoanm/open.drop/actions/workflows/ci-rune.yaml/badge.svg?branch=master)](https://github.com/hieudoanm/open.drop/actions/workflows/ci-rune.yaml?branch=master) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Topics: `lan`, `file-transfer`, `wifi`, `drag-and-drop`, `rust`, `rune`, `linux`, `macos`, `windows`, `ios`, `android`

Drop files onto a native desktop window and pick them up from any phone, tablet or computer on the same Wi-Fi.

![OpenDrop](assets/branding/png/og.png)

**Live site:** [hieudoanm.github.io/open.drop](https://hieudoanm.github.io/open.drop/)

OpenDrop is a local-first LAN file-transfer app. The Linux/macOS/Windows controller serves a folder you choose; iOS, iPadOS, Android and other computers use the embedded browser UI. There is no cloud relay, account, telemetry or internet dependency.

## How it works

1. Start the native desktop controller.
2. Drag files or folders onto the large drop target. They are copied into the shared folder; sharing starts automatically if it was stopped.
3. Scan the QR code (or open the pairing link) on another device.
4. Download files through the browser, or upload back into the same shared folder.

The pairing URL contains a random token. Treat it like a password and use OpenDrop only on networks you trust.

## Screenshots

| Desktop controller — sharing | Desktop controller — stopped |
| --- | --- |
| <picture><source media="(prefers-color-scheme: dark)" srcset="packages/apps/desktop/rune/e2e/screenshots/dark/01-sharing.png"><img alt="OpenDrop desktop controller sharing files with pairing QR code" src="packages/apps/desktop/rune/e2e/screenshots/light/01-sharing.png"></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset="packages/apps/desktop/rune/e2e/screenshots/dark/00-stopped.png"><img alt="OpenDrop desktop controller with sharing stopped" src="packages/apps/desktop/rune/e2e/screenshots/light/00-stopped.png"></picture> |

| Landing — home | Landing — downloads |
| --- | --- |
| ![OpenDrop landing home](packages/landing/screenshots/00-home.png) | ![OpenDrop downloads page](packages/landing/screenshots/01-downloads.png) |

## Features

- **Native drag-and-drop controller** — Rust + Rune, no Electron/Tauri/webview shell.
- **Cross-platform desktop** — macOS app bundles, Windows executables and Linux binaries.
- **Browser clients** — iOS, iPadOS, Android and other desktops need no native app.
- **Two-way transfer** — download shared files or upload back through the browser UI.
- **QR-code pairing** — LAN URL plus random token encoded for one scan.
- **Folder-based model** — transfers are ordinary files in a folder you choose.
- **Streaming server** — large files do not need to fit in memory.
- **Security guardrails** — constant-time token checks, auth throttling, path traversal rejection and read-only mode.
- **CLI server** — `open-drop-server` for terminals, servers and headless machines.
- **Persistent local logs** — JSON-lines transfer and security events with token redaction and rotation.

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.drop/master/scripts/install.sh | bash
```

Useful variants:

```bash
# native controller binary instead of the macOS .app
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.drop/master/scripts/install.sh | bash -s -- --binary

# command-line server only
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.drop/master/scripts/install.sh | bash -s -- --server
```

Release downloads are also linked from [the downloads page](https://hieudoanm.github.io/open.drop/downloads/).

On Linux, the Rune window loads Wayland/X11 runtime libraries from the system. Debian/Ubuntu users typically need:

```bash
sudo apt-get install libxkbcommon0 libwayland-client0 libxkbcommon-x11-0
```

## Logs

OpenDrop writes local JSON-lines transfer logs. They include server lifecycle, transfer activity, desktop imports, authentication failures and HTTP errors; pairing tokens and full query strings are not written. Logs rotate at 1 MiB with one `.1` backup. On Unix the active file is owner-readable only (`0600`).

Default locations:

- macOS: `~/Library/Logs/OpenDrop/open-drop.log`
- Linux: `~/.local/state/open-drop/logs/open-drop.log` (or `$XDG_STATE_HOME/open-drop/logs/open-drop.log`)
- Windows: `%LOCALAPPDATA%\OpenDrop\logs\open-drop.log`

Set `OPEN_DROP_LOG=/path/to/open-drop.log` or use the CLI's `--log-file` flag to choose another location. The desktop Server card also shows the active path.

## Build from source

### Desktop controller

```bash
cd packages/apps/desktop/rune
cargo run
```

Checks:

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Screenshots:

```bash
cargo build
python3 e2e/capture.py
```

### CLI and shared core

```bash
cargo run -p open-drop-cli -- --port 0
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

### Landing site

```bash
pnpm install
pnpm --filter @open.drop/landing dev
```

## Repository layout

```text
crates/
  open-drop-core/       # shared local-first transfer server and browser UI
  open-drop-cli/        # thin open-drop-server command-line shell
packages/
  apps/desktop/rune/    # native Rust/Rune controller (binary: open-drop-desktop)
  landing/              # Next.js static site
assets/                 # canonical branding SVGs and generated PNGs
docs/                   # numbered product/engineering specification
scripts/                # install, local-install and release helpers
```

## License

[MIT](LICENSE)
