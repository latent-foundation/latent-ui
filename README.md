# latent-ui

Shared Leptos UI components and theme machinery for the `latent.` ecosystem. This crate is the production translation of the [latent-design](https://github.com/latent-foundation/latent-design) brand canon into idiomatic Leptos/Rust.

**CSS lives in `latent-design`.** This crate provides behavior — the theme signal, the toggle button, reusable components. Styling is consumed separately via the `latent-design` git submodule and Trunk.

---

## What's in the crate

### `latent_ui::theme`

Theme signal wiring for dark/light mode. Every latent. app uses this.

```rust
use latent_ui::theme::{initial_theme, setup_theme_effect};

// In your App root component:
let is_dark = RwSignal::new(initial_theme()); // reads data-theme set by the FOUC script
provide_context(is_dark);                      // makes it available to all descendants
setup_theme_effect(is_dark);                   // keeps DOM + localStorage in sync
```

`initial_theme()` reads `<html data-theme="...">` set by the anti-FOUC inline script (see index.html wiring below). Returns `true` for dark, `false` for light, defaults to dark.

`setup_theme_effect(is_dark)` registers a Leptos `Effect` that writes `data-theme` on `<html>` and persists to `localStorage` under the key `"latent-theme"` on every change.

### `latent_ui::ThemeToggle`

The dark/light toggle button. Reads and writes the theme context — no props needed.

```rust
use latent_ui::ThemeToggle;

view! {
    // Anywhere inside an App that has called provide_context(is_dark):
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

### 1. Add the Cargo dependency

```toml
# Cargo.toml

# For local development (both repos cloned as siblings):
latent-ui = { path = "../latent-ui" }

# For production (after tagging a release):
# latent-ui = { git = "https://github.com/latent-foundation/latent-ui", tag = "v0.1.0" }
```

To override a git dep with a local path during development (without touching Cargo.toml):

```toml
# In your app's Cargo.toml, below [dependencies]:
[patch."https://github.com/latent-foundation/latent-ui"]
latent-ui = { path = "../latent-ui" }
```

### 2. Add the `latent-design` submodule (CSS + fonts + assets)

The crate has no CSS bundled in it — styles come from the `latent-design` submodule:

```bash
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

    <!-- Design system CSS cascade (order matters) -->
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
            // your layout...
        </Router>
    }
}
```

### 5. CI — enable submodule checkout

```yaml
# .github/workflows/ci.yml
- uses: actions/checkout@v4
  with:
    submodules: recursive
```

---

## What's coming (graduation path)

The following components are currently site-specific but will graduate into this crate as `ido` and `logos` reveal shared patterns. When that happens the API will be generic (nav items as props, etc.):

- `SiteHeader(nav: Vec<NavItem>)` — sticky header with logo mark, nav links, `ThemeToggle`
- `SiteFooter(copyright: String, links: Vec<(label, href)>)` — footer with metadata line and external links
- `ProjectRow(mark, name, status, description, tags, year, href)` — the list row used in project archives

---

## Architecture relationship

```
latent-design (git repo, brand canon)
  tokens.css · components.css · fonts/ · assets/ · ui_kits/

latent-ui (this crate, behavior layer)
  theme.rs → initial_theme(), setup_theme_effect()
  components/theme_toggle.rs → ThemeToggle
  components/tag.rs          → Tag

consuming app (latent.foundation, ido, logos)
  vendor/latent-design  ← git submodule (CSS + fonts + assets for Trunk)
  latent-ui             ← Cargo dep (Rust components + theme)
  style/app.css         ← app-specific page/layout styles
```

CSS always loads in this order: `tokens.css` → `components.css` → `app.css`. The crate never bundles or embeds CSS — that separation keeps Trunk's asset pipeline in full control.
