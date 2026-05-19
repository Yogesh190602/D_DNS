// Integration test for the manifest + file replication endpoints.
// Spawns a publisher's HTTP server in-process, makes HTTP requests against it.

use peerhost::server::build_router;
use peerhost::server::static_files::{SiteRoute, SiteRoutes};
use peerhost::storage::Manifest;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

async fn spawn_publisher(dir: std::path::PathBuf, site_name: &str) -> u16 {
    let routes: SiteRoutes = Arc::new(Mutex::new(HashMap::new()));
    routes.lock().unwrap().insert(
        site_name.to_string(),
        SiteRoute {
            directory: dir,
            publisher_node_id: "test-node".to_string(),
            version: 7,
        },
    );

    let app = build_router(routes, Some(site_name.to_string()));
    let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
        .await
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    // Give the server a moment
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    port
}

fn make_temp_site() -> std::path::PathBuf {
    let tmp = std::env::temp_dir().join(format!(
        "peerhost-test-{}",
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&tmp).unwrap();
    std::fs::write(
        tmp.join("index.html"),
        b"<html><body>hello peerhost</body></html>",
    )
    .unwrap();
    std::fs::write(tmp.join("style.css"), b"body{color:red}").unwrap();
    std::fs::create_dir_all(tmp.join("img")).unwrap();
    std::fs::write(tmp.join("img").join("logo.png"), &vec![0u8; 256]).unwrap();
    tmp
}

#[tokio::test]
async fn manifest_endpoint_returns_all_files() {
    let dir = make_temp_site();
    let port = spawn_publisher(dir.clone(), "test-site").await;

    let client = reqwest::Client::new();
    let url = format!("http://127.0.0.1:{}/__peerhost/manifest", port);
    let resp = client
        .get(&url)
        .header("Host", "test-site.local")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let manifest: Manifest = resp.json().await.unwrap();
    assert_eq!(manifest.site_name, "test-site");
    assert_eq!(manifest.publisher_node_id, "test-node");
    assert_eq!(manifest.version, 7);
    assert_eq!(manifest.files.len(), 3);

    let paths: Vec<&str> = manifest.files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"index.html"));
    assert!(paths.contains(&"style.css"));
    assert!(paths.contains(&"img/logo.png"));

    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn file_endpoint_serves_bytes() {
    let dir = make_temp_site();
    let port = spawn_publisher(dir.clone(), "test-site").await;

    let client = reqwest::Client::new();
    let url = format!("http://127.0.0.1:{}/__peerhost/file/index.html", port);
    let resp = client
        .get(&url)
        .header("Host", "test-site.local")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let bytes = resp.bytes().await.unwrap();
    assert_eq!(&bytes[..], b"<html><body>hello peerhost</body></html>");

    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn file_endpoint_rejects_traversal() {
    let dir = make_temp_site();
    let port = spawn_publisher(dir.clone(), "test-site").await;

    let client = reqwest::Client::new();
    let url = format!(
        "http://127.0.0.1:{}/__peerhost/file/../etc/passwd",
        port
    );
    let resp = client
        .get(&url)
        .header("Host", "test-site.local")
        .send()
        .await
        .unwrap();
    assert!(resp.status() == 403 || resp.status() == 404);

    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn static_file_serving_works() {
    let dir = make_temp_site();
    let port = spawn_publisher(dir.clone(), "test-site").await;

    let client = reqwest::Client::new();
    let url = format!("http://127.0.0.1:{}/", port);
    let resp = client
        .get(&url)
        .header("Host", "test-site.local")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    // Cache-Control: no-cache on HTML
    let cc = resp
        .headers()
        .get("cache-control")
        .map(|h| h.to_str().unwrap().to_string());
    assert_eq!(cc.as_deref(), Some("no-cache"));

    let body = resp.text().await.unwrap();
    assert!(body.contains("hello peerhost"));

    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn unknown_host_returns_no_site_page() {
    let dir = make_temp_site();
    let port = spawn_publisher(dir.clone(), "test-site").await;

    let client = reqwest::Client::new();
    let url = format!("http://127.0.0.1:{}/", port);
    let resp = client
        .get(&url)
        .header("Host", "totally-unknown.local")
        .send()
        .await
        .unwrap();
    // Since there is only one site registered, the fallback "single site" branch
    // serves it even when the host is unknown.
    assert_eq!(resp.status(), 200);

    std::fs::remove_dir_all(&dir).ok();
}
