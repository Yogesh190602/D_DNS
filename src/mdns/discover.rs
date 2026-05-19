use anyhow::Result;
use mdns_sd::{ServiceDaemon, ServiceEvent};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tracing::{info, debug};

const SERVICE_TYPE: &str = "_peerhost._tcp.local.";

#[derive(Debug, Clone)]
pub struct DiscoveredPeer {
    pub node_id: String,
    pub ip: String,
    pub port: u16,
    pub role: String,
    pub site_name: String,
    pub last_seen: std::time::Instant,
}

pub type PeerMap = Arc<Mutex<HashMap<String, DiscoveredPeer>>>;

/// Start discovering PeerHost nodes on the LAN
/// Returns a shared map of discovered peers that is updated in the background
pub fn start_discovery() -> Result<PeerMap> {
    let peers: PeerMap = Arc::new(Mutex::new(HashMap::new()));
    let peers_clone = peers.clone();

    let daemon = ServiceDaemon::new()?;
    let receiver = daemon.browse(SERVICE_TYPE)?;

    tokio::spawn(async move {
        loop {
            match receiver.recv() {
                Ok(event) => match event {
                    ServiceEvent::ServiceResolved(info) => {
                        let name = info.get_fullname().to_string();
                        let ip = info
                            .get_addresses()
                            .iter()
                            .next()
                            .map(|a| a.to_string())
                            .unwrap_or_default();
                        let port = info.get_port();

                        let properties = info.get_properties();
                        let node_id = properties
                            .get_property_val_str("node_id")
                            .unwrap_or("")
                            .to_string();
                        let role = properties
                            .get_property_val_str("role")
                            .unwrap_or("publisher")
                            .to_string();
                        let site_name = info.get_fullname()
                            .split('.')
                            .next()
                            .unwrap_or("")
                            .to_string();

                        info!("Discovered peer: {} at {}:{} ({})", site_name, ip, port, role);

                        let peer = DiscoveredPeer {
                            node_id: node_id.clone(),
                            ip,
                            port,
                            role,
                            site_name,
                            last_seen: std::time::Instant::now(),
                        };

                        if let Ok(mut map) = peers_clone.lock() {
                            map.insert(name, peer);
                        }
                    }
                    ServiceEvent::ServiceRemoved(_, fullname) => {
                        debug!("Peer removed: {}", fullname);
                        if let Ok(mut map) = peers_clone.lock() {
                            map.remove(&fullname);
                        }
                    }
                    _ => {}
                },
                Err(_) => break,
            }
        }
    });

    Ok(peers)
}
