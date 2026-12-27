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

The server embeds a dependency-free single-page UI. Clients can browse the
shared tree, download files, upload files back, create folders and delete
entries when write access is enabled.

## Read-only mode

Read-only sharing permits browsing and downloading but rejects upload, mkdir
and delete. It is intended for distributing files without allowing devices to
modify the host folder.

## Transfer statistics

The server maintains atomic counters for upload/download count, bytes and
active uploads. The desktop controller polls these statistics once per second
while running.

## CLI server

`open-drop-server` exposes the same transfer engine without the native window:
choose a folder, bind address, port, token and read-only mode, then leave the
process running in a terminal.
