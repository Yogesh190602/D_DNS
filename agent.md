# Agent Coordination

> Entry point for any AI agent working on this project.
> Read this before doing anything.

---

## Quick Start (For AI Agents — Read This First)

This is a solo project. There is one developer. When they start a session:

```
1. Read this file (agent.md) fully
2. Read .project-obs/Sprint{N}/path.md — find the first unchecked phase
3. Confirm all depends_on for that phase are checked
4. Read that phase file
5. Brief the developer: what they're building, which files to touch, the build check command
```

---

## Project

**PeerHost** — Single Rust binary. Run one command → website live at `http://myshop.local` on the LAN. Any device can `peerhost join` to mirror sites and keep them alive if the publisher goes offline.

### How It Works (Runtime)

Every feature runs as a concurrent tokio task inside one process — no IPC, no daemon, no sidecar.

**Startup (every command):**
1. `tracing_subscriber` init — log filter: `info,mdns_sd=off` (mdns_sd floods on Docker bridges)
2. `db::open_db()` → open `~/.peerhost/peerhost.db` in WAL mode, run schema migrations
3. `AppConfig::load()` → read `node_id` from DB (generates UUID v4 on first ever run), load all defaults

**`peerhost serve` flow:**
- Sanitize site name → mDNS-safe (lowercase, alphanum+hyphens, e.g. `"My Shop!" → "my-shop"`)
- `utils::network::get_lan_ip()` — `local_ip_address::local_ip()`
- `MdnsRegistration::register()` — registers `{name}._peerhost._tcp.local.` with TXT records (port, node_id, role, version); unregisters on Drop
- `mdns::discover::start_discovery()` — background tokio task filling `Arc<Mutex<PeerMap>>`
- `server::start_server()` — checks port availability (scans +100 if taken), builds Axum router with `CompressionLayer` + `CorsLayer::permissive()`, prints banner, binds `0.0.0.0:port`; if `--tls`: spawns TLS server as separate task

**HTTP request handling (`serve_file`):**
- Block `..` in path → 403; canonicalize to ensure file stays inside site dir (symlink escape prevention)
- Candidates: exact path, then `path/index.html`
- ETag: `"{size}{mtime_secs}"` → 304 if `If-None-Match` matches
- Headers: `X-Content-Type-Options: nosniff`, `X-Frame-Options: SAMEORIGIN`
- CompressionLayer gzips text responses transparently

**TLS (`--tls` flag):**
- `ensure_ca()`: generate CA cert+key once → `~/.peerhost/ca.pem` + `ca-key.pem` (reused forever)
- `generate_site_cert()`: per-site cert signed by CA, SAN: `{name}.local`, `localhost`, LAN IP
- `axum_server::bind_rustls(0.0.0.0:8443)` serves same static router

### Tech Stack

| Layer | Tech | Crate |
|-------|------|-------|
| Async runtime | Tokio | `tokio` |
| HTTP server | Axum | `axum`, `tower-http` |
| TLS | Rustls + rcgen | `rustls`, `rcgen`, `axum-server` |
| mDNS | mdns-sd | `mdns-sd` |
| Peer sync (S2) | QUIC + TCP | `quinn` |
| Storage (S2) | SHA-256 chunks + SQLite | `sha2`, `rusqlite` |
| GUI (S3) | Embedded HTML/JS/CSS | `rust-embed` |
| CLI | Clap derive | `clap` |
| Logging | Tracing | `tracing`, `tracing-subscriber` |

### Persistent State (`~/.peerhost/`)

```
peerhost.db       SQLite: config, sites, peers, chunks, file_chunks
ca.pem            CA cert (generated once)
ca-key.pem        CA key
certs/{name}/     Per-site TLS certs (regenerated each run)
chunks/           Content-addressed chunk store (Sprint 2)
```

### Module Status

| Module | Path | Status |
|--------|------|--------|
| CLI | `src/cli.rs` | ✅ Done |
| Entry point | `src/main.rs` | ✅ Done |
| Database | `src/db.rs` | ✅ Done |
| Config | `src/config.rs` | ✅ Done |
| HTTP server | `src/server/` | ✅ Done |
| TLS | `src/server/tls.rs` | ✅ Done |
| mDNS register | `src/mdns/register.rs` | ✅ Done |
| mDNS discover | `src/mdns/discover.rs` | ✅ Done |
| Network utils | `src/utils/` | ✅ Done |
| Storage (chunks, manifest, GC) | `src/storage/` | 🔲 Sprint 2 |
| Peer sync (QUIC/TCP, replicator) | `src/sync/` | 🔲 Sprint 2 |
| Web dashboard | `src/gui/` | 🔲 Sprint 3 |
| File watcher + live reload | `src/watcher/` | 🔲 Sprint 3 |

> Full architecture details: `.project-obs/Architecture.md`

**What's active:**
- Sprint 2: Content-addressed storage + peer sync — see `.project-obs/Sprint2/path.md`

---

## Session Protocol

### Before Starting Work
1. Read `agent.md` (this file)
2. Read `.project-obs/Sprint{N}/path.md` — find your first unchecked phase
3. Confirm all `depends_on` items are checked
4. Read that phase file

### During Work
- Follow existing code patterns (read the file you're modifying first)
- Build gate must pass before moving to next phase
- After completing a phase, check its box in `Sprint{N}/path.md`

### After Work
Append a session entry to `.project-obs/Planning/Session Log.md`:

```markdown
## YYYY-MM-DD

**What was done:**
- bullet points

**Key decisions:**
- choices made and why

**What's next:**
- what the next session should pick up
```

---

## Code Conventions

### Rust
- Use `anyhow::Result` for fallible functions, `thiserror` for library error types
- Async everywhere — all I/O via tokio
- `tracing::info/warn/error` for logging, never `println!` in production paths
- Modules follow the directory structure in PEERHOST_PLAN_V2.md exactly
- No `unwrap()` in production code — propagate errors with `?`
- `clippy` clean before committing

---

## Build Commands

| Task | Command |
|------|---------|
| Build (dev) | `cargo build` |
| Build (release) | `cargo build --release` |
| Run tests | `cargo test` |
| Lint | `cargo clippy -- -D warnings` |
| Check only | `cargo check` |
| Format | `cargo fmt` |

Build gate for every phase: **`cargo build` must pass with no errors.**

---

## Sprint Quick Rules (for any AI agent)

1. **Read `path.md` first.** Find the first unchecked phase. Confirm `depends_on` are all checked.
2. **Build gates are mandatory.** Every phase file has a build check. Do not proceed until it passes.
3. **One phase at a time.** Complete and check off a phase before starting the next.
4. **Never skip a task.** Each task assumes the previous tasks are complete.
