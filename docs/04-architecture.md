# 04 — Architecture

## Components

```text
┌────────────────────────────┐
│ Rune desktop controller    │
│ drag/drop + QR + controls  │
└─────────────┬──────────────┘
              │ owns ServerHandle
┌─────────────▼──────────────┐        ┌────────────────────┐
│ open-drop-core             │        │ open-drop-cli      │
│ axum server + embedded UI  │◄───────┤ thin terminal shell│
└─────────────┬──────────────┘        └────────────────────┘
              │ HTTP over LAN
┌─────────────▼──────────────┐
│ Browser clients            │
│ iOS/iPadOS/Android/desktop │
└────────────────────────────┘
```

## Boundaries

`open-drop-core` owns protocol, storage, security, statistics and persistent
transfer logging. The CLI and Rune controller are thin lifecycle/configuration shells. Duplicating path or
auth logic outside the core is prohibited.

## Runtime model

`start_server` spawns a dedicated thread with its own tokio runtime and returns
a synchronous `ServerHandle`. This lets the Rune UI own the handle without
becoming async or blocking its frame loop.

Desktop drag-and-drop copies run on a background worker. The UI thread only
records the job and receives completion through Rune's `AppHandle`.

## Network model

The server binds `0.0.0.0` by default so LAN peers can connect. Pairing uses a
random token in the URL/QR. There is no discovery service: the QR/link is the
discovery mechanism. The user can bind `127.0.0.1` for local-only testing.

## Storage model

The shared root is a normal filesystem folder. Uploads stream to disk;
downloads stream from disk. Folder recursion in the desktop importer preserves
relative structure and skips symlinks, items already inside the share and
ancestors that would recursively copy the share into itself.

## Logging model

Frontends pass an optional `TransferLogger` into `ServerConfig`. The logger
writes JSON Lines to a user-local platform path, rotates at 1 MiB and filters
reserved token fields. Request logging omits query strings so pairing tokens
are not persisted.
