---
type: task
status: pending
sprint: 2
phase: 8
depends_on:
  - Phase7-Transport
unlocks:
  - Phase9-PeerManager
---

# Phase 8 — Sync Protocol Messages

---

## Goal

Define all message types for the peer sync protocol. Transport-agnostic JSON with 4-byte length prefix.

---

## Files

| File | Action |
|------|--------|
| `src/sync/protocol.rs` | IMPLEMENT |

---

## Message Types to Implement

```
HELLO          — node_id, version, role, sites list
WANT_CHUNKS    — site_name, [hash...]
HAVE_CHUNKS    — site_name, [hash...]
CHUNK_DATA     — hash, data bytes
MANIFEST_REQUEST — site_name
MANIFEST_RESPONSE — full manifest JSON
PEER_LIST      — gossip: share known peers
SITE_UPDATED   — site_name, new_root_hash, new_version
SITE_DELETED   — site_name, publisher_node_id
STORAGE_STATUS — available_bytes, used_bytes
PING / PONG
```

---

## Checklist

- [ ] `SyncMessage` enum with all variants above
- [ ] `serde::Serialize/Deserialize` on all message types
- [ ] `encode(msg) -> Vec<u8>` — 4-byte length prefix + JSON body
- [ ] `decode(bytes) -> Result<SyncMessage>` — parse length prefix + JSON
- [ ] Unit tests for round-trip encode/decode of each variant

---

## Build Check

```bash
cargo build && cargo test -- sync::protocol
```
