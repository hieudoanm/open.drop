# 09 — Testing strategy

## Core server

`crates/open-drop-core/tests/server.rs` starts real loopback servers and writes
raw HTTP requests. It covers authentication, throttling surface behavior,
upload/list/download round-trips, traversal rejection and read-only mutations.

## Desktop controller

- Unit/integration tests cover port parsing, URL construction, QR raster size,
  recursive import, collision-safe names, recursive-share prevention and the
  wired Rune drop target.
- Headless Rune runtime tests simulate drag/drop without opening a window.
- `e2e/capture.py` renders light/dark stopped/sharing screenshots with
  deterministic environment variables.

## CLI

Behavioral coverage intentionally lives in core integration tests. CLI checks
focus on compilation, formatting and clippy because the shell is thin.

## Landing

- Vitest/jsdom tests cover metadata, routes, downloads links and shared
  components.
- `pnpm build` verifies static export.
- `e2e/screenshots.mjs` captures browser screenshots of key routes.

## Required checks

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
(cd packages/apps/desktop/rune && cargo fmt -- --check && cargo clippy --all-targets -- -D warnings && cargo test)
pnpm --filter @open.drop/landing lint
pnpm --filter @open.drop/landing typecheck
pnpm --filter @open.drop/landing test:coverage
pnpm --filter @open.drop/landing build
```
