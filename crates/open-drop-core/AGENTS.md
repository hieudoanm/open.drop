# AGENTS.md — crates/open-drop-core

The shared LAN transfer engine. Library crate `open-drop-core`; consumed by
`open-drop-cli` (workspace member) and the Rune desktop controller (path
dependency, outside the workspace). Everything protocol-, storage- or
security-related lives here and **only** here — consumers stay thin shells.

## Commands

```bash
cargo test -p open-drop-core
cargo clippy -p open-drop-core --all-targets -- -D warnings
cargo fmt -- --check
```

## Conventions

- Public API is exactly what `lib.rs` re-exports: `ServerConfig`,
  `ServerHandle`, `TransferStats`, `TransferLogger`, `default_share_dir`,
  `generate_token`, `lan_ip`, log-path helpers, `start_server`. Additive
  changes only — both downstream consumers compile against this surface.
- The server owns its tokio runtime on a spawned thread; never require the
  caller to be async. `ServerHandle::stop` and `Drop` must stay panic-free and
  non-blocking on the error paths.
- Keep the auth gate strict by default: token comparison stays constant-time,
  per-IP throttling stays on, and `/api/health` is the only unauthenticated
  `/api/` route.
- Path safety is non-negotiable: request paths resolve inside the canonicalized
  root and `..` traversal is rejected. Any new filesystem route must go through
  the same normalization.
- The embedded web UI is static `index.html`/`styles.css`/`scripts.js`
  embedded with `include_str!`, with no build step and no third-party assets — it
  must work offline on a bare LAN.
- Streaming, not buffering: uploads/downloads flow through `ReaderStream`/
  `AsyncWrite` so multi-GB files never sit in memory. `TransferStats` counters
  stay atomic and lock-free.
- Persistent logs are operational JSON Lines. Never log pairing tokens, full
  URLs or query strings; keep filenames relative to the shared root except for
  lifecycle root-path records. Rotation stays bounded to one backup.
- Dependencies are pinned exactly (`=x.y.z`); treat upgrades as deliberate
  reviewed events.

## Validation

`cargo test -p open-drop-core` exercises the real server over loopback TCP
(auth, round-trips, traversal, read-only). Extend those integration tests
whenever the HTTP surface or security behavior changes.
