<!-- vitrine:debut -->
<p align="center">
  <img src="docs/vitrine/logo.png" width="200" alt="ChessRS logo">
</p>

<h1 align="center">ChessRS: Chess.com in a real native desktop window</h1>

<p align="center"><b>Your chess games in their own window, not one more browser tab.</b></p>

<p align="center">
  The real chess.com in a light native window: its own profile, launcher icon and a single small binary.<br>
  Rust on tao + wry. Windows, macOS and Linux, installed in one step.
</p>

<p align="center">
  <img src="docs/vitrine/badge-1.png" height="24" alt="Rust: tao + wry">
  <img src="docs/vitrine/badge-2.png" height="24" alt="Windows: WebView2">
  <img src="docs/vitrine/badge-3.png" height="24" alt="macOS: WKWebView">
  <img src="docs/vitrine/badge-4.png" height="24" alt="Linux: WebKitGTK">
  <img src="docs/vitrine/badge-5.png" height="24" alt="license: MIT">
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#features">Features</a> ·
  <a href="#command-line-linux">Command line</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#status">Status</a>
</p>

<p align="center">
  <a href="#install"><img src="docs/vitrine/bouton-1.png" height="36" alt="Install"></a>
  <a href="https://github.com/PIWI10/chessrs/releases/latest"><img src="docs/vitrine/bouton-2.png" height="36" alt="Releases"></a>
</p>
<!-- vitrine:fin -->

**English** · [Français](README.fr.md)

ChessRS opens chess.com in its own native desktop window instead of one more browser tab. It is
the real site, shown as is in a light system web view (WebView2 on Windows, WKWebView on macOS,
WebKitGTK on Linux), with its own profile so you stay signed in, its own icon in your launcher,
and a single small binary written in Rust.

## Install

| System | Download | Then |
|---|---|---|
| Windows 10 / 11 (x64) | [ChessRS-windows-x64.exe](https://github.com/PIWI10/chessrs/releases/latest/download/ChessRS-windows-x64.exe) | run it; pin it to Start or the taskbar |
| macOS 11+ (Apple silicon and Intel) | [ChessRS-macos.dmg](https://github.com/PIWI10/chessrs/releases/latest/download/ChessRS-macos.dmg) | drag ChessRS into Applications |
| Linux x86_64 | one command, below | ChessRS appears in your launcher |

```sh
curl -fsSL https://raw.githubusercontent.com/PIWI10/chessrs/main/install.sh | sh
```

The Linux script needs no root: it downloads the latest release, checks its SHA-256, and puts
the binary in `~/.local/bin`, the icon in `~/.local/share/icons` and a launcher in
`~/.local/share/applications`. It needs the WebKitGTK 4.1 runtime, present on most desktops
(Arch: `webkit2gtk-4.1`, Debian/Ubuntu: `libwebkit2gtk-4.1-0`, Fedora: `webkit2gtk4.1`).
`sh install.sh --uninstall` removes it again.

**First launch.** The downloads are not signed with a paid certificate, so the system asks once:

- Windows SmartScreen: *More info*, then *Run anyway*.
- macOS: if it says ChessRS cannot be checked, open *System Settings → Privacy & Security* and
  click *Open Anyway* (or run `xattr -dr com.apple.quarantine /Applications/ChessRS.app`).

Every download has a `.sha256` file next to it in the
[release](https://github.com/PIWI10/chessrs/releases/latest).

## Features

- **Its own window**, with the ChessRS icon, not a tab lost among others.
- **Its own profile**: sign in once, stay signed in. Google and Apple sign-in stay in the window.
- **Game sounds** play without clicking the page first.
- **Links elsewhere** open in your default browser; chess.com pop-ups stay in the window.
  Only real clicks open the browser, so ads never do.
- **Window size remembered** between launches.
- **macOS menu** with the usual Cmd+C, Cmd+V, Cmd+Q.
- **Linux extras** (from the [webapps-rs](https://github.com/PIWI10/webapps-rs) base): single
  instance, control from the terminal, and a fix for a WebKitGTK glitch where the
  *Start game* button shook by one pixel on hover.

## Command line (Linux)

```
chessrs [--hidden] [URL]          start, or bring back the running window
chessrs show | hide | toggle      show, hide, toggle
chessrs quit | reload             quit, reload
chessrs open URL|/path            go to a page (chessrs open /puzzles)
chessrs search TEXT               chess.com search
chessrs url                       address of the current page
chessrs --version
```

On Windows and macOS: `chessrs --version`, and `chessrs URL` opens that chess.com page.

## Build from source

Rust 1.88 or newer. Linux also needs the WebKitGTK, GTK 3 and libsoup 3 development packages
(Arch: `sudo pacman -S --needed webkit2gtk-4.1 gtk3 libsoup3 base-devel`); Windows and macOS
need nothing more.

```sh
git clone https://github.com/PIWI10/chessrs && cd chessrs
cargo build --release      # target/release/chessrs
./install.sh               # Linux: builds, then installs to ~/.local
```

## How it works

```
src/main.rs        start page, kept domains, icon; on Linux hands over to webshell
src/native.rs      Windows and macOS: tao window + wry web view, profile, links, macOS menu
src/links.rs       which addresses stay in the window (unit-tested)
src/chess.css      Linux only: keeps the side panel on whole pixels
build.rs           Windows: the logo becomes the icon of chessrs.exe
assets/            logo (SVG source, PNG, ICO)
packaging/macos/   Info.plist of ChessRS.app
install.sh         Linux installer (release archive, source checkout or curl | sh)
.github/workflows/release.yml   builds the three systems, starts ChessRS on Windows and
                                macOS until chess.com has loaded, publishes the release
```

Profiles: `%LOCALAPPDATA%\ChessRS` on Windows, `~/Library/Application Support/ChessRS` (and
WebKit's own store) on macOS, `~/.local/share/webapps-rs/chessrs` on Linux.

## Status

- Linux: used on Arch Linux (Omarchy, Hyprland, NVIDIA); sign-in kept across restarts, the
  button fix measured in the page.
- Windows and macOS: every release is built on GitHub's runners, started, and must load a
  chess.com page before it is published. Not yet tried by hand on a personal machine.
- Signing in with Google inside the window has not been tried; Google sometimes refuses
  embedded web views. Email and password work.

<!-- vitrine:avis:debut -->
## Disclaimer

ChessRS is an independent personal project, not affiliated with or endorsed by Chess.com. Chess.com is a trademark of its owner. ChessRS shows the official site as it is and copies none of its content or images; the ChessRS name and logo are original.
<!-- vitrine:avis:fin -->

## License

MIT.

<!-- vitrine:famille:debut -->
---

<p align="center"><sub>
  <b>Rust apps</b>, from the same family:<br>
  <a href="https://github.com/PIWI10/FM-RS">FM-RS</a> ·
  <a href="https://github.com/PIWI10/webapps-rs">webapps-rs</a> ·
  <a href="https://github.com/PIWI10/zapfast-glass">ZapFast Glass</a> ·
  <a href="https://github.com/PIWI10/dionysos-glass">Dionysos Glass</a>
</sub></p>
<!-- vitrine:famille:fin -->
