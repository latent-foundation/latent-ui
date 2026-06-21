# latent-ui

Shared Leptos UI components and theme machinery for the `latent.` ecosystem. The
production translation of the [latent-design](https://github.com/latent-foundation/latent-design)
brand canon into idiomatic Leptos/Rust.

**CSS lives in `latent-design`.** This crate provides behavior — the theme signal, the
toggle button, reusable components. Styling comes separately via the `latent-design`
git submodule and Trunk.

For ecosystem architecture (3-layer model, CSS cascade, anti-FOUC, dependency pinning)
see [`latent-design/docs/ecosystem.md`](https://github.com/latent-foundation/latent-design/blob/main/docs/ecosystem.md).
For engineering conventions see [`latent-design/docs/conventions.md`](https://github.com/latent-foundation/latent-design/blob/main/docs/conventions.md).

---

## What's in the crate

### `latent_ui::theme`

Theme signal wiring for dark/light mode. Every latent. app bootstraps with this.

```rust
use latent_ui::theme::{initial_theme, setup_theme_effect, STORAGE_KEY};

// In your App root component:
let is_dark = RwSignal::new(initial_theme()); // reads <html data-theme> set by the FOUC script
provide_context(is_dark);                      // makes it available to all descendants
setup_theme_effect(is_dark);                   // keeps DOM + localStorage in sync
```

`initial_theme()` reads `<html data-theme="...">` set by the anti-FOUC inline script.
Returns `true` for dark, `false` for light, defaults to dark.

`setup_theme_effect(is_dark)` registers a Leptos `Effect` that writes `data-theme` on
`<html>` and persists to `localStorage` under key `"latent-theme"` on every change.

`STORAGE_KEY` is the string `"latent-theme"`.

### `latent_ui::ThemeToggle`

The dark/light toggle button. Reads and writes the theme context — no props needed.

```rust
use latent_ui::ThemeToggle;

view! {
    // Anywhere inside an App that called provide_context(is_dark):
    <ThemeToggle />
}
```

Renders a 30×30px bordered button with ☾ / ☀. Styled by `.theme-toggle` in `components.css`.

### `latent_ui::Tag`

A pill-style uppercase tag label.

```rust
use latent_ui::Tag;

view! {
    <Tag label="RUST" />
    <Tag label="LOCAL-FIRST" />
}
```

Styled by `.tag` in `components.css`. Takes any `Into<String>`.

---

## Adding to a project

See the full step-by-step in [`latent-design/docs/bootstrap-new-app.md`](https://github.com/latent-foundation/latent-design/blob/main/docs/bootstrap-new-app.md).
Quick reference:

### 1. Cargo dependency

```toml
# Production — pinned git tag:
latent-ui = { git = "https://github.com/latent-foundation/latent-ui", tag = "v0.1.0" }
```

For local development against a sibling checkout, add (do **not** commit):

```toml
[patch."https://github.com/latent-foundation/latent-ui"]
latent-ui = { path = "../latent-ui" }
```

### 2. latent-design submodule (CSS + fonts + assets)

The crate ships no CSS — styles come from the `latent-design` submodule:

```sh
git submodule add https://github.com/latent-foundation/latent-design vendor/latent-design
```

### 3. Wire `index.html` for Trunk

```html
<!DOCTYPE html>
<html lang="en" data-theme="dark">
  <head>
    <!-- Anti-FOUC: set theme from localStorage before WASM loads -->
    <script>
      (function () {
        var saved = localStorage.getItem("latent-theme");
        var theme = saved || (window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark");
        document.documentElement.setAttribute("data-theme", theme);
      })();
    </script>

    <!-- Design system CSS cascade — order is mandatory -->
    <link data-trunk rel="css"      href="vendor/latent-design/tokens.css" />
    <link data-trunk rel="css"      href="vendor/latent-design/components.css" />
    <link data-trunk rel="css"      href="style/app.css" />

    <!-- Static assets from the design system -->
    <link data-trunk rel="copy-dir" href="vendor/latent-design/fonts" />
    <link data-trunk rel="copy-dir" href="vendor/latent-design/assets" />
  </head>
  <body></body>
</html>
```

### 4. Bootstrap in `src/app.rs`

```rust
use latent_ui::theme::{initial_theme, setup_theme_effect};
use latent_ui::ThemeToggle;

#[component]
pub fn App() -> impl IntoView {
    let is_dark = RwSignal::new(initial_theme());
    provide_context(is_dark);
    setup_theme_effect(is_dark);

    view! {
        <Router>
            // your layout — <ThemeToggle /> works anywhere below this point
        </Router>
    }
}
```

### 5. CI

```yaml
- uses: actions/checkout@v4
  with:
    submodules: recursive   # required — populates vendor/latent-design
```

---

## What's coming

These components are currently app-specific but will graduate into this crate when a
second consumer reveals the real API shape. Don't move them prematurely.

- `SiteHeader(nav: Vec<NavItem>)` — sticky header with logo mark, nav links, `ThemeToggle`
- `SiteFooter(copyright: String, links: Vec<(label, href)>)` — footer shell
- `ProjectRow(mark, name, status, description, tags, year, href)` — project archive row
