# 09 — Testing Strategy

- Rust: unit tests over the pure shelf engine; `cargo clippy -D warnings`
  and `cargo fmt --check` gate CI.
- Landing: vitest with 80% coverage thresholds (lines, branches, functions,
  statements); typecheck + lint gate CI.
- Packaging: `scripts/package-app.sh` must produce a signed (adhoc) `.app`
  and DMG per target triple.
