//! Favicon set for Laravel for Rust: `/favicon.ico` and `/browserconfig.xml` routes, plus the
//! icon, Apple touch and `msapplication` `<head>` tags. Icons live in `resources/favicon/` and go
//! through the Vite build, so URLs come from the Vite manifest.

use std::path::PathBuf;

use laravel::config::{Config, Env};
use laravel::container::{Inject, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::http::{IntoResponse, Response};
use serde_json::Value;

const APPLE_SIZES: [&str; 9] = [
    "57x57", "60x60", "72x72", "76x76", "114x114", "120x120", "144x144", "152x152", "180x180",
];
const ICON_SIZES: [(&str, &str); 4] = [
    ("192x192", "android-icon-192x192.png"),
    ("32x32", "favicon-32x32.png"),
    ("96x96", "favicon-96x96.png"),
    ("16x16", "favicon-16x16.png"),
];

/// Package config, read from `FAVICON_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaviconConfig {
    /// Registers the routes, `FAVICON_ENABLED`, default true.
    pub enabled: bool,
    /// Vite source of `/favicon.ico`, `FAVICON_FAVICON`, default `resources/favicon/favicon.ico`.
    /// Empty = no `/favicon.ico` route.
    pub favicon: String,
    /// `FAVICON_BROWSERCONFIG_URL`, default `/browserconfig.xml`.
    pub browserconfig_url: String,
    /// `FAVICON_TILE_COLOR`, default `#ffffff`.
    pub tile_color: String,
    /// Vite build directory on disk, default `public/build`.
    pub build_path: PathBuf,
    /// Public URL of the build directory, default `/build`.
    pub build_url: String,
}

impl Default for FaviconConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            favicon: "resources/favicon/favicon.ico".into(),
            browserconfig_url: "/browserconfig.xml".into(),
            tile_color: "#ffffff".into(),
            build_path: PathBuf::from("public/build"),
            build_url: "/build".into(),
        }
    }
}

/// A `<link>` tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub rel: &'static str,
    pub kind: Option<&'static str>,
    pub sizes: &'static str,
    pub href: String,
}

/// A `<meta>` tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta {
    pub name: &'static str,
    pub content: String,
}

/// HTML/XML attribute escaping.
fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// The favicon set.
#[derive(Debug, Clone, Default)]
pub struct Favicon {
    config: FaviconConfig,
}

impl Favicon {
    #[must_use]
    pub fn new(config: FaviconConfig) -> Self {
        Self { config }
    }

    #[must_use]
    pub const fn config(&self) -> &FaviconConfig {
        &self.config
    }

