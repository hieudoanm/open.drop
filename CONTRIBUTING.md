# Contributing

## Setup

```bash
pnpm install        # installs workspace deps + husky hooks
cargo build         # in packages/apps/desktop/rune
```

## Workflow

- Commits follow Conventional Commits (enforced by commitlint).
- `pnpm exec lint-staged` runs on pre-commit (prettier + rustfmt).
- Before pushing: `make check` — Rust fmt/clippy/test plus landing
  lint/typecheck/coverage/build.

## Validation

- Desktop: `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` in `packages/apps/desktop/rune`.
- Landing: `pnpm --filter @open.drop/landing lint` / `typecheck` /
  `test:coverage` / `build`.
