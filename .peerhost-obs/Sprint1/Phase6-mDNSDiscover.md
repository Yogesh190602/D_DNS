---
type: task
status: pending
sprint: 1
phase: 6
depends_on:
  - Phase5-mDNSRegister
unlocks:
  - Sprint2/Phase9-PeerManager
---

# Phase 6 — mDNS Peer Discovery

**Depends on: Phase 5 complete.**

---

## Goal

Browse the LAN for other PeerHost nodes and maintain a live peer list. Basis for all peer sync in Sprint 2.

---

## Files to Create / Modify

| File | Action | Purpose |
|------|--------|---------|
| `src/mdns/discover.rs` | IMPLEMENT | Browse _peerhost._tcp, maintain peer list |
| `src/mdns/resolver.rs` | IMPLEMENT | Resolve site name → IP(s) |
| `src/main.rs` | MODIFY | Start discovery task after server starts |

---

## Checklist

- [ ] Browse `_peerhost._tcp.local.` continuously in background tokio task
- [ ] Peer list: `HashMap<NodeId, PeerInfo>` with ip, port, role, sites, last_seen
- [ ] Emit events when peers join or leave (use tokio broadcast channel)
- [ ] `resolve(site_name) -> Vec<IpAddr>` — given "myshop", return IPs of nodes hosting it
- [ ] Startup banner shows peer count: `Peers: N nodes discovered`
- [ ] `peerhost peers` command outputs peer table (see Appendix E of plan)

---

## Build Check

```bash
cargo build
cargo run -- peers
# If another PeerHost instance is running on LAN, it should appear in the list
```
