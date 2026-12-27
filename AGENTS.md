# AGENTS.md — open.drop

Local-first LAN file transfer: a shared Rust/axum server, a thin CLI, a native
Rust/Rune desktop controller and a Next.js static landing site.

## Structure

- `crates/open-drop-core/` — transfer engine, token-protected HTTP API and
  embedded browser UI. All protocol/storage/security logic belongs here.
- `crates/open-drop-cli/` — thin `open-drop-server` command-line shell.
- `packages/apps/desktop/rune/` — standalone Rust/Rune controller
  (`open-drop-desktop`), outside the root Cargo workspace with its own lockfile.
- `packages/landing/` — Next.js 16 static-export landing site.
- `assets/` — canonical branding SVGs and generated PNGs.
- `docs/` — numbered product/engineering specification.
- `scripts/` — install and release helpers.

## Commands

```bash
# Workspace core/CLI
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p open-drop-cli -- --port 0

# Desktop controller
cd packages/apps/desktop/rune
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 e2e/capture.py   # after cargo build; writes e2e/screenshots/

# Landing site (from root)
pnpm install
pnpm --filter @open.drop/landing lint
pnpm --filter @open.drop/landing typecheck
pnpm --filter @open.drop/landing test:coverage
pnpm --filter @open.drop/landing build

# Aggregate
make check
make assets
```

## Conventions

- Keep OpenDrop local-first: no cloud relay, accounts, analytics, telemetry or
  internet dependency. Pairing tokens are secrets; never commit real tokens.
- The browser UI must stay dependency-free and embedded in `open-drop-core` so
  it works offline on a LAN.
- The desktop UI uses Rune + rune-kit only. Do not introduce egui, Tauri or a
  webview shell. File copying and other blocking work must not run on the UI
  thread in production.
- Use flat solid fills in product UI; do not use decorative gradients.
- `open-drop-cli` and the Rune controller are thin shells; never duplicate
  server, protocol or filesystem-security logic outside `open-drop-core`.
- Keep `output: "export"` enabled; production landing `basePath` is `/open.drop`.
- Rust dependencies are pinned exactly; update them deliberately.
- JavaScript/TypeScript test files live in the nearest corresponding `__tests__`
  directory (for example `src/app/downloads/__tests__/`); do not scatter
  `*.test.ts`/`*.test.tsx` files beside implementation files. Rust keeps
  Cargo-standard `tests/` directories.

## Validation

Before finishing changes, run the workspace Rust checks, the standalone Rune
checks, and landing lint/typecheck/test/build. If the Rune UI changes, rebuild
and regenerate `packages/apps/desktop/rune/e2e/screenshots/` with
`python3 e2e/capture.py`.
