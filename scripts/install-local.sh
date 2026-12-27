#!/usr/bin/env bash
# Build and install OpenDrop from this checkout.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUNE_DIR="$REPO_ROOT/packages/apps/desktop/rune"
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
APP_NAME="OpenDrop"
DESKTOP_BIN="open-drop-desktop"
INSTALL_DESKTOP_BIN="open-drop"
SERVER_BIN="open-drop-server"

usage() {
  cat <<'USAGE'
Usage: install-local.sh [--app|--binary|--server]

  --app     Build and install OpenDrop.app on macOS (default on macOS)
  --binary  Build the native controller and install it as `open-drop` in
            INSTALL_DIR (default ~/.local/bin)
  --server  Build the CLI server and install it as `open-drop-server` in
            INSTALL_DIR (default ~/.local/bin)
USAGE
}

MODE=""
for arg in "$@"; do
  case "$arg" in
    --app) MODE="app" ;;
    --binary) MODE="binary" ;;
    --server) MODE="server" ;;
    -h|--help) usage; exit 0 ;;
    *) echo "unknown option: $arg" >&2; usage >&2; exit 2 ;;
  esac
done
if [ -z "$MODE" ]; then
  if [ "$(uname -s)" = "Darwin" ]; then MODE="app"; else MODE="binary"; fi
fi

command -v cargo >/dev/null 2>&1 || {
  echo "cargo not found; install Rust from https://rustup.rs" >&2
  exit 1
}

case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*) EXE=".exe" ;;
  *) EXE="" ;;
esac

install_binary() {
  (cd "$RUNE_DIR" && cargo build --release --locked)
  mkdir -p "$INSTALL_DIR"
  install -m 0755 "$RUNE_DIR/target/release/$DESKTOP_BIN$EXE" "$INSTALL_DIR/$INSTALL_DESKTOP_BIN$EXE" 2>/dev/null \
    || cp "$RUNE_DIR/target/release/$DESKTOP_BIN$EXE" "$INSTALL_DIR/$INSTALL_DESKTOP_BIN$EXE"
  echo "OpenDrop installed to $INSTALL_DIR/$INSTALL_DESKTOP_BIN$EXE"
}

install_server() {
  (cd "$REPO_ROOT" && cargo build --release --locked -p open-drop-cli)
  mkdir -p "$INSTALL_DIR"
  install -m 0755 "$REPO_ROOT/target/release/$SERVER_BIN$EXE" "$INSTALL_DIR/$SERVER_BIN$EXE" 2>/dev/null \
    || cp "$REPO_ROOT/target/release/$SERVER_BIN$EXE" "$INSTALL_DIR/$SERVER_BIN$EXE"
  echo "open-drop-server installed to $INSTALL_DIR/$SERVER_BIN$EXE"
}

if [ "$MODE" = "server" ]; then
  install_server
  exit 0
fi

if [ "$MODE" = "binary" ] || [ "$(uname -s)" != "Darwin" ]; then
  install_binary
  exit 0
fi

"$RUNE_DIR/scripts/package-app.sh"
SRC="$RUNE_DIR/target/dist/$APP_NAME.app"
[ -d "$SRC" ] || { echo "expected app bundle at $SRC" >&2; exit 1; }

DEST="/Applications"
if [ ! -w "$DEST" ]; then
  DEST="$HOME/Applications"
  mkdir -p "$DEST"
fi

osascript -e 'tell application "OpenDrop" to quit' >/dev/null 2>&1 || true
rm -rf "$DEST/$APP_NAME.app"
cp -R "$SRC" "$DEST/$APP_NAME.app"
xattr -dr com.apple.quarantine "$DEST/$APP_NAME.app" 2>/dev/null || true
echo "OpenDrop installed to $DEST/$APP_NAME.app"
