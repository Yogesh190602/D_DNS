---
type: reference
---

# PeerHost — How the Architecture Works

> Based on actual source code. Update this when implementation changes.

---

## The Big Picture

PeerHost is a **single async Rust binary**. Every feature runs as a concurrent tokio task inside one process — no IPC, no sidecar, no daemon.

```
┌──────────────────────────────────────────────────────────────┐
│                      peerhost (process)                       │
│                                                               │
│   ┌─────────────────┐   ┌─────────────────┐                  │
│   │  HTTP server     │   │  HTTPS server   │  ← tokio tasks  │
│   │  0.0.0.0 : 8080  │   │  0.0.0.0 : 8443 │                 │
│   └─────────────────┘   └─────────────────┘                  │
│                                                               │
│   ┌──────────────────────────────────────────────────────┐   │
│   │  mDNS (two ServiceDaemon instances)                   │   │
│   │  ├─ register:  myshop._peerhost._tcp.local.           │   │
│   │  └─ discover:  browse → Arc<Mutex<PeerMap>>           │   │
│   └──────────────────────────────────────────────────────┘   │
│                                                               │
│   ┌──────────────────────────────────────────────────────┐   │
│   │  SQLite  ~/.peerhost/peerhost.db  (WAL mode)          │   │
│   └──────────────────────────────────────────────────────┘   │
│                                                               │
│   Sprint 2 stubs: sync/  storage/                            │
│   Sprint 3 stubs: gui/   watcher/                            │
└──────────────────────────────────────────────────────────────┘
```

---

## Dependencies (Cargo.toml)

What each crate actually does in this project:

| Crate | Used for | Status |
|-------|----------|--------|
| `tokio` (full) | Async runtime — all I/O, timers, signals | ✅ Active |
| `axum` (multipart) | HTTP router + request/response types | ✅ Active |
| `axum-server` (tls-rustls) | HTTPS server binding with rustls | ✅ Active |
| `tower` | Service abstractions | ✅ Indirect |
| `tower-http` (cors, compression-gzip, fs, trace, set-header) | CorsLayer, CompressionLayer middleware | ✅ Active |
| `hyper` (full) | Low-level HTTP (axum dependency) | ✅ Indirect |
| `rustls` | TLS implementation | ✅ Active via axum-server |
| `rcgen` | Self-signed cert generation (CA + site certs) | ✅ Active |
| `mdns-sd` | mDNS registration + discovery | ✅ Active |
| `sha2` | SHA-256 chunk hashing | 🔲 Sprint 2 |
| `serde` + `serde_json` | Serialization for sync protocol messages | 🔲 Sprint 2 |
| `clap` (derive) | CLI argument parsing | ✅ Active |
| `tracing` + `tracing-subscriber` (env-filter) | Structured async logging | ✅ Active |
| `notify` | Filesystem watcher for live reload | 🔲 Sprint 3 |
| `rust-embed` | Embed dashboard HTML/CSS/JS into binary | 🔲 Sprint 3 |
| `uuid` (v4) | Generate node_id on first run | ✅ Active |
| `chrono` (serde) | Timestamps in site manifests + SQLite | 🔲 Sprint 2 |
| `mime_guess` | MIME detection | ⚠️ In deps, unused — custom map in utils/mime.rs instead |
| `tokio-util` (io) | Async I/O adapters for chunk streaming | 🔲 Sprint 2 |
| `bytes` | Byte buffer types for sync protocol | 🔲 Sprint 2 |
| `hex` | Encode SHA-256 chunk hashes as hex strings | 🔲 Sprint 2 |
| `dirs` | Resolve `~/.peerhost/` cross-platform | ✅ Active |
| `anyhow` | `Result` error handling throughout | ✅ Active |
| `thiserror` | Typed error enums for library errors | 🔲 Sprint 2+ |
| `rusqlite` (bundled) | SQLite — bundled so no system lib needed | ✅ Active |
| `local-ip-address` | Get machine's LAN IP | ✅ Active |
| `hostname` | Get machine hostname for `peerhost join` | ✅ Active |

**Note on `mime_guess`:** it's in Cargo.toml but we wrote `utils/mime.rs` with a hand-coded extension map instead. The crate should be removed before Sprint 2 to keep the binary lean.

**Note on `quinn`:** NOT in Cargo.toml yet. Must be added when implementing Sprint 2 Phase 7 (transport). Add: `quinn = "0.11"`.

---

## Release Binary Profile

Defined in `Cargo.toml [profile.release]`:

