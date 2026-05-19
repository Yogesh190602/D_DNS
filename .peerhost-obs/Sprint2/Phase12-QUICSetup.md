---
type: task
status: pending
sprint: 2
phase: 12
depends_on:
  - Phase11-Fallback
unlocks:
  - Sprint3/Phase1-DashboardAPI
---

# Phase 12 — QUIC + TCP Listeners

---

## Goal

Wire up the actual network listeners so nodes can accept incoming peer connections.

---

## Files

| File | Action |
|------|--------|
| `src/sync/mod.rs` | IMPLEMENT |
| `src/main.rs` | MODIFY |

---

## Checklist

- [ ] QUIC listener on UDP 4433 (quinn) — accepts incoming peer connections
- [ ] TCP listener on TCP 4434 (tokio) — fallback for blocked UDP networks
- [ ] Both ports registered in mDNS TXT record: `quic_port=4433`, `tcp_port=4434`
- [ ] Incoming connections routed to PeerManager
- [ ] Both listeners start automatically on `peerhost serve` and `peerhost join`

---

## Build Check

```bash
cargo build && cargo test -- integration
# Full Sprint 2 deliverable checklist in path.md must pass
```

---

## Sprint 2 Complete ✓

When this phase is checked, run the full Sprint 2 deliverable checklist in `path.md`.
