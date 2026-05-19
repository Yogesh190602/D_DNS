use anyhow::{Context, Result};
use rusqlite::Connection;
use std::path::PathBuf;

/// Get the path to the PeerHost data directory
pub fn data_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("No home directory")?;
    let dir = home.join(".peerhost");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Open or create the SQLite database
pub fn open_db() -> Result<Connection> {
    let db_path = data_dir()?.join("peerhost.db");
    let conn = Connection::open(&db_path)?;

    // Enable WAL mode for better concurrent access
    conn.pragma_update(None, "journal_mode", "WAL")?;

    // Run migrations
    migrate(&conn)?;

    Ok(conn)
}

fn migrate(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS config (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS sites (
            name            TEXT PRIMARY KEY,
            directory       TEXT,
            port            INTEGER NOT NULL DEFAULT 8080,
            is_origin       INTEGER NOT NULL DEFAULT 1,
            version         INTEGER NOT NULL DEFAULT 1,
            root_hash       TEXT,
            total_size      INTEGER NOT NULL DEFAULT 0,
            total_chunks    INTEGER NOT NULL DEFAULT 0,
            created_at      TEXT NOT NULL,
            updated_at      TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS peers (
            node_id     TEXT PRIMARY KEY,
            ip          TEXT NOT NULL,
            port        INTEGER NOT NULL,
            role        TEXT NOT NULL DEFAULT 'publisher',
            status      TEXT NOT NULL DEFAULT 'disconnected',
            last_seen   TEXT NOT NULL,
            sites_json  TEXT NOT NULL DEFAULT '[]'
        );

        CREATE TABLE IF NOT EXISTS chunks (
            hash      TEXT PRIMARY KEY,
            size      INTEGER NOT NULL,
            ref_count INTEGER NOT NULL DEFAULT 1
        );

        CREATE TABLE IF NOT EXISTS file_chunks (
            site_name   TEXT NOT NULL,
            file_path   TEXT NOT NULL,
            chunk_hash  TEXT NOT NULL,
            chunk_index INTEGER NOT NULL,
            file_size   INTEGER NOT NULL,
            mime_type   TEXT,
            PRIMARY KEY (site_name, file_path, chunk_index),
            FOREIGN KEY (site_name) REFERENCES sites(name),
            FOREIGN KEY (chunk_hash) REFERENCES chunks(hash)
        );
        ",
    )?;

    Ok(())
}

/// Get a config value
pub fn get_config(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row(
        "SELECT value FROM config WHERE key = ?1",
        [key],
        |row| row.get(0),
    )
    .ok()
}

/// Set a config value
pub fn set_config(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO config (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = ?2",
        [key, value],
    )?;
    Ok(())
}
