---
name: latent-ui
description: Context for the latent-ui Leptos crate — the shared Rust/WASM component library for latent. projects (latent.foundation, ido, logos). Provides theme machinery, ThemeToggle, Tag, and the architecture for consuming latent-design CSS via Trunk submodule. Use when building or modifying any latent. Leptos app.
user-invocable: false
auto-attach: ["**/src/**/*.rs", "**/Cargo.toml", "**/index.html"]
---

# latent-ui — skill context

The production Leptos component layer for the `latent.` ecosystem. CSS and brand atoms live in `latent-design`; this crate provides Rust behavior that pairs with those styles.

## What's exported

### `latent_ui::theme`

```rust
pub fn initial_theme() -> bool          // reads <html data-theme> — true = dark
pub fn setup_theme_effect(is: RwSignal<bool>)  // syncs DOM + localStorage on change
pub const STORAGE_KEY: &str             // "latent-theme"
```

### `latent_ui::ThemeToggle`

```rust
#[component]
pub fn ThemeToggle() -> impl IntoView
```
Reads `RwSignal<bool>` from Leptos context (panics with a clear message if missing). Renders ☾/☀. Styled by `.theme-toggle` in `components.css`.

### `latent_ui::Tag`

```rust
#[component]
pub fn Tag(#[prop(into)] label: String) -> impl IntoView
```
Pill-style uppercase label. Styled by `.tag` in `components.css`.

## Leptos version and patterns

Uses Leptos **0.8.x**. Key patterns:
- Signals: `RwSignal::new(val)`, `.get()`, `.update(|v| *v = …)`, `.write()` for `DerefMut`
- Context: `provide_context(signal)` in parent, `use_context::<T>()` in descendants
- Components: `#[component]` + `#[allow(non_snake_case)]`, return `impl IntoView`
- Effects: `Effect::new(move |_| { … })`

## App bootstrap pattern

Every latent. app's root must:

```rust
use latent_ui::theme::{initial_theme, setup_theme_effect};

let is_dark = RwSignal::new(initial_theme());
provide_context(is_dark);
setup_theme_effect(is_dark);
```

The `is_dark: RwSignal<bool>` context is the single source of truth — `ThemeToggle` and any component that switches assets on theme reads it from context, not from props.

## CSS loading (Trunk + submodule)

CSS is **not** embedded in the crate. Each app vendors `latent-design` as a git submodule at `vendor/latent-design` and loads it via Trunk:

```html
<link data-trunk rel="css"      href="vendor/latent-design/tokens.css" />
<link data-trunk rel="css"      href="vendor/latent-design/components.css" />
<link data-trunk rel="css"      href="style/app.css" />
<link data-trunk rel="copy-dir" href="vendor/latent-design/fonts" />
<link data-trunk rel="copy-dir" href="vendor/latent-design/assets" />
```

The cascade order is mandatory — `tokens.css` defines the custom properties that `components.css` and `app.css` use.

## Anti-FOUC script

Must appear in `index.html` `<head>` **before** any CSS:

```html
<script>
  (function () {
    var saved = localStorage.getItem("latent-theme");
    var theme = saved || (window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark");
    document.documentElement.setAttribute("data-theme", theme);
  })();
</script>
```

This sets `data-theme` before the WASM bundle boots. Without it there's a flash of the wrong theme on load.

## Asset paths

When a component needs to switch assets on theme, the convention is:

```rust
let mark_src = move || if is_dark.get() {
    "/assets/latent-mark-dark.svg"
} else {
    "/assets/latent-mark-light.svg"
};
```

Assets are copied by Trunk from `vendor/latent-design/assets/` to `dist/assets/` — the path prefix `/assets/` always works at runtime.

## Cargo dependency forms

```toml
# Local dev (siblings on disk):
latent-ui = { path = "../latent-ui" }

# Production:
latent-ui = { git = "https://github.com/latent-foundation/latent-ui", tag = "v0.1.0" }

# Patch override (develop against local copy without editing the git dep line):
[patch."https://github.com/latent-foundation/latent-ui"]
latent-ui = { path = "../latent-ui" }
```

## Components graduating from apps into this crate

These are currently in `latent.foundation` but will move here when a second app needs them:
- `SiteHeader` — nav items will be `Vec<NavItem>` props; `ThemeToggle` is already here
- `SiteFooter` — copyright + links as props
- `ProjectRow` — takes primitive props (not the app's `Project` type)

Don't move them prematurely — wait until a second consumer reveals the real API shape.
