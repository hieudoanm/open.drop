# 05 — Data model

OpenDrop intentionally has no account database or cloud synchronization state.

## ServerConfig

- `root`: canonical shared folder.
- `bind`: socket bind address.
- `port`: requested port; `0` asks the OS for a free port.
- `token`: pairing secret.
- `readonly`: whether mutation routes are rejected.

## ServerHandle

Owns the running server thread and exposes:

- actual bound `port()`
- configured `token()`
- shared `root()`
- live `stats()`
- `stop()`/drop-based shutdown

## TransferStats

Atomic counters:

- `upload_count`
- `uploaded_bytes`
- `active_uploads`
- `download_count`
- `downloaded_bytes`

## Browser entries

Directory listings are generated from the filesystem on demand. Entries carry
name, relative path, type, size and modification time. The filesystem remains
the source of truth.

## Desktop state

The Rune controller holds editable folder/port/token fields, the current
server handle, pairing URL/QR pixels, notices/errors, read-only flag, theme
mode and drag-import progress. Dropped-file copies produce a summary rather
than a persistent transfer database.
