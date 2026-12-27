# Usage

## Desktop drag-and-drop

1. Open OpenDrop.
2. Choose the folder to share (the default is `~/Downloads/OpenDrop` when
   available).
3. Drag files or folders onto the large drop target.
4. Scan the QR code from another device on the same Wi-Fi.
5. Download the files in the browser UI.

Dropping while stopped starts the server automatically. Dropped folders are
copied recursively. Name collisions receive a numeric suffix instead of
overwriting existing files.

## Phone/tablet back to desktop

Open the pairing URL in the mobile browser and use Upload. Files are written
directly into the desktop shared folder.

## Browser controls

The browser UI can browse folders, download files, upload files, create
folders and delete entries. Read-only mode disables the mutation actions.

## CLI

```bash
open-drop-server                      # share ~/Downloads/OpenDrop on port 8734
open-drop-server --dir ./drop --port 9000
open-drop-server --readonly
open-drop-server --bind 127.0.0.1     # local-only testing
open-drop-server --log-file ./open-drop.log
```

Open the printed URL or scan the terminal QR code from another device.
`OPEN_DROP_TOKEN` can supply the token; otherwise a random one is generated.

## Logs

The desktop Server card shows the active log path. Logs are local JSON Lines and rotate at 1 MiB with one backup. Default paths are `~/Library/Logs/OpenDrop/open-drop.log` on macOS, `~/.local/state/open-drop/logs/open-drop.log` on Linux, and `%LOCALAPPDATA%\OpenDrop\logs\open-drop.log` on Windows. `OPEN_DROP_LOG` or CLI `--log-file` overrides the location.

Events include server start/stop, uploads, downloads, mkdir/delete, desktop imports, failed authentication and HTTP errors. Pairing tokens and full query strings are intentionally excluded.

## Safety

Use OpenDrop on trusted networks only. The pairing token is the capability
that protects the shared folder; anyone with the full URL can access the
server while it is running.
