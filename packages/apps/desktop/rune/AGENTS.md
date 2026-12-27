# AGENTS.md — packages/apps/desktop/rune

Native Rust/Rune controller for the OpenDrop LAN file-transfer server.
Package `open-drop-rune`; binary `open-drop-desktop`.

## Commands

```bash
cargo run
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
./scripts/package-app.sh   # macOS release .app bundles
```

## Conventions

- Rune and rune-kit stay pinned to the same reviewed git revision; update
  both together deliberately.
- The transfer engine is `open-drop-core` (path dependency under
  `crates/`); this crate must stay a thin controller — never reimplement
  server, protocol or storage logic here.
- `src/control.rs` owns server lifecycle, pairing URL construction, port
  parsing, drag-import orchestration and QR rasterization; keep it free of view
  framework concerns.
- `src/transfer.rs` owns pure recursive copy/collision behavior for dropped
  files and folders. Production imports run through a background task — no file
  I/O on the UI thread.
- `src/state.rs` owns presentation-ready state (`State`, `ThemeMode`) and
  server handle bookkeeping.
- `src/view.rs` builds the Rune tree; `src/theme.rs` owns visual tokens.
- Keep pure logic — port parsing, URL construction, QR pixel generation —
  testable without opening a window; integration tests live in `tests/`.
- The app is LAN-local: no internet upload, accounts, telemetry or cloud
  service. Pairing stays a URL/QR on the local network.
- This crate is intentionally standalone rather than a root Cargo workspace
  member because the framework is git-pinned and heavy to build.

## Validation

`cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`, and
`cargo test` must pass. Release packaging is validated on macOS with
`./scripts/package-app.sh`. If the UI changes, regenerate screenshots with
`cargo build && python3 e2e/capture.py`.
