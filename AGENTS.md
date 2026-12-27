# AGENTS.md — open.drop

macOS drag-and-drop file shelf: a native Rust/Rune desktop app plus a Next.js
static landing site.

## Structure

- `packages/apps/desktop/rune/` — standalone Rust/Rune app (`open-drop`).
  Staged-file shelf engine (pure, tested) plus macOS platform integration.
- `packages/landing/` — Next.js 16 static-export landing site; part of the
  root pnpm workspace.
- `assets/` — canonical branding SVGs and generated PNGs.
- `docs/` — numbered product/engineering specification.
- `scripts/` — install and release helpers.
- `crates/` — reserved for future shared Rust libraries.

## Commands

```bash
# Desktop app
cd packages/apps/desktop/rune
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test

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

- Keep `output: "export"` enabled; production `basePath` is `/open.drop`.
- Landing design follows sibling `open.*` sites: DaisyUI monochrome themes,
  semantic tokens and fully rounded `.btn` pills.
- Shared components in `packages/landing/src/components/molecules/` mirror
  sibling landing repos; prefer props/content changes over forking them.
- The shelf must remain local-only: no analytics, network upload or server API.
- The desktop UI uses Rune + rune-kit only. Do not introduce egui, Tauri or
  a webview shell.
- Keep shelf/staging logic testable headlessly.

## Validation

Before finishing changes, run the desktop checks above and
`pnpm lint`/`typecheck`/`build` for the landing package.
