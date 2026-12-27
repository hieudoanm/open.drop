# OpenDrop Rune

Native macOS desktop controller for the OpenDrop LAN file-transfer server,
written in Rust with Rune and rune-kit. The app hosts a local HTTP server
that exposes a shared folder to other devices on the network: start sharing,
show the pairing QR code or URL, and any browser on the LAN can download —
or upload, unless read-only mode is on.

The interface uses a Linear-inspired dark/light palette, layered cards for
server status, folder, port, token and pairing QR, plus one-click start/stop
controls.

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
./scripts/package-app.sh     # build arm64 + x86_64 release .app bundles
```

`package-app.sh` writes staged bundles under `target/dist/stage-*`, a
native-arch `target/dist/OpenDrop.app`, and raw release binaries under
`target/dist/bin/`.

## Install

From the repository root:

```bash
./scripts/install-local.sh          # install OpenDrop.app
./scripts/install-local.sh --binary # install raw binary to ~/.local/bin
```

## Architecture

The transfer engine lives in `crates/open-drop-core` (path dependency); this
crate is only the native controller — server lifecycle, pairing URL/QR
rendering and the Rune view tree. See `AGENTS.md` for the module layout.
