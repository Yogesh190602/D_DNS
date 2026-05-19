use peerhost::cli;
use peerhost::config;
use peerhost::db;
use peerhost::gui;
use peerhost::mdns;
use peerhost::server;
use peerhost::sync;
use peerhost::utils;

use anyhow::Result;
use clap::Parser;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tracing::info;

use cli::{Cli, Commands, resolve_site_name};
use config::AppConfig;
use server::static_files::{SiteRoute, SiteRoutes};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,mdns_sd=off")),
        )
        .init();

    let cli = Cli::parse();

    let conn = db::open_db()?;
    let app_config = AppConfig::load(&conn)?;

    match cli.command {
        Commands::Serve {
            directory,
            name,
            port,
            tls,
            tls_port,
            watch: _,
            gui,
            gui_port,
            no_replicate,
        } => {
            let directory = directory.canonicalize().map_err(|_| {
                anyhow::anyhow!("Directory '{}' does not exist", directory.display())
            })?;
            let site_name = resolve_site_name(&name, &directory);

            run_node(NodeRunConfig {
                node_id: app_config.node_id.clone(),
                role_label: "publisher".to_string(),
                owned: Some(OwnedSite { name: site_name, directory }),
                http_port: port,
                tls,
                tls_port,
                gui,
                gui_port,
                replicate: !no_replicate,
                storage_limit: app_config.storage_limit,
            })
            .await?;
        }

        Commands::Join {
            name,
            storage,
            gui,
            gui_port,
        } => {
            let node_name = name.unwrap_or_else(utils::network::get_hostname);
            let storage_bytes = parse_storage_size(&storage).unwrap_or(app_config.storage_limit);
            info!(
                "Joining network as mirror '{}' (storage limit: {})",
                node_name,
                server::human_size(storage_bytes)
            );

            run_node(NodeRunConfig {
                node_id: app_config.node_id.clone(),
                role_label: format!("mirror ({})", node_name),
                owned: None,
                http_port: 8080,
                tls: false,
                tls_port: 8443,
                gui,
                gui_port,
                replicate: true,
                storage_limit: storage_bytes,
            })
            .await?;
        }

        Commands::Publish { directory, name } => {
            let directory = directory.canonicalize().map_err(|_| {
                anyhow::anyhow!("Directory '{}' does not exist", directory.display())
            })?;
            let site_name = resolve_site_name(&name, &directory);
            run_node(NodeRunConfig {
                node_id: app_config.node_id.clone(),
                role_label: "publisher".to_string(),
                owned: Some(OwnedSite { name: site_name, directory }),
                http_port: 8080,
                tls: false,
                tls_port: 8443,
                gui: true,
                gui_port: 9090,
                replicate: true,
                storage_limit: app_config.storage_limit,
            })
            .await?;
        }

        Commands::Status => print_status_offline(&conn, &app_config)?,
        Commands::Peers => list_peers().await?,
        Commands::Browse => browse_sites().await?,
        Commands::Stop { name } => {
            match name {
                Some(n) => println!("  Stopping site '{}'... (use Ctrl+C in the running process)", n),
                None => println!("  To stop a running PeerHost node, press Ctrl+C in its terminal."),
            }
        }
        Commands::Doctor => doctor::run_doctor().await,
    }

    Ok(())
}

#[derive(Debug)]
struct OwnedSite {
    name: String,
    directory: std::path::PathBuf,
}

struct NodeRunConfig {
    node_id: String,
    role_label: String,
    owned: Option<OwnedSite>,
    http_port: u16,
    tls: bool,
    tls_port: u16,
    gui: bool,
    gui_port: u16,
    replicate: bool,
    storage_limit: u64,
}

