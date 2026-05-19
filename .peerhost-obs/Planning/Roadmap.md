---
type: planning
status: active
---

# PeerHost — Project Roadmap

> Single Rust binary. LAN website hosting. Zero dependencies. Zero config.

## Status Legend
- ✅ Complete
- 🔄 Active
- ⬜ Planned

---

## Sprint 1 — Core Server + CLI (Week 1–3) ✅

**Goal:** Run one command → website live at `http://myshop.local` → any LAN device can access it.

| Phase | Area | Status |
|-------|------|--------|
| Phase 1 | Project setup, Cargo.toml, module stubs | ✅ |
| Phase 2 | CLI interface (clap) | ✅ |
| Phase 3 | Static file HTTP server (axum) | ✅ |
| Phase 4 | LAN IP detection, port availability | ✅ |
| Phase 5 | mDNS name registration | ✅ |
| Phase 6 | mDNS peer discovery | ✅ |
| Phase 7 | SQLite schema + setup | ✅ |
| Phase 8 | Configuration (DB + CLI override) | ✅ |
| Phase 9 | Self-signed TLS (opt-in `--tls`) | ✅ |

---

## Sprint 2 — Peer Discovery + Replication (Week 4–6) 🔄

**Goal:** Publish on A → auto-copies to B and C → turn off A → site still loads from B or C.

| Phase | Area | Status |
|-------|------|--------|
| Phase 1 | `.peerhostignore` parsing | ⬜ |
| Phase 2 | File chunker (64KB, SHA-256) | ⬜ |
| Phase 3 | On-disk chunk store | ⬜ |
| Phase 4 | Site manifest (walk dir, chunk files) | ⬜ |
| Phase 5 | Garbage collection | ⬜ |
| Phase 6 | Storage ↔ server integration | ⬜ |
| Phase 7 | Transport abstraction (QUIC + TCP) | ⬜ |
| Phase 8 | Sync protocol messages | ⬜ |
| Phase 9 | Peer manager + health checks | ⬜ |
| Phase 10 | Replicator (push/pull chunks) | ⬜ |
| Phase 11 | Fallback serving when origin offline | ⬜ |
| Phase 12 | QUIC (4433) + TCP (4434) listeners | ⬜ |

---

## Sprint 3 — Web GUI + Site Management (Week 7–8) ⬜

**Goal:** Non-technical users can publish and manage sites through a browser.

| Phase | Area | Status |
|-------|------|--------|
| Phase 1 | Dashboard REST API (localhost:9090) | ⬜ |
| Phase 2 | Dashboard frontend (HTML/CSS/JS) | ⬜ |
| Phase 3 | File watcher + live reload | ⬜ |
| Phase 4 | Embedded assets (rust-embed) | ⬜ |

---

## Sprint 4 — Polish + Release (Week 9–10) ⬜

**Goal:** Single downloadable binary. Works on all platforms. Ready for real users.

| Phase | Area | Status |
|-------|------|--------|
| Phase 1 | System service (systemd/launchd/Windows) | ⬜ |
| Phase 2 | Installer scripts (install.sh, install.ps1) | ⬜ |
| Phase 3 | CI/CD cross-platform builds (6 targets) | ⬜ |
| Phase 4 | Error handling + edge cases | ⬜ |
| Phase 5 | Documentation (README, GETTING_STARTED) | ⬜ |
| Phase 6 | Security hardening | ⬜ |

---

## Post-MVP: Global Access Layer ⬜

Relay server at `relay.peerhost.in` → `myshop.peerhost.in` public internet access via QUIC tunnel.
See PEERHOST_PLAN_V2.md for full spec.
