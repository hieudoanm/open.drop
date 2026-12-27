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

- Desktop: the Server card shows port, shared folder, upload/download counts,
  bytes and active uploads.
- CLI: the terminal prints the pairing URL and QR code at startup.
- Browser/client API: `/api/health` is the unauthenticated liveness endpoint;
  `/api/info` returns metadata and statistics when authenticated.

## Privacy

There is no telemetry, analytics or remote logging. Crashes and network
traffic stay local unless the user's operating system reports them through
OS-level mechanisms outside OpenDrop's control.

## Data cleanup

Deleting the shared folder or its contents is a normal filesystem operation.
OpenDrop does not maintain a separate transfer database that needs pruning.