async fn run_node(cfg: NodeRunConfig) -> Result<()> {
    let lan_ip = utils::network::get_lan_ip().unwrap_or_else(|_| {
        tracing::warn!("Could not detect LAN IP, using 127.0.0.1");
        std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    });

    let routes: SiteRoutes = Arc::new(Mutex::new(HashMap::new()));
    let default_site = cfg.owned.as_ref().map(|o| o.name.clone());

    if let Some(ref o) = cfg.owned {
        routes.lock().unwrap().insert(
            o.name.clone(),
            SiteRoute {
                directory: o.directory.clone(),
                publisher_node_id: cfg.node_id.clone(),
                version: 1,
            },
        );
    }

    // Bind HTTP server
    let (listener, port) = server::bind_with_fallback(cfg.http_port).await?;
    let app = server::build_router(routes.clone(), default_site.clone());

    // mDNS register (publisher mode) — register the owned site
    let mut _mdns_registrations = Vec::new();
    if let Some(ref o) = cfg.owned {
        if let Ok(reg) = mdns::register::MdnsRegistration::register(
            &o.name,
            port,
            &cfg.node_id,
            "publisher",
            lan_ip,
        ) {
            _mdns_registrations.push(reg);
        }
    } else {
        // Mirror mode — register a node-level presence record using hostname
        let node_name = utils::network::get_hostname();
        if let Ok(reg) = mdns::register::MdnsRegistration::register(
            &format!("{}-mirror", sanitize_for_mdns(&node_name)),
            port,
            &cfg.node_id,
            "mirror",
            lan_ip,
        ) {
            _mdns_registrations.push(reg);
        }
    }

    // mDNS discover (always on — both publishers and mirrors benefit)
    let peers = mdns::discover::start_discovery()?;

    // Replication loop — pull from any publisher (PoC: every node mirrors every site)
    let mirrors = if cfg.replicate {
        sync::replicator::start_mirror_loop(
            peers.clone(),
            routes.clone(),
            cfg.storage_limit,
            cfg.node_id.clone(),
        )
    } else {
        Arc::new(Mutex::new(HashMap::new()))
    };

    // Failover loop — for any site we've mirrored, take over if the publisher dies
    sync::fallback::start_failover_loop(
        cfg.node_id.clone(),
        peers.clone(),
        mirrors.clone(),
        port,
        lan_ip,
    );

    // Dashboard
    let dashboard_port = if cfg.gui {
        let inner = gui::api::DashboardStateInner {
            node_id: cfg.node_id.clone(),
            role: cfg.role_label.clone(),
            site_routes: routes.clone(),
            mirrors: mirrors.clone(),
            peers: peers.clone(),
            http_port: port,
            lan_ip: lan_ip.to_string(),
            owned_site: cfg.owned.as_ref().map(|o| o.name.clone()),
        };
        match gui::start_dashboard(inner, cfg.gui_port).await {
            Ok(p) => Some(p),
            Err(e) => {
                tracing::warn!("Dashboard failed to start: {}", e);
                None
            }
        }
    } else {
        None
    };

    // Print banner
    if let Some(ref o) = cfg.owned {
        let file_count = count_files(&o.directory);
        let dir_size = dir_size_human(&o.directory);
        print_banner_publisher(
            &o.name,
            file_count,
            &dir_size,
            lan_ip,
            port,
            cfg.tls,
            cfg.tls_port,
            dashboard_port,
        );
    } else {
        print_banner_mirror(lan_ip, port, dashboard_port, server::human_size(cfg.storage_limit));
    }

    if cfg.tls {
        if let Some(ref o) = cfg.owned {
            let tls_dir = o.directory.clone();
            let tls_site = o.name.clone();
            let tls_port = cfg.tls_port;
            tokio::spawn(async move {
                if let Err(e) =
                    server::tls::start_tls_server(tls_dir, &tls_site, tls_port, lan_ip).await
                {
                    tracing::error!("TLS server failed: {}", e);
                }
            });
        }
    }

    info!("HTTP server listening on 0.0.0.0:{}", port);
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    info!("Server shut down gracefully");

    Ok(())
}

fn print_banner_publisher(
    site_name: &str,
    file_count: usize,
    dir_size: &str,
    lan_ip: std::net::IpAddr,
    port: u16,
    tls: bool,
    tls_port: u16,
    dashboard_port: Option<u16>,
) {
    let local_url = format!("http://{}.local:{}", site_name, port);
    let ip_url = format!("http://{}:{}", lan_ip, port);
    println!();
    println!("  \x1b[1;32m✓ {} is LIVE\x1b[0m", site_name);
    println!();
    println!("  Files:               {} files ({})", file_count, dir_size);
    println!("  On this device:      {}", local_url);
    println!("  On iPhones / iPad:   {}", local_url);
    println!("  On Android phones:   {}", ip_url);
    if tls {
        println!("  HTTPS:               https://{}.local:{}", site_name, tls_port);
    }
    if let Some(p) = dashboard_port {
        println!("  Dashboard:           http://localhost:{}", p);
    }
    println!();
    println!("  Scan from any phone:");
    println!();
    for line in utils::qr::render_qr_lines(&ip_url) {
        println!("    {}", line);
    }
    println!();
    println!("  Other devices on this WiFi can run \x1b[1mpeerhost join\x1b[0m");
    println!("  to become fallback hosts. If this computer goes offline,");
    println!("  one of them will keep the site live automatically.");
    println!();
}

