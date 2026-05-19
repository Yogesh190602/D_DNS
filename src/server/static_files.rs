use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Response},
    Router,
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tower_http::compression::CompressionLayer;
use tower_http::cors::CorsLayer;

use crate::utils::mime::guess_mime_type;

/// Routes for a site: which directory to serve from, the publisher's identity, version.
#[derive(Debug, Clone)]
pub struct SiteRoute {
    pub directory: PathBuf,
    pub publisher_node_id: String,
    pub version: u64,
}

pub type SiteRoutes = Arc<Mutex<std::collections::HashMap<String, SiteRoute>>>;

#[derive(Clone)]
pub struct ServerState {
    pub routes: SiteRoutes,
    pub default_site: Option<String>,
}

/// Create the static file serving router with Host-header-based multi-site routing.
pub fn create_router(state: ServerState) -> Router {
    Router::new()
        .fallback(serve_handler)
        .layer(CompressionLayer::new())
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn serve_handler(State(state): State<ServerState>, req: Request) -> Response {
    let host_header = req
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");

    let site_name = pick_site(host_header, &state);

    let route = {
        let routes = match state.routes.lock() {
            Ok(r) => r,
            Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Lock poisoned").into_response(),
        };
        match site_name.as_ref().and_then(|n| routes.get(n)).cloned() {
            Some(r) => r,
            None => return no_site_page(&routes).into_response(),
        }
    };

    let path = req.uri().path().to_string();
    let if_none_match = req
        .headers()
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    serve_file(&route.directory, &path, if_none_match.as_deref())
}

fn pick_site(host_header: &str, state: &ServerState) -> Option<String> {
    let host = host_header.split(':').next().unwrap_or("");
    let routes = state.routes.lock().ok()?;

    // Try full host
    if routes.contains_key(host) {
        return Some(host.to_string());
    }
    // Strip .local suffix
    let stripped = host.strip_suffix(".local").unwrap_or(host);
    if routes.contains_key(stripped) {
        return Some(stripped.to_string());
    }
    // Fall back to default site (the publisher's own site when accessed by IP)
    if let Some(d) = &state.default_site {
        if routes.contains_key(d) {
            return Some(d.clone());
        }
    }
    // If only one site, use it
    if routes.len() == 1 {
        return routes.keys().next().cloned();
    }
    None
}

fn serve_file(directory: &PathBuf, path: &str, if_none_match: Option<&str>) -> Response {
    if path.contains("..") {
        return (StatusCode::FORBIDDEN, "Forbidden").into_response();
    }

    let relative = path.trim_start_matches('/');

    let candidates = if relative.is_empty() || relative.ends_with('/') {
        vec![directory.join(relative).join("index.html")]
    } else {
        vec![
            directory.join(relative),
            directory.join(relative).join("index.html"),
        ]
    };

    for file_path in candidates {
        if let Ok(canonical) = file_path.canonicalize() {
            if let Ok(base) = directory.canonicalize() {
                if !canonical.starts_with(&base) {
                    return (StatusCode::FORBIDDEN, "Forbidden").into_response();
                }
            }
        }
        if file_path.is_file() {
            return serve_single_file(&file_path, if_none_match);
        }
    }

    not_found_page().into_response()
}

fn serve_single_file(path: &PathBuf, if_none_match: Option<&str>) -> Response {
    let mime = guess_mime_type(path);

    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, "Read error").into_response(),
    };

    let metadata = std::fs::metadata(path).ok();
    let etag = metadata.as_ref().map(|m| {
        let modified = m
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("\"{}{}\"", m.len(), modified)
    });

    if let Some(ref etag_val) = etag {
        if let Some(inm) = if_none_match {
            if inm == etag_val {
                return StatusCode::NOT_MODIFIED.into_response();
            }
        }
    }

    // Cache HTML always-revalidate, other assets get a longer cache
    let cache_control = if mime.starts_with("text/html") {
        "no-cache"
    } else {
        "public, max-age=3600"
    };

    let mut response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, cache_control)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::X_FRAME_OPTIONS, "SAMEORIGIN");

    if let Some(etag_val) = etag {
        response = response.header(header::ETAG, etag_val);
    }

    response.body(Body::from(data)).unwrap().into_response()
}

fn no_site_page(
    routes: &std::collections::HashMap<String, SiteRoute>,
) -> (StatusCode, Html<String>) {
    let mut list = String::new();
    for name in routes.keys() {
        list.push_str(&format!(
            "<li><a href=\"http://{}.local\">{}.local</a></li>",
            name, name
        ));
    }
    let body = format!(
        r#"<!DOCTYPE html>
<html><head><title>PeerHost — No site here</title>
<style>body{{font-family:system-ui,sans-serif;display:flex;justify-content:center;align-items:center;min-height:100vh;margin:0;background:#f8f9fa;color:#333}}
.box{{text-align:center;padding:2rem;max-width:36rem}}
h1{{color:#6c757d}}a{{color:#2563eb;text-decoration:none}}a:hover{{text-decoration:underline}}
ul{{text-align:left;margin-top:1.5rem}}</style></head>
<body><div class="box">
<h1>No site at this name</h1>
<p>PeerHost is running on this device, but no site matched the requested name.</p>
{}
<p style="margin-top:2rem;font-size:.85rem;color:#adb5bd">Served by PeerHost</p>
</div></body></html>"#,
        if list.is_empty() {
            "<p>No sites are currently being served.</p>".to_string()
        } else {
            format!("<p>Try one of these instead:</p><ul>{}</ul>", list)
        }
    );
    (StatusCode::NOT_FOUND, Html(body))
}

fn not_found_page() -> (StatusCode, Html<&'static str>) {
    (
        StatusCode::NOT_FOUND,
        Html(
            r#"<!DOCTYPE html>
<html><head><title>404 — Not Found</title>
<style>body{font-family:system-ui,sans-serif;display:flex;justify-content:center;align-items:center;min-height:100vh;margin:0;background:#f8f9fa;color:#333}
.container{text-align:center;padding:2rem}h1{font-size:4rem;margin:0;color:#6c757d}
p{font-size:1.2rem;color:#6c757d}a{color:#2563eb;text-decoration:none}
a:hover{text-decoration:underline}</style></head>
<body><div class="container"><h1>404</h1><p>Page not found</p>
<a href="/">Go home</a>
<p style="margin-top:2rem;font-size:.8rem;color:#adb5bd">Served by PeerHost</p>
</div></body></html>"#,
        ),
    )
}
