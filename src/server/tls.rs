use anyhow::{Context, Result};
use rcgen::{CertificateParams, KeyPair, SanType};
use std::net::IpAddr;
use std::path::PathBuf;

/// Directory where CA and site certs are stored
fn certs_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("No home directory")?;
    let dir = home.join(".peerhost");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Generate or load the self-signed CA certificate.
/// Returns (ca_cert_pem, ca_key_pair) — we keep the PEM to pass to site cert signing,
/// and regenerate the Certificate object from saved params + key each time.
fn ensure_ca() -> Result<(rcgen::Certificate, KeyPair)> {
    let dir = certs_dir()?;
    let ca_cert_path = dir.join("ca.pem");
    let ca_key_path = dir.join("ca-key.pem");

    if ca_cert_path.exists() && ca_key_path.exists() {
        // Load existing CA key — regenerate cert from same key + params
        let key_pem = std::fs::read_to_string(&ca_key_path)?;
        let key_pair = KeyPair::from_pem(&key_pem)?;
        let mut params = CertificateParams::new(vec!["PeerHost CA".to_string()])?;
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        let cert = params.self_signed(&key_pair)?;
        Ok((cert, key_pair))
    } else {
        let mut params = CertificateParams::new(vec!["PeerHost CA".to_string()])?;
        params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        let key_pair = KeyPair::generate()?;
        let cert = params.self_signed(&key_pair)?;

        std::fs::write(&ca_cert_path, cert.pem())?;
        std::fs::write(&ca_key_path, key_pair.serialize_pem())?;

        tracing::info!("Generated new CA certificate at {}", ca_cert_path.display());
        println!(
            "  \x1b[33mTip: Import {} into your browser to remove HTTPS warnings.\x1b[0m",
            ca_cert_path.display()
        );

        Ok((cert, key_pair))
    }
}

/// Generate a site certificate signed by the CA
fn generate_site_cert(
    site_name: &str,
    lan_ip: IpAddr,
    ca_cert: &rcgen::Certificate,
    ca_key: &KeyPair,
) -> Result<(String, String)> {
    let dir = certs_dir()?.join("certs").join(site_name);
    std::fs::create_dir_all(&dir)?;

    let mut params = CertificateParams::new(vec![
        format!("{}.local", site_name),
    ])?;

    params.subject_alt_names = vec![
        SanType::DnsName(format!("{}.local", site_name).try_into()?),
        SanType::DnsName("localhost".to_string().try_into()?),
        SanType::IpAddress(lan_ip),
    ];

    let key_pair = KeyPair::generate()?;
    let cert = params.signed_by(&key_pair, ca_cert, ca_key)?;

    let cert_pem = cert.pem();
    let key_pem = key_pair.serialize_pem();

    let cert_path = dir.join("cert.pem");
    let key_path = dir.join("key.pem");
    std::fs::write(&cert_path, &cert_pem)?;
    std::fs::write(&key_path, &key_pem)?;

    tracing::info!("Generated TLS certificate for {}.local", site_name);
    Ok((cert_pem, key_pem))
}

/// Start the HTTPS server
pub async fn start_tls_server(
    directory: PathBuf,
    site_name: &str,
    tls_port: u16,
    lan_ip: IpAddr,
) -> Result<()> {
    let (ca_cert, ca_key) = ensure_ca()?;
    let (cert_pem, key_pem) = generate_site_cert(site_name, lan_ip, &ca_cert, &ca_key)?;

    let rustls_config = axum_server::tls_rustls::RustlsConfig::from_pem(
        cert_pem.into_bytes(),
        key_pem.into_bytes(),
    )
    .await?;

    // Build a single-site router for the TLS server
    let routes: crate::server::static_files::SiteRoutes = std::sync::Arc::new(
        std::sync::Mutex::new(std::collections::HashMap::new()),
    );
    routes.lock().unwrap().insert(
        site_name.to_string(),
        crate::server::static_files::SiteRoute {
            directory,
            publisher_node_id: String::new(),
            version: 1,
        },
    );
    let app = crate::server::build_router(routes, Some(site_name.to_string()));

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], tls_port));
    tracing::info!("HTTPS server listening on {}", addr);

    axum_server::bind_rustls(addr, rustls_config)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}
