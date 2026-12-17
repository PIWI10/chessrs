#!/bin/sh
# ChessRS installer for Linux. No root needed: everything goes under ~/.local.
#
#   curl -fsSL https://raw.githubusercontent.com/PIWI10/chessrs/main/install.sh | sh
#                              download the latest release and install it
#   ./install.sh               from a release archive: install the prebuilt binary
#                              from a source checkout: build it first (cargo)
#   ./install.sh --uninstall   remove what this script installed
#                              (your profile ~/.local/share/webapps-rs/chessrs stays)
#
# PREFIX (default ~/.local) chooses where the binary goes: $PREFIX/bin.
set -eu

REPO=PIWI10/chessrs
ASSET=chessrs-x86_64-linux.tar.gz
PREFIX=${PREFIX:-$HOME/.local}
DATA=${XDG_DATA_HOME:-$HOME/.local/share}
BIN=$PREFIX/bin/chessrs
ICONS=$DATA/icons/hicolor
LAUNCHER=$DATA/applications/chessrs.desktop

say() { printf '%s\n' "$*"; }
die() { printf 'install.sh: %s\n' "$*" >&2; exit 1; }

refresh() {
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$DATA/applications" 2>/dev/null || true
  command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$ICONS" 2>/dev/null || true
}

build_hint() {
  say "ChessRS needs WebKitGTK 4.1, GTK 3 and libsoup 3:"
  say "  Arch:           sudo pacman -S --needed webkit2gtk-4.1 gtk3 libsoup3"
  say "  Debian/Ubuntu:  sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0 libsoup-3.0-0"
  say "  Fedora:         sudo dnf install webkit2gtk4.1 gtk3 libsoup3"
  say "Building from source also needs their -dev/-devel packages, a C compiler and Rust 1.88+."
}

case "${1:-}" in
  -h | --help) sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
  --uninstall)
    rm -f "$BIN" "$LAUNCHER" "$ICONS/scalable/apps/chessrs.svg" \
      "$ICONS/256x256/apps/chessrs.png" "$ICONS/512x512/apps/chessrs.png"
    refresh
    say "ChessRS removed (profile kept in $DATA/webapps-rs/chessrs)."
    exit 0 ;;
  "") ;;
  *) die "unknown option: $1" ;;
esac

[ "$(uname -s)" = Linux ] || die "this script is for Linux; see https://github.com/$REPO#install for Windows and macOS"

# Run through a pipe (curl ... | sh) there is no checkout next to the script:
# fetch the latest release archive and run its own installer.
HERE=$(cd "$(dirname "$0")" 2>/dev/null && pwd || pwd)
if [ ! -x "$HERE/bin/chessrs" ] && [ ! -f "$HERE/Cargo.toml" ]; then
  [ "$(uname -m)" = x86_64 ] || die "prebuilt binaries are x86_64 only; build from source: https://github.com/$REPO"
  command -v curl >/dev/null 2>&1 || die "curl not found"
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  say "Downloading the latest ChessRS..."
  curl -fsSL "https://github.com/$REPO/releases/latest/download/$ASSET" -o "$tmp/$ASSET"
  curl -fsSL "https://github.com/$REPO/releases/latest/download/$ASSET.sha256" -o "$tmp/$ASSET.sha256"
  (cd "$tmp" && sha256sum -c "$ASSET.sha256" >/dev/null) || die "checksum mismatch"
  tar -C "$tmp" -xzf "$tmp/$ASSET"
  sh "$tmp/chessrs/install.sh"
  exit 0
fi

if [ -x "$HERE/bin/chessrs" ]; then
  SRC=$HERE/bin/chessrs
else
  command -v cargo >/dev/null 2>&1 || { build_hint; die "cargo not found"; }
  say "Building (cargo build --release)..."
  (cd "$HERE" && cargo build --release --locked) || { build_hint; die "build failed"; }
  SRC=$HERE/target/release/chessrs
fi

mkdir -p "$(dirname "$BIN")"
# replace atomically: a running ChessRS keeps its old binary until restarted
cp "$SRC" "$BIN.new" && chmod 755 "$BIN.new" && mv -f "$BIN.new" "$BIN"
install -Dm644 "$HERE/assets/logo.svg" "$ICONS/scalable/apps/chessrs.svg"
install -Dm644 "$HERE/assets/chessrs-256.png" "$ICONS/256x256/apps/chessrs.png"
install -Dm644 "$HERE/assets/chessrs-512.png" "$ICONS/512x512/apps/chessrs.png"
mkdir -p "$(dirname "$LAUNCHER")"
cat >"$LAUNCHER" <<EOF
[Desktop Entry]
Version=1.0
Type=Application
Name=ChessRS
Comment=Chess.com in a native window
Exec=$BIN %U
Icon=chessrs
Terminal=false
StartupNotify=false
StartupWMClass=chessrs-rs
Categories=Game;BoardGame;
Keywords=chess;échecs;chess.com;
EOF
refresh

say "installed  $BIN"
say "launcher   $LAUNCHER"
"$BIN" --version >/dev/null 2>&1 || { say; build_hint; say "(the binary is installed but cannot start yet)"; }
case ":$PATH:" in
  *":$(dirname "$BIN"):"*) ;;
  *) say; say "Note: $(dirname "$BIN") is not in your PATH; the launcher works anyway." ;;
esac
