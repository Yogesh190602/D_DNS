use axum::{extract::State, Json};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::mdns::discover::DiscoveredPeer;
use crate::server::static_files::SiteRoutes;
use crate::sync::replicator::MirrorRegistry;

pub struct DashboardStateInner {
    pub node_id: String,
    pub role: String,
    pub site_routes: SiteRoutes,
    pub mirrors: MirrorRegistry,
    pub peers: Arc<Mutex<HashMap<String, DiscoveredPeer>>>,
    pub http_port: u16,
    pub lan_ip: String,
    pub owned_site: Option<String>,
}

pub type DashboardState = Arc<DashboardStateInner>;

#[derive(Serialize)]
pub struct StatusResponse {
    pub node_id: String,
    pub node_id_short: String,
    pub role: String,
    pub http_port: u16,
    pub lan_ip: String,
    pub owned_site: Option<String>,
    pub mirrored_count: usize,
    pub peers_count: usize,
    pub peerhost_version: String,
}

pub async fn status(State(state): State<DashboardState>) -> Json<StatusResponse> {
    let mirrored_count = state.mirrors.lock().map(|m| m.len()).unwrap_or(0);
    let peers_count = state.peers.lock().map(|m| m.len()).unwrap_or(0);
    Json(StatusResponse {
        node_id: state.node_id.clone(),
        node_id_short: state.node_id[..8.min(state.node_id.len())].to_string(),
        role: state.role.clone(),
        http_port: state.http_port,
        lan_ip: state.lan_ip.clone(),
        owned_site: state.owned_site.clone(),
        mirrored_count,
        peers_count,
        peerhost_version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

#[derive(Serialize)]
pub struct SiteEntry {
    pub name: String,
    pub kind: String, // "owned" | "mirror"
    pub publisher_node_id: String,
    pub version: u64,
    pub total_size: u64,
    pub total_size_human: String,
    pub file_count: usize,
    pub local_url: String,
    pub last_sync_secs_ago: Option<u64>,
    pub last_error: Option<String>,
}

pub async fn sites(State(state): State<DashboardState>) -> Json<Vec<SiteEntry>> {
    let mut out = Vec::new();
    let mirrors = state.mirrors.lock().map(|m| m.clone()).unwrap_or_default();
    let routes = state
        .site_routes
        .lock()
        .map(|r| r.clone())
        .unwrap_or_default();

    for (name, route) in routes.iter() {
        let kind = if Some(name) == state.owned_site.as_ref() {
            "owned"
        } else {
            "mirror"
        };
        let (total_size, file_count, last_sync, last_error) = match mirrors.get(name) {
            Some(m) => (
                m.total_size,
                m.file_count,
                m.last_sync.map(|t| t.elapsed().as_secs()),
                m.last_error.clone(),
            ),
            None => {
                // Owned site: compute on demand
                let total = compute_dir_size(&route.directory);
                (total, count_dir_files(&route.directory), None, None)
            }
        };
        out.push(SiteEntry {
            name: name.clone(),
            kind: kind.to_string(),
            publisher_node_id: route.publisher_node_id.clone(),
            version: route.version,
            total_size,
            total_size_human: crate::server::human_size(total_size),
            file_count,
            local_url: format!("http://{}.local:{}", name, state.http_port),
            last_sync_secs_ago: last_sync,
            last_error,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Json(out)
}

#[derive(Serialize)]
pub struct PeerEntry {
    pub site_name: String,
    pub node_id: String,
    pub node_id_short: String,
    pub ip: String,
    pub port: u16,
    pub role: String,
    pub last_seen_secs_ago: u64,
}

pub async fn peers(State(state): State<DashboardState>) -> Json<Vec<PeerEntry>> {
    let mut out = Vec::new();
    if let Ok(map) = state.peers.lock() {
        for p in map.values() {
            out.push(PeerEntry {
                site_name: p.site_name.clone(),
                node_id: p.node_id.clone(),
                node_id_short: p.node_id[..8.min(p.node_id.len())].to_string(),
                ip: p.ip.clone(),
                port: p.port,
                role: p.role.clone(),
                last_seen_secs_ago: p.last_seen.elapsed().as_secs(),
            });
        }
    }
    out.sort_by(|a, b| a.site_name.cmp(&b.site_name));
    Json(out)
}

#[derive(Serialize)]
pub struct DoctorReport {
    pub lan_ip: String,
    pub hostname: String,
    pub http_port_available: bool,
    pub mdns_port_available: bool,
    pub data_dir: String,
    pub peerhost_version: String,
}

pub async fn doctor(State(state): State<DashboardState>) -> Json<DoctorReport> {
    let lan_ip = crate::utils::network::get_lan_ip()
        .map(|i| i.to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let data_dir = crate::db::data_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    Json(DoctorReport {
        lan_ip,
        hostname: crate::utils::network::get_hostname(),
        http_port_available: crate::utils::network::is_port_available(state.http_port),
        mdns_port_available: crate::utils::network::is_port_available(5353),
        data_dir,
        peerhost_version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

fn compute_dir_size(dir: &std::path::Path) -> u64 {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

fn count_dir_files(dir: &std::path::Path) -> usize {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .count()
}
