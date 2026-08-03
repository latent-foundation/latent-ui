//! `latent-ui` — shared Leptos UI for latent. projects.
//!
//! This crate is the production translation of the latent. design canon. Its
//! visual styling lives in the companion `latent-design` repo (`tokens.css` +
//! `components.css`), which each consuming app vendors via git submodule and
//! loads through Trunk. This crate provides the *behavior*: the theme signal
//! machinery and the small set of app-agnostic components that pair with those
//! styles.
//!
//! ## Theme
//! [`theme::initial_theme`] reads the `data-theme` the inline HTML script set
//! before WASM boots; [`theme::setup_theme_effect`] keeps the DOM attribute and
//! `localStorage` in sync. Provide an `RwSignal<bool>` (dark = `true`) via
//! Leptos context and every component here picks it up.
//!
//! ## Components
//! [`ThemeToggle`] renders the dark/light switch, [`Tag`] a pill label, and
//! [`Icon`] any glyph from the ecosystem's Lucide set. Each relies on the
//! matching `.theme-toggle` / `.tag` / `.icon` rules in `components.css`.
//!
//! ## Platform
//! [`platform::is_mac`] answers "is the host macOS?" for the few places chrome
//! or copy must follow the OS. It exists because `cfg!(target_os = …)` is
//! always wrong in a WASM frontend — it describes the build target, not the
//! machine.

pub mod components;
pub mod platform;
pub mod theme;

pub use components::{Icon, Tag, ThemeToggle};
