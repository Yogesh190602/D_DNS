---
type: task
status: pending
sprint: 1
phase: 5
depends_on:
  - Phase4-Network
unlocks:
  - Phase6-mDNSDiscover
---

# Phase 5 — mDNS Name Registration

**Depends on: Phase 4 complete.**

---

## Goal

Register `myshop.local` via mDNS so any device on the LAN can reach the site by name instead of IP.

---

## Files to Create / Modify

| File | Action | Purpose |
|------|--------|---------|
| `src/mdns/mod.rs` | IMPLEMENT | Module exports |
| `src/mdns/register.rs` | IMPLEMENT | DNS-SD service registration + A record |
| `src/server/mod.rs` | MODIFY | Start mDNS registration after server starts |

---

## Checklist

- [ ] Register `_peerhost._tcp.local.` service with site name
- [ ] TXT records: `path=/`, `version=1`, `port=<port>`, `node_id=<uuid>`, `role=publisher`, `site_hash=<hash>`
- [ ] Also register `<sitename>.local` A record pointing to LAN IP
- [ ] Handle name conflicts: warn user, suggest `myshop-2.local`
- [ ] Clean unregistration on shutdown (CTRL+C)
- [ ] **Fallback**: if mDNS fails (permissions, corporate network), log warning and continue — never crash

---

## Build Check

```bash
cargo build
cargo run -- serve tests/fixtures/sample-site --name test
# On another device on same LAN: http://test.local:8080 → should load
# Or use: avahi-browse _peerhost._tcp --resolve (Linux) to verify registration
```