| Setting | Value | Effect |
|---------|-------|--------|
| `opt-level` | `"z"` | Optimize for size (not speed) |
| `lto` | `true` | Link-time optimization — removes dead code across crates |
| `strip` | `true` | Strip debug symbols from binary |
| `codegen-units` | `1` | Single codegen unit — slower build, smaller binary |
| `panic` | `"abort"` | No unwinding stack — smaller binary, faster panics |

Target: **binary under 10MB** for all platforms. Check with `ls -lh target/release/peerhost` after `cargo build --release`.

---

## Startup — Every Command Runs This First

```
main()
│
├─ 1. tracing_subscriber::fmt()
│      env filter: "info,mdns_sd=off"
│      mdns_sd logs ERROR for every Docker bridge interface it can't
│      match — suppressed because it floods the console on dev machines
│
├─ 2. db::open_db()
│      → ~/.peerhost/peerhost.db (creates dir + file if not exists)
│      → pragma journal_mode = WAL  (better concurrent reads)
│      → migrate(): CREATE TABLE IF NOT EXISTS
│           config, sites, peers, chunks, file_chunks
│
├─ 3. AppConfig::load(&conn)
│      → read node_id from config table
│        if not found: generate UUID v4, write to DB  ← first run only
│      → read each setting (default_port, gui_port, chunk_size, …)
│        if not found: write default to DB, use default
│      result: stable node_id + all config values, every run
│
└─ 4. match cli.command { … }
```

---

## All CLI Commands

### `peerhost serve ./dir --name myshop`

```
├─ directory.canonicalize()        fail fast if path doesn't exist
│
├─ resolve_site_name(name, &dir)
│   └─ sanitize_name()
│        lowercase → replace non-alphanum/non-hyphen with '-'
│        collapse consecutive hyphens → trim ends
│        "My Shop!" → "my-shop"
│        "sureshs_bakery" → "sureshs-bakery"
│
├─ utils::network::get_lan_ip()    local_ip_address::local_ip()
│                                  fallback: 127.0.0.1 with warn!
│
├─ MdnsRegistration::register(site_name, port, node_id, "publisher", lan_ip)
│   ServiceInfo { type: _peerhost._tcp.local., txt: {port, node_id, role, version} }
│   on mDNS failure: warn! and continue — never crashes
│   on Drop: daemon.unregister() automatically
│
├─ mdns::discover::start_discovery()
│   tokio::spawn background loop → fills Arc<Mutex<PeerMap>>
│
└─ server::start_server(ServerConfig)
    ├─ port check → find_available_port(port+1..port+100) if taken
    ├─ count_files + dir_size_human (walkdir skipping heavy dirs)
    ├─ static_files::create_router(dir)
    │    .fallback(serve_file)
    │    .layer(CompressionLayer)
    │    .layer(CorsLayer::permissive())
    ├─ print colored banner
    ├─ TcpListener::bind(0.0.0.0:port)
    ├─ if --tls: tokio::spawn(tls::start_tls_server())  ← parallel
    └─ axum::serve(...).with_graceful_shutdown(ctrl_c)
```

### `peerhost serve … --tls`

Same as serve, plus `tokio::spawn(tls::start_tls_server())` runs in parallel:
- `ensure_ca()` → load or generate `~/.peerhost/ca.pem` + `ca-key.pem`
- `generate_site_cert()` → fresh cert every run, SAN: `{name}.local`, `localhost`, LAN IP
- `axum_server::bind_rustls(0.0.0.0:8443)` serves same static router

### `peerhost join`

```
├─ node_name = --name flag or hostname::get()
├─ MdnsRegistration::register(node_name, port=0, node_id, "mirror", lan_ip)
│    port=0 — mirror has no HTTP server yet (Sprint 2 wires this up)
├─ mdns::discover::start_discovery()
├─ println "Joined as mirror '{node_name}'"
└─ tokio::signal::ctrl_c().await  (keeps alive until CTRL+C)
```

Replication is **not wired** — `src/sync/` is all stubs. Sprint 2 implements this.

### `peerhost publish ./dir --name myshop`

Alias for `serve`. Calls `server::start_server()` with hardcoded port 8080, no TLS, no flags. Intended for service mode in Sprint 4 — for now identical to serve.

### `peerhost peers`

```
├─ mdns::discover::start_discovery()
├─ tokio::time::sleep(3s)   wait for mDNS events to arrive
└─ lock PeerMap → print table of all discovered nodes (all roles)
```

### `peerhost browse`

```
├─ mdns::discover::start_discovery()
├─ tokio::time::sleep(3s)
└─ lock PeerMap → filter role == "publisher" → print site URL table
```

