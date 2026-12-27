#!/usr/bin/env bash
# Install OpenDrop from the latest GitHub release, falling back to source.
set -euo pipefail

REPO="hieudoanm/open.drop"
command -v curl >/dev/null 2>&1 || { echo "curl is required" >&2; exit 1; }
INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"
APP_NAME="OpenDrop"

usage() {
  cat <<'USAGE'
Usage: install.sh [--app|--binary|--server]

Install OpenDrop from the latest release. On macOS --app (the default)
installs the OpenDrop.app bundle DMG. --binary installs the native controller
as `open-drop`; --server installs the CLI as `open-drop-server`. Linux uses
--binary by default. INSTALL_DIR defaults to ~/.local/bin.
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

os_name() { uname -s; }
is_windows() { case "$(os_name)" in MINGW*|MSYS*|CYGWIN*) return 0;; *) return 1;; esac }

target_triple() {
  local machine os
  machine="$(uname -m)"
  os="$(os_name)"
  case "$machine" in
    arm64|aarch64) machine="aarch64" ;;
    x86_64|amd64) machine="x86_64" ;;
    *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
  esac
  if is_windows; then
    echo "${machine}-pc-windows-msvc"
  elif [ "$os" = "Darwin" ]; then
    echo "${machine}-apple-darwin"
  elif [ "$os" = "Linux" ]; then
    echo "${machine}-unknown-linux-gnu"
  else
    echo "unsupported operating system: $os" >&2
    exit 1
  fi
}

download() { # $1 asset, $2 output
  curl -fsSL --connect-timeout 15 --retry 3 \
    -o "$2" "https://github.com/${REPO}/releases/latest/download/$1" \
    2>/dev/null && [ -s "$2" ]
}

install_downloaded_binary() { # $1 kind: desktop|server
  local kind="$1" triple asset exe install_name tmp
  triple="$(target_triple)"
  exe=""
  install_name="open-drop"
  if is_windows; then exe=".exe"; fi
  if [ "$kind" = "server" ]; then
    asset="open-drop-server-${triple}${exe}"
    install_name="open-drop-server"
  else
    asset="open-drop-${triple}${exe}"
  fi
  tmp="$(mktemp -d)"
  if download "$asset" "$tmp/$install_name$exe"; then
    chmod +x "$tmp/$install_name$exe" 2>/dev/null || true
    mkdir -p "$INSTALL_DIR"
    install -m 0755 "$tmp/$install_name$exe" "$INSTALL_DIR/$install_name$exe" 2>/dev/null \
      || cp "$tmp/$install_name$exe" "$INSTALL_DIR/$install_name$exe"
    rm -rf "$tmp"
    echo "$install_name installed to $INSTALL_DIR/$install_name$exe"
    return 0
  fi
  rm -rf "$tmp"
  return 1
}

install_from_source() {
  command -v git >/dev/null 2>&1 || {
    echo "No release artifact was available and git is not installed." >&2
    exit 1
  }
  command -v cargo >/dev/null 2>&1 || {
    echo "No release artifact was available and cargo is not installed." >&2
    echo "Install Rust from https://rustup.rs and retry." >&2
    exit 1
  }
  local tmp mode
  mode="$MODE"
  if [ "$mode" != "server" ] && [ "$mode" != "binary" ]; then
    mode="binary"
  fi
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  git clone --depth 1 "https://github.com/${REPO}.git" "$tmp/open.drop"
  "$tmp/open.drop/scripts/install-local.sh" "--$mode"
}

if [ -z "$MODE" ]; then
  if [ "$(os_name)" = "Darwin" ]; then MODE="app"; else MODE="binary"; fi
fi

if [ "$MODE" = "server" ]; then
  install_downloaded_binary server || install_from_source
  exit 0
fi

if [ "$MODE" = "binary" ]; then
  install_downloaded_binary desktop || install_from_source
  exit 0
fi

if [ "$(os_name)" != "Darwin" ]; then
  install_downloaded_binary desktop || install_from_source
  exit 0
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
APPLE_TRIPLE="$(target_triple)"
DMG_ASSET="open-drop-${APPLE_TRIPLE}.dmg"
DMG="$TMP/$DMG_ASSET"
if download "$DMG_ASSET" "$DMG" \
    && hdiutil attach "$DMG" -mountpoint "$TMP/mnt" -nobrowse -quiet; then
  SRC="$TMP/mnt/$APP_NAME.app"
  if [ -d "$SRC" ]; then
    DEST="/Applications"
    [ -w "$DEST" ] || { DEST="$HOME/Applications"; mkdir -p "$DEST"; }
    rm -rf "$DEST/$APP_NAME.app"
    cp -R "$SRC" "$DEST/$APP_NAME.app"
    hdiutil detach "$TMP/mnt" -quiet
    xattr -dr com.apple.quarantine "$DEST/$APP_NAME.app" 2>/dev/null || true
    echo "OpenDrop installed to $DEST/$APP_NAME.app"
    echo "First launch: right-click → Open (ad-hoc signed build)."
    exit 0
  fi
  hdiutil detach "$TMP/mnt" -quiet || true
fi

echo "Release app bundle unavailable; trying the binary/source fallback..." >&2
install_downloaded_binary desktop || install_from_source
