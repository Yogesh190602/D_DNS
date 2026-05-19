---
type: task
status: pending
sprint: 3
phase: 3
depends_on:
  - Phase2-Frontend
unlocks:
  - Phase4-EmbeddedAssets
---

# Phase 3 — File Watcher + Live Reload

---

## Goal

`--watch` flag enables live reload: edit a file → browser refreshes automatically on all LAN devices.

---

## Files

| File | Action |
|------|--------|
| `src/watcher/mod.rs` | IMPLEMENT |
| `src/watcher/debounce.rs` | IMPLEMENT |
| `src/server/static_files.rs` | MODIFY |

---

## Checklist

- [ ] `notify` crate watches site directory recursively when `--watch` is set
- [ ] On file change: debounce 300ms, re-chunk changed files only, update manifest + increment version
- [ ] Announce SITE_UPDATED to peers after local update
- [ ] SSE endpoint `GET /__peerhost/livereload` — sends empty event on each file change
- [ ] Inject live-reload `<script>` tag into served HTML pages (only when `--watch` active)
- [ ] `debounce.rs`: collect events over 300ms window, deduplicate, ignore `.swp`/`~`/`.tmp` files

---

## Build Check

```bash
cargo build
cargo run -- serve tests/fixtures/sample-site --name test --watch
# Edit tests/fixtures/sample-site/index.html → browser should reload
```
