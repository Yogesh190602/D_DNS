use anyhow::Result;
use mdns_sd::{ServiceDaemon, ServiceInfo};
use std::collections::HashMap;
use std::net::IpAddr;
use tracing::{info, warn};

const SERVICE_TYPE: &str = "_peerhost._tcp.local.";

/// Register a site via mDNS so other devices can discover it
pub struct MdnsRegistration {
    daemon: ServiceDaemon,
    service_fullname: String,
}

impl MdnsRegistration {
    /// Register a site name on the local network via mDNS
    pub fn register(
        site_name: &str,
        port: u16,
        node_id: &str,
        role: &str,
        lan_ip: IpAddr,
    ) -> Result<Self> {
        let daemon = ServiceDaemon::new()?;

        let mut properties = HashMap::new();
        properties.insert("port".to_string(), port.to_string());
        properties.insert("node_id".to_string(), node_id.to_string());
        properties.insert("role".to_string(), role.to_string());
        properties.insert("version".to_string(), "1".to_string());

        let host = format!("{}.local.", site_name);
        let service_fullname = format!("{}.{}", site_name, SERVICE_TYPE);

        let service_info = ServiceInfo::new(
            SERVICE_TYPE,
            site_name,
            &host,
            lan_ip,
            port,
            Some(properties),
        )?;

        match daemon.register(service_info) {
            Ok(_) => {
                info!("mDNS: registered {}.local on {}", site_name, lan_ip);
            }
            Err(e) => {
                warn!(
                    "mDNS registration failed: {}. Site will be available via IP only.",
                    e
                );
            }
        }

        Ok(Self {
            daemon,
            service_fullname,
        })
    }

    /// Unregister the service cleanly
    pub fn unregister(&self) {
        if let Err(e) = self.daemon.unregister(&self.service_fullname) {
            warn!("mDNS unregister failed: {}", e);
        } else {
            info!("mDNS: unregistered {}", self.service_fullname);
        }
    }
}

impl Drop for MdnsRegistration {
    fn drop(&mut self) {
        self.unregister();
    }
}
