# 12 — Operations

OpenDrop has no hosted backend to operate. Operational responsibility belongs
to the user running a local server instance.

## Runtime checklist

- Use OpenDrop only on trusted LANs.
- Prefer the generated random token; do not reuse passwords.
- Stop sharing when finished.
- Use read-only mode when recipients should not modify the folder.
- Do not forward the listening port through a router or expose it publicly.

## Diagnostics

- Desktop: the Server card shows port, shared folder, log path,
  upload/download counts, bytes and active uploads.
- CLI: the terminal prints the pairing URL, QR code and log path at startup.
- Browser/client API: `/api/health` is the unauthenticated liveness endpoint;
  `/api/info` returns metadata and statistics when authenticated.

## Persistent logs

OpenDrop writes local JSON-lines logs to:

- macOS: `~/Library/Logs/OpenDrop/open-drop.log`
- Linux: `$XDG_STATE_HOME/open-drop/logs/open-drop.log`, normally
  `~/.local/state/open-drop/logs/open-drop.log`
- Windows: `%LOCALAPPDATA%\OpenDrop\logs\open-drop.log`

`OPEN_DROP_LOG` and CLI `--log-file` override the path. Files rotate at 1 MiB;
the previous generation is kept as `open-drop.log.1`. Unix log files are restricted to the owner (`0600`).

Events cover server lifecycle, transfer activity, desktop imports,
authentication failures and HTTP errors. Records may include relative shared
file paths, byte counts, client LAN addresses and the configured shared root.
They must never include pairing tokens or full URL query strings.

## Privacy

There is no telemetry, analytics or remote logging. Persistent logs remain on
the local machine in the user-owned locations above. Crashes and network
traffic stay local unless the user's operating system reports them through
OS-level mechanisms outside OpenDrop's control.

## Data cleanup

Deleting the shared folder or its contents is a normal filesystem operation.
OpenDrop does not maintain a separate transfer database that needs pruning.
Log files can be deleted independently while the server is stopped.
