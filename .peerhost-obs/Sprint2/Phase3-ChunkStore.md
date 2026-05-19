---
type: task
status: pending
sprint: 2
phase: 3
depends_on:
  - Phase2-Chunker
unlocks:
  - Phase4-Manifest
---

# Phase 3 — Chunk Store

---

## Goal

On-disk content-addressed store at `~/.peerhost/chunks/<xx>/<fullhash>`.

---

## Files

| File | Action |
|------|--------|
| `src/storage/store.rs` | IMPLEMENT |

---

## API to Implement

```rust
put(hash, data) -> Result<()>      // write if not exists, increment ref_count
get(hash) -> Result<Vec<u8>>       // read + verify hash on read
has(hash) -> bool
list() -> Vec<String>
delete(hash) -> Result<()>
size() -> u64                      // total storage bytes used
```

---

## Checklist

- [ ] Directory layout: `~/.peerhost/chunks/<first-2-chars>/<full-hash>`
- [ ] `put` is idempotent — skip write if chunk already exists, still increment ref_count in SQLite
- [ ] `get` verifies SHA-256 on read (data integrity)
- [ ] Storage limit enforcement for mirror nodes (reject if `storage_limit` would be exceeded)
- [ ] ref_count tracked in SQLite `chunks` table

---

## Build Check

```bash
cargo build && cargo test -- storage::store
```
