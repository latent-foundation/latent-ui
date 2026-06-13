//! Dark / light theme toggle button.
//!
//! Reads the `RwSignal<bool>` theme context (dark = `true`) provided by the app
//! root and flips it on click. Styling comes from `.theme-toggle` in
//! `components.css`.

use leptos::prelude::*;

/// Renders the theme switch — a moon glyph in dark mode, a sun in light mode.
///
/// Expects an `RwSignal<bool>` to be present in context; panics with a clear
/// message if the app root forgot to `provide_context` it.
#[allow(non_snake_case)]
#[component]
pub fn ThemeToggle() -> impl IntoView {
    let is_dark = use_context::<RwSignal<bool>>().expect("theme context");

    view! {
        <button
            class="theme-toggle"
            on:click=move |_| is_dark.update(|d| *d = !*d)
            title="toggle theme"
        >
            {move || if is_dark.get() { "☾" } else { "☀" }}
        </button>
    }
}
