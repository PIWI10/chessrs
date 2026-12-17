//! Windows (WebView2) and macOS (WKWebView): ChessRS in a tao + wry window.
//!
//! What it does: one window on chess.com with its own profile, the ChessRS
//! icon, sound without a first click, the window size remembered, chess.com
//! pop-ups kept in the window and links to other sites opened in the default
//! browser. On macOS an application menu gives Cmd+C / Cmd+V / Cmd+Q.
//!
//! `CHESSRS_SMOKE=1`: exits with code 0 once a chess.com page has loaded, 2
//! after 90 s without one (used by the release workflow).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tao::dpi::LogicalSize;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, Window, WindowBuilder};
use wry::{NewWindowResponse, PageLoadEvent, WebContext, WebViewBuilder};

use crate::links::keep;
use crate::{HOME, HOSTS, ICON_PNG, VERSION};

enum UserEvent {
    /// A chess.com page asked for a new window: show it in this one.
    Navigate(String),
    /// A chess.com page finished loading.
    Loaded,
}

pub fn run() {
    let smoke = std::env::var_os("CHESSRS_SMOKE").is_some();
    let start = std::env::args()
        .skip(1)
        .find(|a| keep(a))
        .unwrap_or_else(|| HOME.to_string());
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let (width, height, maximized) = load_window(&dir);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    #[cfg(target_os = "macos")]
    let menu = mac_menu();

    let window = WindowBuilder::new()
        .with_title("ChessRS")
        .with_inner_size(LogicalSize::new(width, height))
        .with_maximized(maximized)
        .with_window_icon(icon())
        .build(&event_loop)
        .expect("ChessRS: cannot open a window");

    let mut context = WebContext::new(Some(dir.join("webview")));
    let nav_proxy = event_loop.create_proxy();
    let load_proxy = event_loop.create_proxy();
    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(start)
        .with_autoplay(true)
        .with_background_color((18, 18, 23, 255))
        .with_initialization_script_for_main_only(links_js(), true)
        .with_ipc_handler(|req: wry::http::Request<String>| {
            // only pages of the kept domains may ask to open a link outside
            if !keep(&req.uri().to_string()) || req.body().len() > 64 * 1024 {
                return;
            }
            let Ok(msg) = serde_json::from_str::<serde_json::Value>(req.body()) else { return };
            if let Some(url) = msg.get("open").and_then(|u| u.as_str()) {
                open_external(url);
            }
        })
        .with_new_window_req_handler(move |url, _| {
            if keep(&url) {
                let _ = nav_proxy.send_event(UserEvent::Navigate(url));
            } else {
                open_external(&url);
            }
            NewWindowResponse::Deny
        })
        .with_on_page_load_handler(move |event, url| {
            if matches!(event, PageLoadEvent::Finished) && keep(&url) {
                let _ = load_proxy.send_event(UserEvent::Loaded);
            }
        })
        .build(&window)
        .expect("ChessRS: cannot create the web view");

    let started = Instant::now();
    event_loop.run(move |event, _, control_flow| {
        // keep the profile, the menu and the web view alive as long as the loop
        let _ = (&context, &webview);
        #[cfg(target_os = "macos")]
        let _ = &menu;

        *control_flow = if smoke {
            ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(500))
        } else {
            ControlFlow::Wait
        };
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                save_window(&dir, &window);
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::Navigate(url)) => {
                let _ = webview.load_url(&url);
            }
            Event::UserEvent(UserEvent::Loaded) if smoke => {
                println!("ChessRS {VERSION}: chess.com loaded");
                std::process::exit(0);
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. })
                if smoke && started.elapsed() > Duration::from_secs(90) =>
            {
                eprintln!("ChessRS {VERSION}: no chess.com page after 90 s");
                std::process::exit(2);
            }
            _ => {}
        }
    });
}

// ------------------------------------------------------------------ links

/// Opens a link in the default browser (web and mail links only).
fn open_external(url: &str) {
    let web = url.starts_with("https://") || url.starts_with("http://");
    if web || url.starts_with("mailto:") {
        let _ = open::that_detached(url);
    }
}

/// Main frame only: a click on a link to another site goes to the default
/// browser. Only clicks count, so ads and embedded frames never open a tab.
fn links_js() -> String {
    let hosts = serde_json::to_string(HOSTS).unwrap_or_else(|_| "[]".into());
    format!(
        r#"(() => {{
  const HOSTS = {hosts};
  const kept = h => HOSTS.some(d => h === d || h.endsWith("." + d));
  document.addEventListener("click", e => {{
    if (e.defaultPrevented || e.button !== 0) return;
    const a = e.target && e.target.closest ? e.target.closest("a[href]") : null;
    if (!a) return;
    let u;
    try {{ u = new URL(a.href, location.href); }} catch (_) {{ return; }}
    if (!/^https?:$/.test(u.protocol) || kept(u.hostname)) return;
    e.preventDefault();
    e.stopPropagation();
    window.ipc.postMessage(JSON.stringify({{ open: u.href }}));
  }}, true);
}})();"#
    )
}

// ------------------------------------------------------------------ window

/// Per-user data: %LOCALAPPDATA%\ChessRS, ~/Library/Application Support/ChessRS.
fn data_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("ChessRS")
}

fn load_window(dir: &Path) -> (f64, f64, bool) {
    let v: serde_json::Value = std::fs::read_to_string(dir.join("window.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let num = |k: &str, d: f64| v.get(k).and_then(|x| x.as_f64()).filter(|x| (400.0..=10000.0).contains(x)).unwrap_or(d);
    (num("width", 1400.0), num("height", 950.0), v.get("maximized").and_then(|x| x.as_bool()).unwrap_or(false))
}

fn save_window(dir: &Path, window: &Window) {
    let maximized = window.is_maximized();
    let (mut width, mut height, _) = load_window(dir);
    if !maximized {
        let size: LogicalSize<f64> = window.inner_size().to_logical(window.scale_factor());
        (width, height) = (size.width, size.height);
    }
    let json = serde_json::json!({ "width": width, "height": height, "maximized": maximized });
    let _ = std::fs::write(dir.join("window.json"), json.to_string());
}

/// The ChessRS logo as a window icon.
fn icon() -> Option<Icon> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(ICON_PNG));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba {
        return None;
    }
    buf.truncate(info.buffer_size());
    Icon::from_rgba(buf, info.width, info.height).ok()
}

/// macOS application menu: without it, Cmd+C, Cmd+V and Cmd+Q do nothing
/// in a web view.
#[cfg(target_os = "macos")]
fn mac_menu() -> muda::Menu {
    use muda::{Menu, PredefinedMenuItem as P, Submenu};
    let app = Submenu::with_items(
        "ChessRS",
        true,
        &[&P::about(None, None), &P::separator(), &P::hide(None), &P::separator(), &P::quit(None)],
    )
    .expect("menu");
    let edit = Submenu::with_items(
        "Edit",
        true,
        &[
            &P::undo(None),
            &P::redo(None),
            &P::separator(),
            &P::cut(None),
            &P::copy(None),
            &P::paste(None),
            &P::select_all(None),
        ],
    )
    .expect("menu");
    let window = Submenu::with_items(
        "Window",
        true,
        &[&P::minimize(None), &P::fullscreen(None), &P::close_window(None)],
    )
    .expect("menu");
    let menu = Menu::with_items(&[&app, &edit, &window]).expect("menu");
    menu.init_for_nsapp();
    menu
}
