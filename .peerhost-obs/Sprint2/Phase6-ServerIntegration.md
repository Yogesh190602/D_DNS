---
type: task
status: pending
sprint: 2
phase: 6
depends_on:
  - Phase5-GC
unlocks:
  - Phase7-Transport
---

# Phase 6 — Storage ↔ Server Integration

---

## Goal

Publisher nodes serve files from disk. Mirror nodes serve files assembled from the chunk store.

---

## Files

| File | Action |
|------|--------|
| `src/server/static_files.rs` | MODIFY |
| `src/server/mod.rs` | MODIFY |

---

## Checklist

- [ ] **Publisher path**: HTTP request → read file directly from `site.directory` (no chunk overhead)
- [ ] **Mirror path**: HTTP request → `manifest::resolve(site_name, path)` → assemble chunks → respond
- [ ] Route selection based on `site.is_origin` flag in SQLite
- [ ] Both paths return same response format (same MIME, headers, ETag)
- [ ] `peerhost serve` now calls `manifest::publish(dir, name)` to create the manifest in DB

---

## Build Check

```bash
cargo build
cargo run -- serve tests/fixtures/sample-site --name test
# curl http://localhost:8080/ → HTML loads
# curl http://localhost:8080/style.css → CSS loads
```
