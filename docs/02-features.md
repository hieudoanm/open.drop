# 02 — Features

## Drag-and-drop sharing

The desktop controller presents a prominent drop target. Dropped files and
folders are copied into the shared folder with collision-safe names. Copies
run in the background so the interface remains responsive. If the server is
stopped, the drop starts it automatically.

## QR pairing

When sharing starts, the controller builds `http://<lan-ip>:<port>/?token=…`
and renders it as a QR code. The CLI prints the same URL and a terminal QR
code using unicode half-blocks.

## Browser transfer client

The server embeds a dependency-free browser UI split into local HTML, CSS and
JavaScript assets. Clients can browse the shared tree, download files, upload
files back, create folders and delete entries when write access is enabled.

## Read-only mode

Read-only sharing permits browsing and downloading but rejects upload, mkdir
and delete. It is intended for distributing files without allowing devices to
modify the host folder.

## Transfer statistics

The server maintains atomic counters for upload/download count, bytes and
active uploads. The desktop controller polls these statistics once per second
while running.


## Persistent local logs

CLI and desktop servers write JSON-lines lifecycle, transfer, import and
security events to a platform-local log file. Logs rotate at 1 MiB, keep one
backup, omit query strings and filter token-like fields. The desktop Server
card and CLI startup output show the active path.

## CLI server

`open-drop-server` exposes the same transfer engine without the native window:
choose a folder, bind address, port, token and read-only mode, then leave the
process running in a terminal.
