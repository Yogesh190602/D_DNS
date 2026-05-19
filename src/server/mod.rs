pub mod middleware;
pub mod static_files;
pub mod tls;

use anyhow::Result;
use axum::Router;
use std::net::SocketAddr;
use tokio::net::TcpListener;

use crate::utils::network;
use static_files::{ServerState, SiteRoutes};

/// Bind a TCP listener on the requested port (or fall back to a free port nearby).
pub async fn bind_with_fallback(preferred: u16) -> Result<(TcpListener, u16)> {
    let port = if network::is_port_available(preferred) {
        preferred
    } else {
        let fallback = network::find_available_port(preferred + 1)
            .ok_or_else(|| anyhow::anyhow!("No available ports found near {}", preferred))?;
        tracing::warn!(
            "Port {} is in use, using port {} instead",
            preferred,
            fallback
        );
        fallback
    };
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr).await?;
    Ok((listener, port))
}

/// Build the unified router: static files + /__peerhost/* replication API.
pub fn build_router(routes: SiteRoutes, default_site: Option<String>) -> Router {
    let state = ServerState {
        routes,
        default_site,
    };
    let peerhost = crate::sync::protocol::peerhost_router(state.clone());
    let static_router = static_files::create_router(state);
    Router::new().merge(peerhost).merge(static_router)
}

pub fn human_size(total: u64) -> String {
    if total < 1024 {
        format!("{} B", total)
    } else if total < 1024 * 1024 {
        format!("{:.1} KB", total as f64 / 1024.0)
    } else if total < 1024 * 1024 * 1024 {
        format!("{:.1} MB", total as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.1} GB", total as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}
