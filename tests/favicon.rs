use std::path::PathBuf;

use laravel::Application;
use laravel::config::Env;
use laravel::testing::MakesHttpRequests;
use laravel_rust_favicon::{Favicon, FaviconConfig, FaviconServiceProvider};

/// A fake Vite build: manifest + a hashed favicon.
fn build(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("favicon-{name}-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    std::fs::write(
        dir.join("manifest.json"),
        r#"{
            "resources/favicon/favicon.ico": { "file": "assets/favicon-abc.ico" },
            "resources/favicon/ms-icon-70x70.png": { "file": "assets/ms-icon-70x70-def.png" }
        }"#,
    )
    .unwrap();
    std::fs::write(dir.join("assets/favicon-abc.ico"), b"ICO").unwrap();
    dir
}

#[test]
fn resolves_assets_and_renders_tags() {
    let dir = build("tags");
    let favicon = Favicon::new(FaviconConfig {
        build_path: dir.clone(),
        tile_color: "#0a0\"x".into(),
        ..FaviconConfig::default()
    });

    assert_eq!(
        favicon.asset("resources/favicon/favicon.ico"),
        "/build/assets/favicon-abc.ico"
    );
    assert_eq!(
        favicon.asset("resources/favicon/missing.png"),
        "/build/resources/favicon/missing.png"
    );
    assert_eq!(
        favicon.content("resources/favicon/favicon.ico").as_deref(),
        Some(&b"ICO"[..])
    );

    let head = favicon.head();
    assert!(head.contains(
        "<link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"/build/resources/favicon/favicon-32x32.png\">"
    ));
    assert!(head.contains("<link rel=\"apple-touch-icon\" sizes=\"180x180\""));
    assert!(head.contains("<meta name=\"msapplication-TileColor\" content=\"#0a0&quot;x\">"));
    assert!(head.contains("<meta name=\"msapplication-config\" content=\"/browserconfig.xml\">"));
    assert_eq!(head.matches("<link").count(), 13);

    let xml = favicon.browserconfig_xml();
    assert!(xml.contains("<square70x70logo src=\"/build/assets/ms-icon-70x70-def.png\"/>"));
    assert!(xml.contains("<TileColor>#0a0&quot;x</TileColor>"));
    std::fs::remove_dir_all(dir).unwrap();
}

fn app(env: &[(&str, &str)]) -> Application {
    let mut vars = Env::default();
    vars.set(
        env.iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    );
    Application::configure()
        .replace_env(vars)
        .with_providers(|providers| {
            providers.add(FaviconServiceProvider);
        })
        .create()
}

#[tokio::test]
async fn serves_browserconfig_and_answers_404_without_a_build() {
    let app = app(&[("FAVICON_TILE_COLOR", "#123456")]);
    let response = app.get("/browserconfig.xml").await;
    response
        .assert_ok()
        .assert_header("content-type", "application/xml");
    assert!(response.text().contains("<TileColor>#123456</TileColor>"));
    // No public/build in the crate: the icon isn't built.
    app.get("/favicon.ico").await.assert_status(404);
}

#[tokio::test]
async fn routes_can_be_switched_off() {
    let app = app(&[("FAVICON_ENABLED", "false")]);
    app.get("/browserconfig.xml").await.assert_status(404);
    let app = self::app(&[("FAVICON_FAVICON", "")]);
    app.get("/browserconfig.xml").await.assert_ok();
}
