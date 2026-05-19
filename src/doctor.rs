use mdns_sd::ServiceDaemon;
use std::time::Duration;

/// CLI entry point for `peerhost doctor`.
/// Probes network readiness and prints a green/yellow/red report.
pub async fn run_doctor() {
    println!();
    println!("  PeerHost Doctor");
    println!("  {}", "-".repeat(40));

    // 1. LAN IP
    match crate::utils::network::get_lan_ip() {
        Ok(ip) => report_ok("LAN IP", &ip.to_string()),
        Err(e) => report_bad("LAN IP", &e.to_string()),
    }

    // 2. Hostname
    report_ok("Hostname", &crate::utils::network::get_hostname());

    // 3. Port 8080
    let p80 = crate::utils::network::is_port_available(8080);
    if p80 {
        report_ok("Port 8080", "available");
    } else {
        report_warn("Port 8080", "in use (another PeerHost or web server?)");
    }

    // 4. mDNS daemon initialization
    match ServiceDaemon::new() {
        Ok(d) => {
            report_ok("mDNS responder", "started OK");
            let _ = d.shutdown();
        }
        Err(e) => report_bad("mDNS responder", &format!("failed: {}", e)),
    }

    // 5. Data dir
    match crate::db::data_dir() {
        Ok(dir) => report_ok("Data directory", &dir.to_string_lossy()),
        Err(e) => report_bad("Data directory", &e.to_string()),
    }

    // 6. Database
    match crate::db::open_db() {
        Ok(_) => report_ok("SQLite database", "OK"),
        Err(e) => report_bad("SQLite database", &e.to_string()),
    }

    // 7. mDNS quick scan
    println!();
    println!("  Scanning for peers via mDNS (3 seconds)…");
    if let Ok(peers) = crate::mdns::discover::start_discovery() {
        tokio::time::sleep(Duration::from_secs(3)).await;
        if let Ok(map) = peers.lock() {
            if map.is_empty() {
                report_warn("Peer scan", "no peers found (this is normal if this is the only PeerHost node on the WiFi)");
            } else {
                report_ok("Peer scan", &format!("{} peer(s) discovered", map.len()));
            }
        }
    }

    println!();
    println!("  If everything is OK above, run \x1b[1mpeerhost serve <folder>\x1b[0m to publish.");
    println!();
}

fn report_ok(label: &str, detail: &str) {
    println!("  \x1b[32m✓\x1b[0m {:<20} {}", label, detail);
}
fn report_warn(label: &str, detail: &str) {
    println!("  \x1b[33m!\x1b[0m {:<20} {}", label, detail);
}
fn report_bad(label: &str, detail: &str) {
    println!("  \x1b[31m✗\x1b[0m {:<20} {}", label, detail);
}
