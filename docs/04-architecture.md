# 04 — Architecture

## Boundary

- **Shelf engine** (pure Rust): staged items, ordering, persistence format.
  No FFI, threads or OS calls — unit-testable headlessly.
- **Platform layer**: macOS drag-and-drop integration behind traits; stub
  implementations keep the crate cross-compileable.
- **UI**: Rune + rune-kit, decoupled from the engine via event channels.

## Landing

Next.js static export in `packages/landing`; no server features. Shared
molecules mirror sibling `open.*` landing repos.
