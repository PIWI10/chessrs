#![cfg_attr(windows, windows_subsystem = "windows")]
//! ChessRS: Chess.com in its own native window.
//!
//! Linux: the `webshell` base of webapps-rs (WebKitGTK, profile, single
//! instance, D-Bus control from the command line).
//! Windows and macOS: a small tao + wry window (`native.rs`).

/// Start page.
const HOME: &str = "https://www.chess.com/home";
/// Domains kept in the window (suffixes); a link clicked towards anywhere
/// else opens in the default browser. Google and Apple keep sign-in inside.
const HOSTS: &[&str] = &["chess.com", "chesscomfiles.com", "accounts.google.com", "appleid.apple.com"];
/// The ChessRS logo (assets/logo.svg rendered at 256 px).
const ICON_PNG: &[u8] = include_bytes!("../assets/chessrs-256.png");
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(not(target_os = "linux"))]
mod native;
mod links;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("ChessRS {VERSION}");
        return;
    }

    #[cfg(target_os = "linux")]
    webshell::run(webshell::AppSpec {
        id: "chessrs",
        name: "ChessRS",
        bus_name: "fr.piwi.ChessRS",
        home: HOME,
        hosts: HOSTS,
        cookie_domains: &["chess.com"],
        search_url: Some("https://www.chess.com/search?query={q}"),
        icon_png: Some(ICON_PNG),
        // WebKitGTK only: keeps the side panel on whole pixels (see the file).
        css: Some(include_str!("chess.css")),
        js: None,
        tray: false,
        user_agent: None,
        size: (1400.0, 950.0),
    });

    #[cfg(not(target_os = "linux"))]
    native::run();
}
