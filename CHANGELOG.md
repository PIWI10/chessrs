# Changelog

## 0.2.0 (2026-12-17)

- **Windows and macOS.** ChessRS now runs on Windows 10/11 (WebView2) and
  macOS 11+ (WKWebView, Apple silicon and Intel), next to Linux (WebKitGTK).
  Own profile, ChessRS icon, game sounds without a first click, window size
  remembered, links to other sites opened in the default browser on a real
  click only, macOS menu with Cmd+C / Cmd+V / Cmd+Q.
- **One-step install.** Releases ship `ChessRS-windows-x64.exe`,
  `ChessRS-macos.dmg` (universal) and `chessrs-x86_64-linux.tar.gz`, each with
  its SHA-256. On Linux, `curl -fsSL …/install.sh | sh` downloads, checks and
  installs the latest release without root.
- Each release is built on GitHub's runners and must start and load a
  chess.com page on Windows and macOS before it is published.
- `chessrs --version`.

## 0.1.0 (2026-12-17)

- First version, Linux only: chess.com in a native WebKitGTK window on the
  `webshell` base of webapps-rs, with its own profile, launcher, logo and
  command line, and a fix for the *Start game* button that shook by one pixel
  on hover.
