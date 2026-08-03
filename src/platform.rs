//! Host-platform detection, for the few places chrome or copy must match the OS.
//!
//! Every latent. frontend compiles to `wasm32`, so `cfg!(target_os = …)`
//! describes the WASM target rather than the machine the app is running on —
//! it is always wrong here, and wrong in a way that compiles cleanly. The
//! webview's user agent is the signal to use instead.
//!
//! It also has to be a *synchronous* signal. A Tauri app's title-bar control
//! layout differs per platform, and an async round trip to the backend would
//! paint the wrong chrome first and then snap.

use std::sync::OnceLock;

/// Whether the host is macOS — every Mac webview (WKWebView, and Chromium on
/// macOS) reports `Macintosh` in its user agent. Probed once and cached; the
/// answer can't change mid-session.
pub fn is_mac() -> bool {
    static MAC: OnceLock<bool> = OnceLock::new();
    *MAC.get_or_init(|| {
        web_sys::window()
            .and_then(|w| w.navigator().user_agent().ok())
            .is_some_and(|ua| ua.contains("Macintosh"))
    })
}
