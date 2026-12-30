# Contributing

## Setup

```bash
pnpm install        # installs workspace deps + husky hooks
cargo build         # workspace core/CLI
cd packages/apps/cross/rune && cargo build  # standalone Rune app
```

## Workflow

- Commits follow Conventional Commits (enforced by commitlint).
- `pnpm exec lint-staged` runs on pre-commit (prettier + rustfmt).
- Before pushing: `make check` — workspace Rust fmt/clippy/test, standalone
  Rune fmt/clippy/test, plus landing lint/typecheck/coverage/build.

## Validation

- Workspace: `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- Desktop: `cargo fmt -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` in `packages/apps/cross/rune`.
- Landing: `pnpm --filter @open.drop/landing lint` / `typecheck` /
  `test:coverage` / `build`.

## Releasing

`scripts/release.sh` dispatches `ci-release.yaml` for a tag (default: rolling `latest`), collecting artifacts from `ci-rune.yaml` and `ci-cli.yaml`.
