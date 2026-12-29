# OpenDrop Rune

Native Linux, macOS and Windows desktop controller for the OpenDrop LAN file-transfer server,
written in Rust with Rune and rune-kit. The app hosts a local HTTP server
that exposes a shared folder to other devices on the network: start sharing,
show the pairing QR code or URL, and any browser on the LAN can download —
or upload, unless read-only mode is on.

The interface uses a Linear-inspired dark/light palette, a prominent
drag-and-drop target, layered cards for server status, folder, port, token and
pairing QR, plus one-click start/stop controls. Dropping files or folders
copies them into the shared folder in the background and starts sharing
automatically when needed.

## Screenshots

| Sharing | Stopped |
| --- | --- |
| <picture><source media="(prefers-color-scheme: dark)" srcset="e2e/screenshots/dark/01-sharing.png"><img alt="OpenDrop sharing files with pairing QR code" src="e2e/screenshots/light/01-sharing.png"></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset="e2e/screenshots/dark/00-stopped.png"><img alt="OpenDrop with sharing stopped" src="e2e/screenshots/light/00-stopped.png"></picture> |

## Run

```bash
cargo run
```

## Validate

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Package

```bash
./scripts/generate-icon.sh   # regenerate assets/OpenDrop.icns when branding changes
./scripts/package-app.sh     # build a native-arch macOS .app + DMG
```

`package-app.sh` writes staged bundles under `target/dist/stage-*`, a
native-arch `target/dist/OpenDrop.app`, and per-architecture DMGs plus SHA-256
files under `target/dist/`.

## Install

From the repository root:

```bash
./scripts/install-local.sh          # install OpenDrop.app
./scripts/install-local.sh --binary # install controller to ~/.local/bin/open-drop
./scripts/install-local.sh --server # install CLI to ~/.local/bin/open-drop-server
```

## Logs

The Server card shows the persistent JSON-lines log path. Defaults are `~/Library/Logs/OpenDrop/open-drop.log` on macOS, `~/.local/state/open-drop/logs/open-drop.log` on Linux and `%LOCALAPPDATA%\OpenDrop\logs\open-drop.log` on Windows. Set `OPEN_DROP_LOG` to override it. Logs rotate at 1 MiB, are owner-only on Unix (`0600`) and exclude pairing tokens/query strings.

## Screenshots

```bash
cargo build
python3 e2e/capture.py
```

The deterministic light/dark stopped/sharing captures are written to
`e2e/screenshots/`.

## Architecture

The transfer engine lives in `crates/open-drop-core` (path dependency); this
crate is only the native controller — server lifecycle, pairing URL/QR
rendering and the Rune view tree. See `AGENTS.md` for the module layout.
