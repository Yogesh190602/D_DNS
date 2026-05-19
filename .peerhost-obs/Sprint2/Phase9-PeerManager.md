---
type: task
status: pending
sprint: 2
phase: 9
depends_on:
  - Phase8-Protocol
  - Sprint1/Phase6-mDNSDiscover
unlocks:
  - Phase10-Replicator
---

# Phase 9 — Peer Manager

---

## Goal

Maintain a live map of known peers, handle connections, health checks, and reconnect with backoff.

---

## Files

| File | Action |
|------|--------|
| `src/sync/peer_manager.rs` | IMPLEMENT |

---

## Checklist

- [ ] `PeerManager` with `HashMap<NodeId, PeerInfo>`
- [ ] `PeerInfo`: node_id, ip, sync_port, http_port, role, sites, last_seen, transport, status, available_storage
- [ ] On mDNS peer discovery: open connection (QUIC→TCP), send HELLO, receive HELLO, compare site lists
- [ ] Health check: ping every 30s, mark disconnected after 3 missed pongs
- [ ] Reconnect on disconnect: exponential backoff (1s→2s→4s→8s, max 60s)
- [ ] Persist peer info to SQLite `peers` table
- [ ] `peerhost peers` command reads from this manager

---

## Build Check

```bash
cargo build && cargo test -- sync::peer_manager
```
