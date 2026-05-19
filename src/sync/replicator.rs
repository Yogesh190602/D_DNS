use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tracing::{debug, info, warn};

use crate::mdns::discover::DiscoveredPeer;
use crate::server::static_files::{SiteRoute, SiteRoutes};
use crate::storage::{Manifest, ManifestDiff};

/// State of a single mirrored site on this node.
#[derive(Debug, Clone)]
pub struct MirroredSite {
    pub site_name: String,
    pub publisher_node_id: String,
    pub publisher_endpoint: String,
    pub local_dir: PathBuf,
    pub version: u64,
    pub total_size: u64,
    pub file_count: usize,
    pub last_sync: Option<Instant>,
    pub last_error: Option<String>,
}

pub type MirrorRegistry = Arc<Mutex<HashMap<String, MirroredSite>>>;

/// Start a background loop that watches discovered peers and replicates from publishers.
pub fn start_mirror_loop(
    peers: Arc<Mutex<HashMap<String, DiscoveredPeer>>>,
    site_routes: SiteRoutes,
    storage_limit_bytes: u64,
    my_node_id: String,
) -> MirrorRegistry {
    let registry: MirrorRegistry = Arc::new(Mutex::new(HashMap::new()));
    let reg_clone = registry.clone();

    tokio::spawn(async move {
        let client = match reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(30))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                warn!("Failed to build HTTP client: {}", e);
                return;
            }
        };

        loop {
            let snapshot: Vec<DiscoveredPeer> = {
                match peers.lock() {
                    Ok(map) => map
                        .values()
                        .filter(|p| {
                            p.role == "publisher"
                                && !p.ip.is_empty()
                                && p.port > 0
                                && p.node_id != my_node_id
                        })
                        .cloned()
                        .collect(),
                    Err(_) => Vec::new(),
                }
            };

            for peer in snapshot {
                if let Err(e) =
                    sync_one_site(&client, &peer, &reg_clone, &site_routes, storage_limit_bytes)
                        .await
                {
                    debug!(
                        "Sync attempt for {} ({}) failed: {}",
                        peer.site_name, peer.ip, e
                    );
                    if let Ok(mut reg) = reg_clone.lock() {
                        if let Some(site) = reg.get_mut(&peer.site_name) {
                            site.last_error = Some(e.to_string());
                        }
                    }
                }
            }

            tokio::time::sleep(Duration::from_secs(15)).await;
        }
    });

    registry
}

async fn sync_one_site(
    client: &reqwest::Client,
    peer: &DiscoveredPeer,
    registry: &MirrorRegistry,
    site_routes: &SiteRoutes,
    storage_limit: u64,
) -> Result<()> {
    let endpoint = format!("http://{}:{}", peer.ip, peer.port);

    let url = format!("{}/__peerhost/manifest", endpoint);
    let resp = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("GET {}", url))?;
    if !resp.status().is_success() {
        anyhow::bail!("Manifest fetch returned {}", resp.status());
    }
    let manifest: Manifest = resp.json().await.context("Manifest JSON parse")?;

    if !peer.node_id.is_empty() && manifest.publisher_node_id != peer.node_id {
        anyhow::bail!(
            "node_id mismatch: mDNS says {}, manifest says {}",
            peer.node_id,
            manifest.publisher_node_id
        );
    }

    let local_dir = crate::storage::manifest::mirror_site_dir(&manifest.site_name)?;
    let manifest_path = crate::storage::manifest::mirror_manifest_path(&manifest.site_name)?;

    let local = Manifest::load_from(&manifest_path).ok();

    if let Some(ref l) = local {
        if l.publisher_node_id != manifest.publisher_node_id {
            anyhow::bail!(
                "publisher_node_id pinned to {}, refusing replication from {}",
                l.publisher_node_id,
                manifest.publisher_node_id
            );
        }
        if l.version == manifest.version && l.content_hash() == manifest.content_hash() {
            update_registry(registry, &manifest, &local_dir, &endpoint, None);
            register_route(site_routes, &manifest, &local_dir);
            return Ok(());
        }
    }

    if manifest.total_size > storage_limit {
        anyhow::bail!(
            "Site {} is {} bytes — exceeds storage limit {}",
            manifest.site_name,
            manifest.total_size,
            storage_limit
        );
    }

    let diff = ManifestDiff::between(local.as_ref(), &manifest);
    if !diff.to_fetch.is_empty() {
        info!(
            "Mirror: fetching {} files for site '{}' from {}",
            diff.to_fetch.len(),
            manifest.site_name,
            endpoint
        );
    }

    for entry in &diff.to_fetch {
        let url = format!("{}/__peerhost/file/{}", endpoint, entry.path);
        let resp = client
            .get(&url)
            .send()
            .await
            .with_context(|| format!("GET {}", url))?;
        if !resp.status().is_success() {
            warn!("File {} returned {}", entry.path, resp.status());
            continue;
        }
        let bytes = resp.bytes().await?;

        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let got = hex::encode(hasher.finalize());
        if got != entry.sha256 {
            warn!(
                "Hash mismatch for {}: expected {}, got {}",
                entry.path, entry.sha256, got
            );
            continue;
        }

        let target = local_dir.join(&entry.path);
        if let Some(parent) = target.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&target, &bytes).await?;
    }

    for path in &diff.to_remove {
        let target = local_dir.join(path);
        let _ = tokio::fs::remove_file(&target).await;
    }

    manifest.save_to(&manifest_path)?;
    update_registry(registry, &manifest, &local_dir, &endpoint, Some(Instant::now()));
    register_route(site_routes, &manifest, &local_dir);

    Ok(())
}

fn register_route(routes: &SiteRoutes, manifest: &Manifest, local_dir: &std::path::Path) {
    if let Ok(mut r) = routes.lock() {
        r.insert(
            manifest.site_name.clone(),
            SiteRoute {
                directory: local_dir.to_path_buf(),
                publisher_node_id: manifest.publisher_node_id.clone(),
                version: manifest.version,
            },
        );
    }
}

fn update_registry(
    registry: &MirrorRegistry,
    manifest: &Manifest,
    local_dir: &std::path::Path,
    endpoint: &str,
    sync_time: Option<Instant>,
) {
    if let Ok(mut reg) = registry.lock() {
        let entry = reg
            .entry(manifest.site_name.clone())
            .or_insert(MirroredSite {
                site_name: manifest.site_name.clone(),
                publisher_node_id: manifest.publisher_node_id.clone(),
                publisher_endpoint: endpoint.to_string(),
                local_dir: local_dir.to_path_buf(),
                version: manifest.version,
                total_size: manifest.total_size,
                file_count: manifest.files.len(),
                last_sync: None,
                last_error: None,
            });
        entry.version = manifest.version;
        entry.total_size = manifest.total_size;
        entry.file_count = manifest.files.len();
        entry.publisher_endpoint = endpoint.to_string();
        entry.publisher_node_id = manifest.publisher_node_id.clone();
        if let Some(t) = sync_time {
            entry.last_sync = Some(t);
            entry.last_error = None;
        }
    }
}
