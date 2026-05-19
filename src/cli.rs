use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "peerhost")]
#[command(version)]
#[command(about = "Your computer is your server. LAN website hosting made simple.")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Serve a directory as a website on the local network
    Serve {
        /// Path to the directory to serve
        directory: PathBuf,

        /// Site name for .local domain (default: directory name)
        #[arg(long)]
        name: Option<String>,

        /// HTTP port
        #[arg(long, default_value_t = 8080)]
        port: u16,

        /// Enable HTTPS with auto self-signed certificate
        #[arg(long)]
        tls: bool,

        /// HTTPS port (requires --tls)
        #[arg(long, default_value_t = 8443)]
        tls_port: u16,

        /// Enable live reload on file changes
        #[arg(long)]
        watch: bool,

        /// Enable web dashboard
        #[arg(long, default_value_t = true)]
        gui: bool,

        /// Dashboard port
        #[arg(long, default_value_t = 9090)]
        gui_port: u16,

        /// Disable peer replication
        #[arg(long)]
        no_replicate: bool,
    },

    /// Join the network as a mirror node (no content required)
    Join {
        /// Friendly name for this mirror node (default: hostname)
        #[arg(long)]
        name: Option<String>,

        /// Max storage for replicas (e.g. "500MB", "2GB")
        #[arg(long, default_value = "1GB")]
        storage: String,

        /// Enable web dashboard
        #[arg(long, default_value_t = true)]
        gui: bool,

        /// Dashboard port
        #[arg(long, default_value_t = 9090)]
        gui_port: u16,
    },

    /// Publish a directory as a site (alias for serve with service mode)
    Publish {
        /// Path to the directory to publish
        directory: PathBuf,

        /// Site name for .local domain
        #[arg(long)]
        name: Option<String>,
    },

    /// Show running sites, peer count, replication status
    Status,

    /// List all discovered PeerHost nodes on the LAN
    Peers,

    /// List all sites available on the LAN
    Browse,

    /// Stop serving a specific site or all sites
    Stop {
        /// Name of the site to stop (stops all if omitted)
        #[arg(long)]
        name: Option<String>,
    },

    /// Run network diagnostics (LAN IP, ports, mDNS, firewall)
    Doctor,
}

/// Derive the site name from the directory name or the --name flag
pub fn resolve_site_name(name: &Option<String>, directory: &PathBuf) -> String {
    match name {
        Some(n) => sanitize_name(n),
        None => {
            let dir_name = directory
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("site");
            sanitize_name(dir_name)
        }
    }
}

/// Sanitize a site name to be mDNS-compatible: lowercase, alphanumeric + hyphens
fn sanitize_name(name: &str) -> String {
    let sanitized: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect();

    // Remove leading/trailing hyphens and collapse consecutive hyphens
    let mut result = String::new();
    let mut prev_hyphen = true; // treat start as if preceded by hyphen
    for c in sanitized.chars() {
        if c == '-' {
            if !prev_hyphen {
                result.push(c);
            }
            prev_hyphen = true;
        } else {
            result.push(c);
            prev_hyphen = false;
        }
    }

    result.trim_end_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_name() {
        assert_eq!(sanitize_name("My Shop"), "my-shop");
        assert_eq!(sanitize_name("Hello World!"), "hello-world");
        assert_eq!(sanitize_name("--test--"), "test");
        assert_eq!(sanitize_name("café"), "caf");
        assert_eq!(sanitize_name("my___site"), "my-site");
    }

    #[test]
    fn test_resolve_site_name() {
        let path = PathBuf::from("/home/user/my-website");
        assert_eq!(resolve_site_name(&None, &path), "my-website");
        assert_eq!(
            resolve_site_name(&Some("custom".to_string()), &path),
            "custom"
        );
    }
}
