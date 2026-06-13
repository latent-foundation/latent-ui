//! Pill-style tag label.

use leptos::prelude::*;

/// Renders a single uppercase tag pill. Styling comes from `.tag` in
/// `components.css`.
#[allow(non_snake_case)]
#[component]
pub fn Tag(#[prop(into)] label: String) -> impl IntoView {
    view! { <span class="tag">{label}</span> }
}
