---
type: task
status: pending
sprint: 2
phase: 5
depends_on:
  - Phase4-Manifest
unlocks:
  - Phase6-ServerIntegration
---

# Phase 5 — Garbage Collection

---

## Goal

Clean up orphaned chunks after site deletion or update.

---

## Files

| File | Action |
|------|--------|
| `src/storage/gc.rs` | IMPLEMENT |

---

## Checklist

- [ ] `gc_run(db, store) -> Result<u64>` — returns bytes reclaimed
- [ ] Algorithm: all referenced hashes from `file_chunks` → diff with on-disk store → delete orphans
- [ ] Update `ref_count` in SQLite `chunks` table after deletion
- [ ] Triggered: after site delete, after site update, on `peerhost gc` command, every 1 hour (tokio interval)
- [ ] Logs: `GC complete: removed N chunks, reclaimed X MB`

---

## Build Check

```bash
cargo build && cargo test -- storage::gc
```
