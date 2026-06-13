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
//! [`ThemeToggle`] renders the dark/light switch; [`Tag`] renders a pill label.
//! Both rely on the `.theme-toggle` / `.tag` rules in `components.css`.

pub mod components;
pub mod theme;

pub use components::{Tag, ThemeToggle};