fn print_banner_mirror(
    lan_ip: std::net::IpAddr,
    port: u16,
    dashboard_port: Option<u16>,
    storage_limit: String,
) {
    println!();
    println!("  \x1b[1;32m✓ Joined the PeerHost network\x1b[0m");
    println!();
    println!("  Role:        Mirror node (fallback host)");
    println!("  LAN IP:      {}", lan_ip);
    println!("  HTTP port:   {}", port);
    println!("  Storage:     up to {}", storage_limit);
    if let Some(p) = dashboard_port {
        println!("  Dashboard:   http://localhost:{}", p);
    }
    println!();
    println!("  Discovering peers and replicating their sites…");
    println!("  This device will keep their sites online if their publishers go offline.");
    println!();
}

fn count_files(dir: &std::path::Path) -> usize {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .count()
}

fn dir_size_human(dir: &std::path::Path) -> String {
    let total: u64 = walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum();
    server::human_size(total)
}

fn parse_storage_size(s: &str) -> Option<u64> {
    let s = s.trim().to_uppercase();
    let (num, mult) = if let Some(p) = s.strip_suffix("GB") {
        (p.trim(), 1024 * 1024 * 1024)
    } else if let Some(p) = s.strip_suffix("MB") {
        (p.trim(), 1024 * 1024)
    } else if let Some(p) = s.strip_suffix("KB") {
        (p.trim(), 1024)
    } else if let Some(p) = s.strip_suffix('G') {
        (p.trim(), 1024 * 1024 * 1024)
    } else if let Some(p) = s.strip_suffix('M') {
        (p.trim(), 1024 * 1024)
    } else {
        (s.as_str(), 1)
    };
    num.parse::<u64>().ok().map(|n| n * mult)
}

fn sanitize_for_mdns(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}

fn print_status_offline(conn: &rusqlite::Connection, cfg: &AppConfig) -> Result<()> {
    let peer_count = conn
        .query_row("SELECT COUNT(*) FROM peers", [], |row| row.get::<_, i64>(0))
        .unwrap_or(0);
    let site_count = conn
        .query_row("SELECT COUNT(*) FROM sites", [], |row| row.get::<_, i64>(0))
        .unwrap_or(0);
    println!();
    println!("  PeerHost Status:");
    println!("  Node ID: {}", &cfg.node_id[..8.min(cfg.node_id.len())]);
    println!("  Sites in DB:    {}", site_count);
    println!("  Peers in DB:    {}", peer_count);
    println!("  (This shows persistent state only — for live status,");
    println!("   run a node and open the dashboard at http://localhost:9090)");
    println!();
    Ok(())
}

async fn list_peers() -> Result<()> {
    println!();
    println!("  Discovering peers on the network…");
    let peers = mdns::discover::start_discovery()?;
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;

    let map = peers.lock().unwrap();
    if map.is_empty() {
        println!("  No peers found on the network.");
    } else {
        println!();
        println!("  {:<22} {:<16} {:<8} {:<12}", "Site", "IP", "Port", "Role");
        println!("  {}", "-".repeat(60));
        for p in map.values() {
            println!(
                "  {:<22} {:<16} {:<8} {}",
                p.site_name, p.ip, p.port, p.role
            );
        }
    }
    println!();
    Ok(())
}

async fn browse_sites() -> Result<()> {
    println!();
    println!("  Discovering sites on the network…");
    let peers = mdns::discover::start_discovery()?;
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;

    let map = peers.lock().unwrap();
    let publishers: Vec<_> = map.values().filter(|p| p.role == "publisher").collect();
    if publishers.is_empty() {
        println!("  No sites found on the network.");
    } else {
        println!();
        println!("  {:<22} {:<42}", "Name", "URL");
        println!("  {}", "-".repeat(66));
        for p in publishers {
            let url = format!("http://{}.local:{}", p.site_name, p.port);
            println!("  {:<22} {}", p.site_name, url);
        }
    }
    println!();
    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to install CTRL+C handler");
    info!("Shutdown signal received");
}

mod doctor;

