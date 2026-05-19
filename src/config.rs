use anyhow::Result;
use rusqlite::Connection;
use uuid::Uuid;

use crate::db;

pub struct AppConfig {
    pub node_id: String,
    pub default_port: u16,
    pub default_tls_port: u16,
    pub gui_port: u16,
    pub replication_factor: u32,
    pub chunk_size: u64,
    pub storage_limit: u64,
}

impl AppConfig {
    /// Load config from SQLite, creating defaults on first run
    pub fn load(conn: &Connection) -> Result<Self> {
        // Ensure node_id exists
        let node_id = match db::get_config(conn, "node_id") {
            Some(id) => id,
            None => {
                let id = Uuid::new_v4().to_string();
                db::set_config(conn, "node_id", &id)?;
                id
            }
        };

        Ok(Self {
            node_id,
            default_port: get_or_default_u16(conn, "default_port", 8080)?,
            default_tls_port: get_or_default_u16(conn, "default_tls_port", 8443)?,
            gui_port: get_or_default_u16(conn, "gui_port", 9090)?,
            replication_factor: get_or_default_u32(conn, "replication_factor", 2)?,
            chunk_size: get_or_default_u64(conn, "chunk_size", 65536)?,
            storage_limit: get_or_default_u64(conn, "storage_limit", 1_073_741_824)?,
        })
    }
}

fn get_or_default_u16(conn: &Connection, key: &str, default: u16) -> Result<u16> {
    match db::get_config(conn, key) {
        Some(val) => Ok(val.parse().unwrap_or(default)),
        None => {
            db::set_config(conn, key, &default.to_string())?;
            Ok(default)
        }
    }
}

fn get_or_default_u32(conn: &Connection, key: &str, default: u32) -> Result<u32> {
    match db::get_config(conn, key) {
        Some(val) => Ok(val.parse().unwrap_or(default)),
        None => {
            db::set_config(conn, key, &default.to_string())?;
            Ok(default)
        }
    }
}

fn get_or_default_u64(conn: &Connection, key: &str, default: u64) -> Result<u64> {
    match db::get_config(conn, key) {
        Some(val) => Ok(val.parse().unwrap_or(default)),
        None => {
            db::set_config(conn, key, &default.to_string())?;
            Ok(default)
        }
    }
}
