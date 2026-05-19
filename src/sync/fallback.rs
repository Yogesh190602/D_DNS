use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tracing::{info, warn};

use crate::mdns::discover::DiscoveredPeer;
use crate::mdns::register::MdnsRegistration;
use crate::sync::replicator::MirrorRegistry;

/// Per-site fallback state on this node.
struct ActiveFallback {
    _registration: MdnsRegistration,
    started_at: Instant,
}

/// Threshold for declaring a publisher offline.
const PUBLISHER_TIMEOUT: Duration = Duration::from_secs(10);

/// Start the failover election loop. Returns nothing — runs forever in the background.
///
/// The loop scans known peers + mirrored sites. For each site we mirror:
///   - If a publisher for that site is present and fresh, we yield (un-register any fallback).
///   - If the publisher has been silent for PUBLISHER_TIMEOUT, run an election:
///     all mirrors of that site are sorted by node_id ascending; the lowest wins.
///     The winner registers themselves as publisher under that site name.
pub fn start_failover_loop(
    my_node_id: String,
    peers: Arc<Mutex<HashMap<String, DiscoveredPeer>>>,
    mirrors: MirrorRegistry,
    http_port: u16,
    lan_ip: std::net::IpAddr,
) {
    tokio::spawn(async move {
        let mut active: HashMap<String, ActiveFallback> = HashMap::new();
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            if let Err(e) =
                tick(&my_node_id, &peers, &mirrors, http_port, lan_ip, &mut active).await
            {
                warn!("failover tick error: {}", e);
            }
        }
    });
}

async fn tick(
    my_node_id: &str,
    peers: &Arc<Mutex<HashMap<String, DiscoveredPeer>>>,
    mirrors: &MirrorRegistry,
    http_port: u16,
    lan_ip: std::net::IpAddr,
    active: &mut HashMap<String, ActiveFallback>,
) -> Result<()> {
    // Snapshot peer state
    let snapshot: Vec<DiscoveredPeer> = peers
        .lock()
        .map(|m| m.values().cloned().collect())
        .unwrap_or_default();

    // For each mirrored site, run election logic
    let sites: Vec<String> = mirrors
        .lock()
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();

    for site in sites {
        let publisher_alive = snapshot
            .iter()
            .filter(|p| p.role == "publisher" && p.site_name == site)
            .any(|p| p.last_seen.elapsed() < PUBLISHER_TIMEOUT);

        let mirror_node_ids: HashSet<String> = snapshot
            .iter()
            .filter(|p| p.role == "mirror" && !p.node_id.is_empty())
            .map(|p| p.node_id.clone())
            .collect();

        if publisher_alive {
            // Publisher returned (or never left) — yield if we're holding fallback.
            if let Some(_old) = active.remove(&site) {
                info!(
                    "Publisher returned for '{}', yielding fallback role",
                    site
                );
                // Drop unregisters mDNS automatically.
            }
            continue;
        }

        // Publisher is silent. Election: lowest node_id among all alive mirrors wins.
        let mut candidates: Vec<String> = mirror_node_ids.into_iter().collect();
        candidates.push(my_node_id.to_string());
        candidates.sort();

        let winner = candidates
            .first()
            .cloned()
            .unwrap_or_else(|| my_node_id.to_string());

        if winner == my_node_id {
            if active.contains_key(&site) {
                continue; // already serving
            }
            info!(
                "Publisher for '{}' is offline; this node ({}) won election — taking over",
                site,
                &my_node_id[..8.min(my_node_id.len())]
            );

            // Re-register mDNS as publisher
            match MdnsRegistration::register(
                &site,
                http_port,
                my_node_id,
                "publisher",
                lan_ip,
            ) {
                Ok(reg) => {
                    active.insert(
                        site.clone(),
                        ActiveFallback {
                            _registration: reg,
                            started_at: Instant::now(),
                        },
                    );
                }
                Err(e) => {
                    warn!("Failed to register fallback mDNS for {}: {}", site, e);
                }
            }
        } else {
            // Another mirror should take over; we yield if we were holding it.
            if active.remove(&site).is_some() {
                info!(
                    "Yielding fallback for '{}' to higher-priority node {}",
                    site,
                    &winner[..8.min(winner.len())]
                );
            }
        }
    }

    // Cleanup: log how long we've been serving as fallback (for observability)
    for (site, fb) in active.iter() {
        let dur = fb.started_at.elapsed();
        if dur.as_secs() % 60 == 0 && dur.as_secs() > 0 {
            info!(
                "Still serving '{}' as fallback ({}s)",
                site,
                dur.as_secs()
            );
        }
    }

    Ok(())
}
