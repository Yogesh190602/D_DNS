---
type: planning
status: active
sprint: 1
---

# Sprint 1 — Phase 1: Core Server + CLI (Week 1–3)

> **Read this before writing a single line of code.**
> This is the execution checklist. Check off each phase as it completes.

---

## Sprint Goal

Run one command → website live at `http://myshop.local` → any device on LAN can access it.

---

## Execution Order (Sequential — do not skip)

### Week 1: HTTP Server + CLI

- [x] **Phase 1** `Cargo.toml, src/` — Project setup, workspace structure, all deps
- [x] **Phase 2** `src/cli.rs, src/main.rs` — CLI interface with all commands (clap derive)
- [x] **Phase 3** `src/server/` — Static file HTTP server (axum, MIME, caching, compression)
- [x] **Phase 4** `src/utils/network.rs` — LAN IP detection, port availability

> Build check: `cargo build` must pass after each phase.

---

### Week 2: mDNS + Configuration

- [x] **Phase 5** `src/mdns/register.rs` — mDNS name registration (_peerhost._tcp) *(depends on: Phase 4)*
- [x] **Phase 6** `src/mdns/discover.rs` — mDNS peer discovery *(depends on: Phase 5)*
- [x] **Phase 7** `src/db.rs` — SQLite schema, auto-create, node_id generation *(depends on: Phase 1)*
- [x] **Phase 8** `src/config.rs` — Config from SQLite + CLI override *(depends on: Phase 7)*

> Build check: `cargo build` must pass.

---

### Week 3: TLS

- [x] **Phase 9** `src/server/tls.rs` — Self-signed TLS via rcgen + rustls *(depends on: Phase 3, Phase 8)*

> Build check: `cargo build && cargo test` must pass.

---

## Phase 1 Deliverable Checklist

After all phases above are checked:

- [ ] `peerhost serve ./test-site --name test` starts successfully
- [ ] Browser on another LAN device opens `http://test.local:8080` and loads the site
- [ ] `peerhost serve ./test-site --name test --tls` works at port 8443
- [ ] CTRL+C triggers graceful shutdown and mDNS unregistration
- [ ] Port-in-use → auto-selects next available port

---

## Dependency Graph

```
Phase 1 (Setup)
    │
    ├──► Phase 2 (CLI)
    │        │
    │        └──► Phase 3 (Server) ──► Phase 9 (TLS)
    │                   │
    │                   └──► Phase 4 (Network) ──► Phase 5 (mDNS Register)
    │                                                       │
    │                                               Phase 6 (mDNS Discover)
    │
    └──► Phase 7 (SQLite) ──► Phase 8 (Config) ──► Phase 9 (TLS)
```
