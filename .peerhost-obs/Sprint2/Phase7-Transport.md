---
type: task
status: pending
sprint: 2
phase: 7
depends_on:
  - Phase6-ServerIntegration
unlocks:
  - Phase8-Protocol
---

# Phase 7 — Transport Abstraction

---

## Goal

Abstract QUIC and TCP behind a single `SyncTransport` trait so the sync logic doesn't care which protocol is active.

---

## Files

| File | Action |
|------|--------|
| `src/sync/transport.rs` | IMPLEMENT |

---

## Checklist

- [ ] `SyncTransport` trait: `connect`, `send`, `recv`, `open_stream`
- [ ] `QuicTransport` implementation using `quinn` (UDP port 4433)
- [ ] `TcpTransport` fallback using tokio TCP (port 4434), length-prefixed JSON messages
- [ ] Connection logic: try QUIC first (3s timeout), fall back to TCP
- [ ] Log which transport is active: `[sync] Using QUIC` or `[sync] QUIC unavailable, using TCP`
- [ ] Each node listens on both UDP 4433 and TCP 4434

---

## Build Check

```bash
cargo build && cargo test -- sync::transport
```
