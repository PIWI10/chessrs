//! Which URLs stay in the ChessRS window.
#![cfg_attr(target_os = "linux", allow(dead_code))]

use crate::HOSTS;

/// Host of an http(s) URL, lower case, without port or credentials.
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?.split(':').next()?;
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

/// The URL belongs to a domain kept in the window.
pub fn keep(url: &str) -> bool {
    host_of(url).is_some_and(|h| HOSTS.iter().any(|d| h == *d || h.ends_with(&format!(".{d}"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domains_kept_in_the_window() {
        assert!(keep("https://www.chess.com/play/online"));
        assert!(keep("https://images.chesscomfiles.com/x.png"));
        assert!(keep("https://accounts.google.com/o/oauth2"));
        assert!(!keep("https://notchess.com/"));
        assert!(!keep("https://chess.com.evil.example/"));
        assert!(!keep("https://user@evil.example/?x=chess.com"));
        assert!(!keep("mailto:someone@chess.com"));
    }
}