### `peerhost status`

```
├─ query SQLite: SELECT COUNT(*) FROM peers  → peer_count
├─ query SQLite: SELECT COUNT(*) FROM sites  → site_count
└─ print: node_id (first 8 chars), sites, peers
```
Direct SQL queries in `main.rs` — no helper function.

### `peerhost stop [--name <name>]`

**Stub.** Prints a message: "Process management will be available in Phase 4". Sprint 4 implements this.

---

## HTTP Request Handling — `serve_file()`

Every request hits one fallback handler. There is no route table.

```
GET /some/path
│
├─ path.contains("..") → 403 Forbidden
│
├─ build candidates:
│    ""  or  ends with '/'  →  [ dir/index.html ]
│    "style.css"            →  [ dir/style.css, dir/style.css/index.html ]
│
├─ for each candidate:
│    canonicalize() → must start_with(canonicalize(base_dir)) → else 403
│    (blocks symlink escape outside site directory)
│    if is_file() → serve it
│
├─ no match → 404 inline HTML page (hardcoded in source, no external file)
│
└─ serve_single_file(path, if_none_match):
     guess_mime_type(ext)        extension map in utils/mime.rs
     fs::read(path)
     ETag = "{size}{mtime_secs}" no hashing, instant
     If-None-Match == ETag → 304 Not Modified
     headers: Content-Type, ETag, X-Content-Type-Options: nosniff,
              X-Frame-Options: SAMEORIGIN
     CompressionLayer gzips text if client sends Accept-Encoding: gzip
```

---

## mDNS — Two Daemons, Two Roles

**Register** (`mdns/register.rs`):
- `MdnsRegistration` struct holds `ServiceDaemon` — lives until dropped
- `impl Drop` → `daemon.unregister()` — clean removal on shutdown
- Non-fatal: mDNS failure logs `warn!` and returns `Ok`

**Discover** (`mdns/discover.rs`):
- Second `ServiceDaemon` — `daemon.browse("_peerhost._tcp.local.")`
- `tokio::spawn` loop fills `Arc<Mutex<HashMap<String, DiscoveredPeer>>>`
- `DiscoveredPeer` { node_id, ip, port, role, site_name, last_seen }
- `ServiceEvent::ServiceResolved` → insert; `ServiceRemoved` → remove

**Resolver** (`mdns/resolver.rs`):
- `resolve_site(peers: &PeerMap, site_name: &str) -> Vec<DiscoveredPeer>`
- Locks PeerMap, filters by site_name — used by Sprint 2 fallback serving

---

## Persistent State — `~/.peerhost/`

```
~/.peerhost/
├── peerhost.db          SQLite (WAL) — all metadata
├── ca.pem               CA cert (generated once on first --tls use)
├── ca-key.pem           CA private key
└── certs/
    └── {sitename}/
        ├── cert.pem     Site TLS cert (regenerated each run)
        └── key.pem      Site TLS private key

Sprint 2 will add:
└── chunks/
    └── {xx}/{fullhash}  Content-addressed chunk store
```

**SQLite schema:**

| Table | Key columns | Purpose |
|-------|-------------|---------|
| `config` | key, value | node_id, default_port, gui_port, chunk_size, storage_limit, … |
| `sites` | name, directory, port, is_origin, version, root_hash | Sites this node hosts or mirrors |
| `peers` | node_id, ip, port, role, status, last_seen, sites_json | Known peer nodes |
| `chunks` | hash, size, ref_count | Chunk dedup (Sprint 2) |
| `file_chunks` | site_name, file_path, chunk_hash, chunk_index | File→chunk map (Sprint 2) |

---

## Network Ports

| Port | Protocol | Bound to | Active | Purpose |
|------|----------|----------|--------|---------|
| 8080 | HTTP | 0.0.0.0 | ✅ Sprint 1 | Site serving — all LAN devices |
| 8443 | HTTPS | 0.0.0.0 | ✅ Sprint 1 | TLS site serving (opt-in `--tls`) |
| 9090 | HTTP | 127.0.0.1 | 🔲 Sprint 3 | GUI dashboard (localhost only) |
| 4433 | QUIC/UDP | 0.0.0.0 | 🔲 Sprint 2 | Peer chunk sync (preferred) |
| 4434 | TCP | 0.0.0.0 | 🔲 Sprint 2 | Peer chunk sync (TCP fallback) |

---

## Module Status

