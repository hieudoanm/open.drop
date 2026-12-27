# Development

## Prerequisites

- Rust stable (see `rust-toolchain.toml`)
- Node.js from `.nvmrc` and pnpm 12
- macOS packaging tools only when producing `.app`/DMG artifacts
- Linux runtime libraries for the native window: `libxkbcommon` and Wayland
  client libraries

## Rust workspace

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p open-drop-cli -- --port 0
```

## Rune desktop controller

```bash
cd packages/apps/desktop/rune
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run
```

Screenshots after `cargo build`:

```bash
python3 e2e/capture.py
```

macOS package:

```bash
./scripts/package-app.sh
```

## Landing

```bash
pnpm install
pnpm --filter @open.drop/landing lint
pnpm --filter @open.drop/landing typecheck
pnpm --filter @open.drop/landing test:coverage
pnpm --filter @open.drop/landing build
```
