pub mod api;

use anyhow::Result;
use axum::{
    response::Html,
    routing::get,
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;

use api::{DashboardState, DashboardStateInner};

/// Start the dashboard HTTP server bound to 127.0.0.1 (never the LAN).
pub async fn start_dashboard(inner: DashboardStateInner, port: u16) -> Result<u16> {
    let state: DashboardState = Arc::new(inner);

    let app = Router::new()
        .route("/", get(index_page))
        .route("/api/status", get(api::status))
        .route("/api/sites", get(api::sites))
        .route("/api/peers", get(api::peers))
        .route("/api/doctor", get(api::doctor))
        .with_state(state);

    // Try preferred port, fall back to next free port nearby
    let port = if crate::utils::network::is_port_available(port) {
        port
    } else {
        crate::utils::network::find_available_port(port + 1).unwrap_or(port)
    };

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = TcpListener::bind(addr).await?;
    info!("Dashboard listening on http://{}", addr);

    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    Ok(port)
}

async fn index_page() -> Html<&'static str> {
    Html(INDEX_HTML)
}

const INDEX_HTML: &str = include_str!("dashboard.html");