    /// The built file of a Vite source (`resources/favicon/x.png` → `assets/x-abc123.png`), or
    /// the source itself when it isn't in the manifest.
    fn built(&self, source: &str) -> String {
        std::fs::read(self.config.build_path.join("manifest.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|manifest| manifest[source]["file"].as_str().map(str::to_owned))
            .unwrap_or_else(|| source.to_owned())
    }

    /// Public URL of a Vite source, like `Vite::asset`.
    #[must_use]
    pub fn asset(&self, source: &str) -> String {
        format!(
            "{}/{}",
            self.config.build_url.trim_end_matches('/'),
            self.built(source)
        )
    }

    /// Bytes of a built Vite source, like `Vite::content`.
    #[must_use]
    pub fn content(&self, source: &str) -> Option<Vec<u8>> {
        std::fs::read(self.config.build_path.join(self.built(source))).ok()
    }

    fn icon(&self, file: &str) -> String {
        self.asset(&format!("resources/favicon/{file}"))
    }

    #[must_use]
    pub fn icon_head_links(&self) -> Vec<Link> {
        ICON_SIZES
            .iter()
            .map(|(sizes, file)| Link {
                rel: "icon",
                kind: Some("image/png"),
                sizes,
                href: self.icon(file),
            })
            .collect()
    }

    #[must_use]
    pub fn apple_head_links(&self) -> Vec<Link> {
        APPLE_SIZES
            .iter()
            .map(|sizes| Link {
                rel: "apple-touch-icon",
                kind: None,
                sizes,
                href: self.icon(&format!("apple-icon-{sizes}.png")),
            })
            .collect()
    }

    #[must_use]
    pub fn ms_application_meta(&self) -> Vec<Meta> {
        vec![
            Meta {
                name: "msapplication-TileColor",
                content: self.config.tile_color.clone(),
            },
            Meta {
                name: "msapplication-TileImage",
                content: self.icon("ms-icon-144x144.png"),
            },
        ]
    }

    /// Every `<head>` tag, escaped; drop it into a layout.
    #[must_use]
    pub fn head(&self) -> String {
        let mut html = String::new();
        for link in self
            .icon_head_links()
            .into_iter()
            .chain(self.apple_head_links())
        {
            let kind = link
                .kind
                .map(|kind| format!(" type=\"{kind}\""))
                .unwrap_or_default();
            html.push_str(&format!(
                "<link rel=\"{}\"{kind} sizes=\"{}\" href=\"{}\">\n",
                link.rel,
                link.sizes,
                esc(&link.href)
            ));
        }
        for meta in self.ms_application_meta() {
            html.push_str(&format!(
                "<meta name=\"{}\" content=\"{}\">\n",
                meta.name,
                esc(&meta.content)
            ));
        }
        html.push_str(&format!(
            "<meta name=\"msapplication-config\" content=\"{}\">\n",
            esc(&self.config.browserconfig_url)
        ));
        html
    }

    /// The `browserconfig.xml` document.
    #[must_use]
    pub fn browserconfig_xml(&self) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>
<browserconfig>
    <msapplication>
        <tile>
            <square70x70logo src=\"{}\"/>
            <square150x150logo src=\"{}\"/>
            <square310x310logo src=\"{}\"/>
            <TileColor>{}</TileColor>
        </tile>
    </msapplication>
</browserconfig>",
            esc(&self.icon("ms-icon-70x70.png")),
            esc(&self.icon("ms-icon-150x150.png")),
            esc(&self.icon("ms-icon-310x310.png")),
            esc(&self.config.tile_color),
        )
    }
}

/// `GET /browserconfig.xml`.
pub async fn browserconfig(favicon: Inject<Favicon>) -> Response {
    favicon
        .browserconfig_xml()
        .with_headers([("content-type", "application/xml")])
}

/// `GET /favicon.ico`: the built icon, 404 when it isn't built.
pub async fn favicon_ico(favicon: Inject<Favicon>) -> laravel::Result<Response> {
    let bytes = favicon
        .content(&favicon.config().favicon)
        .ok_or_else(|| laravel::abort(404))?;
    Ok(bytes.with_headers([("content-type", "image/x-icon")]))
}

/// Reads `FAVICON_*`, registers [`Favicon`] and, when enabled, its two routes.
pub struct FaviconServiceProvider;

impl ServiceProvider for FaviconServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = FaviconConfig::default();
        let filled = |key: &str| env.get::<String>(key).filter(|v| !v.is_empty());
        config.set(FaviconConfig {
            enabled: env.get("FAVICON_ENABLED").unwrap_or(true),
            favicon: env
                .get("FAVICON_FAVICON")
                .unwrap_or(defaults.favicon.clone()),
            browserconfig_url: filled("FAVICON_BROWSERCONFIG_URL")
                .unwrap_or(defaults.browserconfig_url.clone()),
            tile_color: filled("FAVICON_TILE_COLOR").unwrap_or(defaults.tile_color.clone()),
            ..defaults
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<FaviconConfig>().clone();
        let (enabled, with_ico) = (config.enabled, !config.favicon.is_empty());
        app.instance(Favicon::new(config));
        if enabled {
            app.routing().routes(move |route| {
                route.get("/browserconfig.xml", browserconfig);
                if with_ico {
                    route.get("/favicon.ico", favicon_ico);
                }
            });
        }
    }
}
