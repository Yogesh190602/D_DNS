use axum::{
    body::Body,
    extract::{Path, Request, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::server::static_files::{ServerState, SiteRoute};
use crate::storage::Manifest;

#[derive(Debug, Serialize, Deserialize)]
pub struct NodeInfo {
    pub site_name: String,
    pub publisher_node_id: String,
    pub version: u64,
    pub peerhost_version: String,
}

/// Build the /__peerhost/* routes (manifest + file fetch) for replication.
/// Mounted on the same server as the static-file router.
pub fn peerhost_router(state: ServerState) -> Router {
    Router::new()
        .route("/__peerhost/info", get(get_info))
        .route("/__peerhost/manifest", get(get_manifest))
        .route("/__peerhost/file/*path", get(get_file))
        .with_state(state)
}

fn lookup_site(req: &Request, state: &ServerState) -> Option<(String, SiteRoute)> {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_string();

    let routes = state.routes.lock().ok()?;
    let stripped = host.strip_suffix(".local").unwrap_or(&host);

    if let Some(r) = routes.get(stripped) {
        return Some((stripped.to_string(), r.clone()));
    }
    if let Some(r) = routes.get(&host) {
        return Some((host, r.clone()));
    }
    if let Some(d) = &state.default_site {
        if let Some(r) = routes.get(d) {
            return Some((d.clone(), r.clone()));
        }
    }
    if routes.len() == 1 {
        let (k, v) = routes.iter().next().unwrap();
        return Some((k.clone(), v.clone()));
    }
    None
}

async fn get_info(State(state): State<ServerState>, req: Request) -> Response {
    let (site_name, route) = match lookup_site(&req, &state) {
        Some(s) => s,
        None => return (StatusCode::NOT_FOUND, "No site").into_response(),
    };
    Json(NodeInfo {
        site_name,
        publisher_node_id: route.publisher_node_id,
        version: route.version,
        peerhost_version: env!("CARGO_PKG_VERSION").to_string(),
    })
    .into_response()
}

async fn get_manifest(State(state): State<ServerState>, req: Request) -> Response {
    let (site_name, route) = match lookup_site(&req, &state) {
        Some(s) => s,
        None => return (StatusCode::NOT_FOUND, "No site").into_response(),
    };
    let dir = route.directory.clone();
    let node = route.publisher_node_id.clone();
    let version = route.version;

    let result = tokio::task::spawn_blocking(move || {
        Manifest::from_directory(&site_name, &node, version, &dir)
    })
    .await;

    match result {
        Ok(Ok(m)) => Json(m).into_response(),
        Ok(Err(e)) => {
            tracing::error!("Manifest generation failed: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Manifest error: {}", e),
            )
                .into_response()
        }
        Err(e) => {
            tracing::error!("Manifest task panicked: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Manifest error").into_response()
        }
    }
}

async fn get_file(
    State(state): State<ServerState>,
    Path(rel_path): Path<String>,
    req: Request,
) -> Response {
    let (_site, route) = match lookup_site(&req, &state) {
        Some(s) => s,
        None => return (StatusCode::NOT_FOUND, "No site").into_response(),
    };

    if rel_path.contains("..") {
        return (StatusCode::FORBIDDEN, "Forbidden").into_response();
    }

    let file_path = route.directory.join(&rel_path);

    if let (Ok(canonical), Ok(base)) = (file_path.canonicalize(), route.directory.canonicalize()) {
        if !canonical.starts_with(&base) {
            return (StatusCode::FORBIDDEN, "Forbidden").into_response();
        }
    } else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    }

    match tokio::fs::read(&file_path).await {
        Ok(data) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, "application/octet-stream")
            .body(Body::from(data))
            .unwrap(),
        Err(_) => (StatusCode::NOT_FOUND, "Not found").into_response(),
    }
}
