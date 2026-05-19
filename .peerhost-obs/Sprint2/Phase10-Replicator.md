---
type: task
status: pending
sprint: 2
phase: 10
depends_on:
  - Phase9-PeerManager
unlocks:
  - Phase11-Fallback
---

# Phase 10 — Replicator

---

## Goal

Push site chunks to peers when publishing. Pull missing chunks from peers when joining. Enforce replication_factor.

---

## Files

| File | Action |
|------|--------|
| `src/sync/replicator.rs` | IMPLEMENT |

---

## Checklist

- [ ] On publish: announce SITE_UPDATED to all peers → peers request manifest → peers send WANT_CHUNKS → respond with CHUNK_DATA
- [ ] On new peer connect: exchange HELLO → offer sites they don't have → request sites we don't have
- [ ] `peerhost join` mode: mirror requests ALL sites from all publishers up to storage limit
- [ ] Replication policy: each site on at least `replication_factor` nodes; prefer peers with most available storage
- [ ] Conflict resolution: reject SITE_UPDATED from non-publisher nodes (verify `publisher_node_id`)
- [ ] On SITE_DELETED: remove local replica if not origin, trigger GC
- [ ] Bandwidth limiting (configurable max sync speed)

---

## Build Check

```bash
cargo build
# Two-machine test: publish on A → B should receive chunks automatically
```
