---
type: task
status: pending
sprint: 2
phase: 4
depends_on:
  - Phase3-ChunkStore
unlocks:
  - Phase5-GC
---

# Phase 4 — Site Manifest

---

## Goal

Build and persist site manifests (name, version, file→chunk mappings) in SQLite + exportable as JSON.

---

## Files

| File | Action |
|------|--------|
| `src/storage/manifest.rs` | IMPLEMENT |

---

## Checklist

- [ ] `publish(directory, name) -> Result<SiteManifest>`:
  1. Walk directory, apply ignore rules
  2. Chunk each file, store chunks
  3. Record file→chunks in `file_chunks` table
  4. Generate manifest JSON (see plan Task 2.4 for exact structure)
  5. Hash the manifest itself (root_hash)
  6. Save to `sites` table
- [ ] `resolve(site_name, file_path) -> Result<(Vec<u8>, MimeType)>`:
  1. Query SQLite for site
  2. Find file, read + concat all chunks
  3. Return assembled bytes + MIME type
- [ ] Manifest version incremented on each republish
- [ ] `publisher_node_id` set to local `node_id` from config

---

## Build Check

```bash
cargo build && cargo test -- storage::manifest
```
