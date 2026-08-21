---
name: latent-ui
description: Context for the latent-ui Leptos crate — the shared Rust/WASM component library for latent. projects (latent.foundation, ido, logos). Provides theme machinery, ThemeToggle, Tag, Icon (the ecosystem's only icon source), platform detection, and the architecture for consuming latent-design CSS via Trunk submodule. Use when building or modifying any latent. Leptos app.
user-invocable: false
auto-attach: ["**/src/**/*.rs", "**/Cargo.toml", "**/index.html"]
---

# latent-ui — skill context

The production Leptos component layer for the `latent.` ecosystem. CSS and brand atoms
live in `latent-design`; this crate provides Rust behavior that pairs with those styles.

**Ecosystem canon** (architecture, conventions, bootstrap guide) lives in the
**latent well** — the single authoritative home for latent. docs (`ecosystem`,
`conventions`, `bootstrap-new-app` wiki pages). Read the well for shared context; this
skill covers only what is specific to this crate.

---

## What's exported

### `latent_ui::theme`

```rust
pub fn initial_theme() -> bool                        // reads <html data-theme> — true = dark
pub fn setup_theme_effect(is_dark: RwSignal<bool>)    // syncs DOM + localStorage on change
pub const STORAGE_KEY: &str                           // "latent-theme"
```

### `latent_ui::ThemeToggle`

```rust
#[component]
pub fn ThemeToggle() -> impl IntoView
```

Reads `RwSignal<bool>` from Leptos context (panics with a clear message if missing).
Renders ☾/☀. Styled by `.theme-toggle` in `components.css`.

### `latent_ui::Tag`

```rust
#[component]
pub fn Tag(#[prop(into)] label: String) -> impl IntoView
```

Pill-style uppercase label. Styled by `.tag` in `components.css`.

### `latent_ui::Icon`

```rust
#[component]
pub fn Icon(name: &'static str, #[prop(default = 15)] size: i32) -> impl IntoView
```

Inline Lucide glyph, 1.6px stroke, `currentColor`. The **only** icon source in the
ecosystem — never emoji, never a CDN binding (it can't re-bind across reactive
re-renders). Unknown names render empty, not a panic. Styled by `.icon`; add glyphs
to the table in `src/components/icon.rs` under canonical Lucide names.

### `latent_ui::platform`

```rust
pub fn is_mac() -> bool    // user-agent sniff, cached
```

Use this, never `cfg!(target_os = …)` — the frontend is `wasm32`, so the cfg
describes the build target rather than the host, silently.

---

## Leptos 0.8 patterns

- Signals: `RwSignal::new(val)` · `.get()` · `.update(|v| *v = …)` · `.write()` for `DerefMut`
- Context: `provide_context(signal)` in parent · `use_context::<T>().expect("…")` in descendants
- Components: `#[component]` + return `impl IntoView`
- Effects: `Effect::new(move |_| { … })`

---

## App bootstrap — every latent. app root must do this

```rust
use latent_ui::theme::{initial_theme, setup_theme_effect};

let is_dark = RwSignal::new(initial_theme());   // reads <html data-theme> from anti-FOUC script
provide_context(is_dark);                        // shared across the whole tree
setup_theme_effect(is_dark);                     // keeps DOM + localStorage in sync
```

`is_dark: RwSignal<bool>` is the single source of truth. `ThemeToggle` and any component
that switches assets on theme reads it from context — never from props.

---

## CSS loading (Trunk + submodule)

CSS is **not** embedded in the crate. Each app vendors `latent-design` as a git submodule
and loads it via Trunk. Cascade order is mandatory:

```html
<link data-trunk rel="css"      href="vendor/latent-design/tokens.css" />
<link data-trunk rel="css"      href="vendor/latent-design/components.css" />
<link data-trunk rel="css"      href="style/app.css" />
<link data-trunk rel="copy-dir" href="vendor/latent-design/fonts" />
<link data-trunk rel="copy-dir" href="vendor/latent-design/assets" />
```

---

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

Sets `data-theme` before WASM boots. Without it there's a flash of the wrong theme.

---

## Theme-reactive asset paths

When a component needs to switch SVG assets on theme:

```rust
let mark_src = move || if is_dark.get() {
    "/assets/latent-mark-dark.svg"
} else {
    "/assets/latent-mark-light.svg"
};
```

Assets are copied by Trunk from `vendor/latent-design/assets/` to `dist/assets/` —
the `/assets/` path prefix always works at runtime.

---

## Cargo dependency forms

```toml
# Production — pinned git tag:
latent-ui = { git = "https://github.com/latent-foundation/latent-ui", tag = "v0.2.0" }

# Local dev override (do not commit):
[patch."https://github.com/latent-foundation/latent-ui"]
latent-ui = { path = "../latent-ui" }
```

---

## Components graduating from apps into this crate

Wait until a second consumer reveals the real API shape — don't move prematurely:

- `SiteHeader` — nav items as `Vec<NavItem>` props; `ThemeToggle` already here
- `SiteFooter` — copyright + links as props
- `ProjectRow` — primitive props (not the app's `Project` type)
