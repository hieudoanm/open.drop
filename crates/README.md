# crates/ — OpenDrop Rust workspace

Shared Rust libraries and the command-line server, members of the root Cargo
workspace (`members = ["crates/*"]`). The Rune desktop controller under
`packages/apps/desktop/rune` is deliberately **excluded** — it pins the Rune
framework by git revision and carries its own lockfile.

| Crate                               | Kind                        | Purpose                                                                                             |
| ----------------------------------- | --------------------------- | --------------------------------------------------------------------------------------------------- |
| [`open-drop-core`](open-drop-core/) | library                     | Local-first LAN file-transfer server: axum HTTP API, token pairing, transfer stats, embedded web UI |
| [`open-drop-cli`](open-drop-cli/)   | binary (`open-drop-server`) | Command-line front-end: share a folder, print the pairing URL and QR code                           |

## Commands

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p open-drop-cli            # start a server with defaults
```

## Layering

```
open-drop-cli  ─┐
                ├─▶ open-drop-core  (axum, tokio)
rune desktop  ──┘   (path dependency, not a workspace member)
```

`open-drop-core` owns all protocol, storage and security logic. Consumers (CLI,
desktop, future mobile) stay thin shells over `start_server`.