| Module | File | Status | Reality |
|--------|------|--------|---------|
| Entry point | `src/main.rs` | ✅ | Full command dispatch |
| CLI | `src/cli.rs` | ✅ | All commands + sanitize_name |
| Database | `src/db.rs` | ✅ | Schema, WAL, get/set config |
| Config | `src/config.rs` | ✅ | AppConfig::load, DB + defaults |
| HTTP server | `src/server/mod.rs` | ✅ | Axum, banner, port detection, graceful shutdown |
| Static files | `src/server/static_files.rs` | ✅ | MIME, ETag, 304, gzip, 404, path safety |
| TLS | `src/server/tls.rs` | ✅ | CA + site cert generation, axum-server rustls |
| Middleware | `src/server/middleware.rs` | ⚠️ Empty | Reserved — CORS/headers done inline in static_files.rs |
| MIME types | `src/utils/mime.rs` | ✅ | 30+ types + is_compressible() |
| Network utils | `src/utils/network.rs` | ✅ | get_lan_ip, port check, get_hostname |
| mDNS register | `src/mdns/register.rs` | ✅ | ServiceDaemon, TXT records, Drop unregister |
| mDNS discover | `src/mdns/discover.rs` | ✅ | Background tokio task, live PeerMap |
| mDNS resolver | `src/mdns/resolver.rs` | ✅ | resolve_site → Vec\<DiscoveredPeer\> |
| Storage | `src/storage/*.rs` | 🔲 Stubs | Sprint 2 — chunker, store, manifest, gc, ignore, hasher |
| Peer sync | `src/sync/*.rs` | 🔲 Stubs | Sprint 2 — transport, protocol, peer_manager, replicator, fallback |
| GUI | `src/gui/*.rs` | 🔲 Stubs | Sprint 3 — dashboard API + rust-embed |
| File watcher | `src/watcher/*.rs` | 🔲 Stubs | Sprint 3 — notify + SSE live reload |

---

## Tests

```
tests/
└── fixtures/
    └── sample-site/
        ├── index.html   minimal HTML page
        └── style.css    empty stylesheet

tests/integration/   ← does NOT exist yet
```

**No integration tests have been written yet.** The Sprint phase files reference `cargo test -- integration` but there is no `tests/integration/` directory. This needs to be created in Sprint 2 alongside the storage and sync implementations.

The `tests/fixtures/sample-site/` is used manually for running `cargo run -- serve tests/fixtures/sample-site --name test` during development.

---

## Known Issues / Things to Fix Before Sprint 2

| Issue | Where | Fix |
|-------|-------|-----|
| `mime_guess` crate unused | `Cargo.toml` | Remove it — we use `utils/mime.rs` instead |
| `quinn` not in Cargo.toml | `Cargo.toml` | Add `quinn = "0.11"` when starting Sprint 2 Phase 7 |
| `peerhost publish` hardcodes port 8080 | `src/main.rs:148` | Should use `app_config.default_port` |
| No integration tests | `tests/` | Create `tests/integration/` with Sprint 2 |
| `middleware.rs` is empty | `src/server/middleware.rs` | Either implement or delete — reserved for rate limiting (Sprint 4) |
| Site cert regenerated every run | `src/server/tls.rs` | Fine for now — Sprint 2 can add IP-change detection |

---

## Key Design Decisions

| Decision | How it's implemented | Why |
|----------|----------------------|-----|
| mDNS failure = non-fatal | `register()` logs warn, returns `Ok(Self)` | Corporate/container networks block mDNS |
| `mdns_sd=off` log filter | `EnvFilter::new("info,mdns_sd=off")` | mdns_sd errors on every Docker bridge — floods console |
| ETag = size + mtime | `format!("{}{}", m.len(), mtime_secs)` | No per-request hashing, stable across restarts |
| Site name sanitization | lowercase → replace → collapse hyphens | DNS-SD names must be DNS-label compatible |
| CA reused, site cert regenerated | `ensure_ca()` loads from disk, `generate_site_cert()` always writes fresh | Site cert embeds current LAN IP in SAN — must be fresh |
| Two ServiceDaemon instances | One for register, one for browse | mdns-sd: one daemon per concern |
| Walkdir skips heavy dirs | node_modules, .git, target, dist, etc. | Dev dirs make file count in banner meaningless |
| HTTP + HTTPS run in parallel | TLS in `tokio::spawn`, HTTP in main loop | Both ports live simultaneously |
| CORS permissive | `CorsLayer::permissive()` | LAN — all devices on same network need access |
| `rusqlite` bundled feature | `rusqlite = { features = ["bundled"] }` | No system SQLite required — zero dependencies on target machine |
| `panic = "abort"` in release | `[profile.release]` | No unwinding = smaller binary, simpler runtime |
