# open-drop-cli

Command-line OpenDrop server — transfer files between computers and phones over
existing Wi-Fi. Starts the shared transfer engine, prints the pairing URL and a
scannable terminal QR code, then serves until `Ctrl+C`.

## Install

```bash
# from the repository root
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.drop/master/scripts/install.sh | bash

# or build from source
cargo install --path crates/open-drop-cli
```

## Usage

```bash
open-drop-server                      # share ~/Downloads/OpenDrop on port 8734
open-drop-server --dir ./drop --port 9000
open-drop-server --readonly           # browse/download only
open-drop-server --bind 127.0.0.1     # local-only testing
open-drop-server --log-file ./open-drop.log
```

| Flag         | Default                | Purpose                                   |
| ------------ | ---------------------- | ----------------------------------------- |
| `--dir`      | `~/Downloads/OpenDrop` | Folder shared with the network            |
| `--bind`     | `0.0.0.0`              | Bind address (`127.0.0.1` for local-only) |
| `--port`     | `8734`                 | Listen port; `0` picks a free port        |
| `--token`    | random 24-char         | Pairing token (env `OPEN_DROP_TOKEN`)     |
| `--log-file` | platform log path      | Persistent JSON-lines log (env `OPEN_DROP_LOG`) |
| `--readonly` | off                    | Disallow upload, mkdir and delete         |

Open the printed URL — or scan the QR code — from any phone or laptop on the
same Wi-Fi. The web UI needs the pairing token, which the QR code already
carries.

## Logs

The startup output prints the active log file. Defaults are `~/Library/Logs/OpenDrop/open-drop.log` on macOS, `~/.local/state/open-drop/logs/open-drop.log` on Linux and `%LOCALAPPDATA%\OpenDrop\logs\open-drop.log` on Windows. Logs are local JSON Lines, rotate at 1 MiB with one backup, are owner-only on Unix (`0600`), and omit pairing tokens/query strings.

Tokens shorter than 8 characters trigger a warning: the token is the only
capability guarding your files, and short ones are trivially guessable.
