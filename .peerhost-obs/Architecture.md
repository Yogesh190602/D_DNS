---
type: reference
---

# PeerHost — Architecture Overview

> Full detail: [[Architecture/Architecture]]

---

## What's Built (Sprint 1 ✅)

Single Rust binary. One process. All features run as tokio tasks.

| Command | What it does now |
|---------|-----------------|
| `peerhost serve ./dir --name myshop` | HTTP server on :8080, registers `myshop.local` via mDNS, discovers peers |
| `peerhost serve … --tls` | Same + HTTPS on :8443 with auto self-signed cert (rcgen + rustls) |
| `peerhost join` | Registers as mirror node on mDNS, discovers peers — replication is Sprint 2 |
| `peerhost publish ./dir` | Alias for serve (hardcodes port 8080, no flags) |
| `peerhost peers` | 3s mDNS discovery → print all nodes on LAN |
| `peerhost browse` | 3s mDNS discovery → print all published sites on LAN |
| `peerhost status` | Query SQLite → print node_id, site count, peer count |
| `peerhost stop` | Stub — "Phase 4" message |

## Request Flow

```
Browser → GET http://myshop.local:8080/index.html
              │
              ▼
        Axum fallback handler (serve_file)
              │
        path safety (no .., no symlink escape via canonicalize)
              │
        fs::read → ETag check → 304 or full response
              │
        CompressionLayer gzips text (html/css/js/json/svg)
              │
        Content-Type + ETag + security headers
```

## Persistent State

```
~/.peerhost/
├── peerhost.db     SQLite WAL — node_id, config, sites, peers
├── ca.pem          CA cert for TLS (generated once, reused forever)
├── ca-key.pem      CA private key
└── certs/{name}/   Per-site TLS cert + key (regenerated each run)
```

## Known Issues to Fix Before Sprint 2

| Issue | Fix |
|-------|-----|
| `mime_guess` in Cargo.toml but unused | Remove the dep |
| `quinn` missing from Cargo.toml | Add `quinn = "0.11"` at Sprint 2 Phase 7 |
| `peerhost publish` hardcodes port 8080 | Use `app_config.default_port` |
| No integration tests exist | Create `tests/integration/` in Sprint 2 |

## What's Next

- **Sprint 2** — `src/storage/` + `src/sync/` (all stubs): chunks, manifest, GC, QUIC/TCP sync, replication, fallback serving. **Add `quinn` dep first.**
- **Sprint 3** — `src/gui/` + `src/watcher/` (stubs): web dashboard, live reload
- **Sprint 4** — service mode, installers, CI/CD, security hardening
