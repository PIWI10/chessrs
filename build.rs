//! Windows: the ChessRS logo becomes the icon of chessrs.exe.

fn main() {
    println!("cargo:rerun-if-changed=assets/chessrs.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/chessrs.ico");
        res.set("ProductName", "ChessRS");
        res.set("FileDescription", "ChessRS");
        res.compile().expect("Windows resources");
    }
}
