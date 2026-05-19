use anyhow::{Context, Result};
use std::net::{IpAddr, SocketAddr, TcpListener};

/// Get the machine's LAN IP address (non-loopback, prefer private ranges)
pub fn get_lan_ip() -> Result<IpAddr> {
    let ip = local_ip_address::local_ip().context("Failed to detect LAN IP address")?;
    Ok(ip)
}

/// Check if a port is available for binding
pub fn is_port_available(port: u16) -> bool {
    TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).is_ok()
}

/// Find the next available port starting from the given port
pub fn find_available_port(starting_port: u16) -> Option<u16> {
    (starting_port..=starting_port.saturating_add(100)).find(|&port| is_port_available(port))
}

/// Get the hostname of this machine
pub fn get_hostname() -> String {
    hostname::get()
        .ok()
        .and_then(|h| h.into_string().ok())
        .unwrap_or_else(|| "peerhost-node".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_lan_ip() {
        // Should return a non-loopback address
        if let Ok(ip) = get_lan_ip() {
            assert!(!ip.is_loopback());
        }
    }

    #[test]
    fn test_find_available_port() {
        let port = find_available_port(19000);
        assert!(port.is_some());
    }
}
