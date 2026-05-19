use super::discover::{PeerMap, DiscoveredPeer};

/// Resolve a site name to the IP(s) of nodes hosting it
pub fn resolve_site(peers: &PeerMap, site_name: &str) -> Vec<DiscoveredPeer> {
    let map = match peers.lock() {
        Ok(m) => m,
        Err(_) => return vec![],
    };

    map.values()
        .filter(|p| p.site_name == site_name)
        .cloned()
        .collect()
}
