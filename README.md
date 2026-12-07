![Laravel Rust Favicon](banners/laravel-rust-favicon.png)

# Laravel Rust Favicon

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-favicon?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-favicon/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-favicon/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-favicon/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-favicon?style=flat-square)](LICENSE.md)

Favicon set for [Laravel for Rust](https://laravel.com/rust): `/favicon.ico` and `/browserconfig.xml` routes, plus the icon, Apple touch and `msapplication` `<head>` tags. Icons live in `resources/favicon/` and go through the Vite build, so every URL comes from the Vite manifest.

Rust port of [jeffersongoncalves/laravel-favicon](https://github.com/jeffersongoncalves/laravel-favicon). The Blade partial becomes `Favicon::head()`; `/favicon.ico` answers 404 when the icon isn't built.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-favicon = { git = "https://github.com/jeffersongoncalves/laravel-rust-favicon" }
```

```rust
providers.add(laravel_rust_favicon::FaviconServiceProvider);
```

| Env | Default | |
|---|---|---|
| `FAVICON_ENABLED` | `true` | Registers the routes |
| `FAVICON_FAVICON` | `resources/favicon/favicon.ico` | Vite source; empty = no `/favicon.ico` route |
| `FAVICON_BROWSERCONFIG_URL` | `/browserconfig.xml` | |
| `FAVICON_TILE_COLOR` | `#ffffff` | |

The build is read from `public/build/manifest.json` (`build_path` / `build_url` in `FaviconConfig`).

Expected files in `resources/favicon/` (any favicon generator's standard set): `favicon.ico`, `favicon-16x16.png`, `favicon-32x32.png`, `favicon-96x96.png`, `android-icon-192x192.png`, `apple-icon-{57,60,72,76,114,120,144,152,180}x….png`, `ms-icon-{70,144,150,310}x….png`. Add them to Vite's build input (e.g. `import.meta.glob('../favicon/**')`).

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_favicon::Favicon;

async fn layout(favicon: Inject<Favicon>) -> String {
    format!("<head>\n{}</head>", favicon.head())
}
```

| Call | |
|---|---|
| `head()` | All tags, escaped |
| `icon_head_links()`, `apple_head_links()`, `ms_application_meta()` | The tags as data |
| `browserconfig_xml()` | |
| `asset(source)`, `content(source)` | Like `Vite::asset` / `Vite::content` |
| `browserconfig`, `favicon_ico` | The route handlers, to mount yourself with `FAVICON_ENABLED=false` |

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
