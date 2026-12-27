# open-drop-core

Local-first LAN file-transfer server shared by all OpenDrop clients. One call to
`start_server` spawns an axum HTTP server on a dedicated thread with its own
tokio runtime, serving an embedded zero-dependency web UI and a small
JSON/streaming API. No cloud, no accounts — traffic never leaves the local
network.

## Usage

```rust
use open_drop_core::{ServerConfig, TransferLogger, default_share_dir, generate_token, start_server};

let server = start_server(ServerConfig {
    root: default_share_dir(),
    bind: "0.0.0.0".parse().unwrap(),
    port: 8734,                    // 0 picks a free port
    token: generate_token(),       // 24-char alphanumeric
    readonly: false,
    logger: None,                  // Some(TransferLogger::open(path)?) for persistent logs
})?;

println!("serving {} on {}", server.root().display(), server.port());
// server.stats() — live atomic transfer counters
// server.stop()  — graceful shutdown (also on drop)
```

## HTTP surface

| Route               | Auth  | Purpose                                             |
| ------------------- | ----- | --------------------------------------------------- |
| `GET /`             | —     | Embedded browser UI (`static/index.html`)           |
| `GET /styles.css`   | —     | Embedded browser UI stylesheet                      |
| `GET /scripts.js`   | —     | Embedded browser UI script                          |
| `GET /api/health`   | —     | Liveness probe (the only unauthenticated API route) |
| `GET /api/info`     | token | Server metadata + `TransferStats` snapshot          |
| `GET /api/list`     | token | List the shared folder tree                         |
| `PUT /api/upload`   | token | Stream a file into the shared folder                |
| `GET /api/download` | token | Stream a file out, MIME-sniffed                     |
| `POST /api/delete`  | token | Remove a file or folder                             |
| `POST /api/mkdir`   | token | Create a folder                                     |

Read-only mode rejects upload, mkdir and delete. Pairing tokens are accepted as
`?token=` query parameter or `x-open-drop-token` header.

## Security model

- **Constant-time token comparison** — no timing oracle on the pairing secret.
- **Per-IP auth throttling** — 10 failed attempts within 60 seconds yields
  `429 Too Many Requests` until the window expires.
- **Path traversal rejection** — every request path must resolve inside the
  canonicalized shared root; `..` components are refused outright.
- **Security headers** — `nosniff`, `no-referrer`, frame `DENY` on all
  responses.
- **LAN-only by design** — no TLS (the pairing token is the capability); never
  expose the port beyond a trusted network.

## Helpers

- `default_share_dir()` — `~/Downloads/OpenDrop`, falling back to the home
  directory or `.`.
- `generate_token()` — 24-character alphanumeric pairing token.
- `lan_ip()` — best-effort primary LAN IPv4 via a UDP-connect probe (no packets
  are sent; the OS just reveals which interface would be used).
- `default_log_path()` / `configured_log_path()` — platform-local persistent
  log destination and `OPEN_DROP_LOG` override handling.
- `TransferLogger` — synchronous JSON-lines logger with 1 MiB rotation. Server
  events omit query strings and reserved token fields.

## Tests

`tests/server.rs` drives the real server over loopback TCP — raw HTTP requests
covering auth, upload/list/download round-trips, traversal rejection and
read-only enforcement.
