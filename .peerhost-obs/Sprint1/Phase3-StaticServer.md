---
type: task
status: pending
sprint: 1
phase: 3
depends_on:
  - Phase2-CLI
unlocks:
  - Phase4-Network
  - Phase9-TLS
---

# Phase 3 — Static File HTTP Server

**Depends on: Phase 2 complete.**

---

## Goal

Build a working HTTP server that serves a local directory. After this phase, `peerhost serve ./dir --name test` must serve files on localhost:8080.

---

## Files to Create / Modify

| File | Action | Purpose |
|------|--------|---------|
| `src/server/mod.rs` | IMPLEMENT | Axum router, server startup, graceful shutdown |
| `src/server/static_files.rs` | IMPLEMENT | File serving with MIME, ETag, compression, 404 |
| `src/server/middleware.rs` | IMPLEMENT | Security headers, CORS, request logging |
| `src/utils/mime.rs` | IMPLEMENT | MIME type map (html, css, js, png, jpg, svg, woff, pdf, mp4, etc.) |
| `src/main.rs` | MODIFY | Wire `serve` command to `server::start()` |

---

## Checklist

- [ ] Axum router serves files from a given directory path
- [ ] `index.html` served automatically for directory paths (`/` → `index.html`)
- [ ] Clean HTML 404 page for missing files
- [ ] ETag caching: derive from mtime+size, return 304 on match
- [ ] Gzip compression for text files (html, css, js, json, svg) via tower-http
- [ ] Range request support for large files
- [ ] Security headers: `X-Content-Type-Options: nosniff`, `X-Frame-Options: SAMEORIGIN`
- [ ] CORS: allow all origins
- [ ] Bind to `0.0.0.0:<port>`
- [ ] Graceful shutdown on CTRL+C (tokio signal handler)
- [ ] Startup banner printed to terminal (see Appendix E of plan for format)

---

## Build Check

```bash
cargo build
cargo run -- serve tests/fixtures/sample-site --name test
# In browser: http://localhost:8080 → should load index.html
# curl -I http://localhost:8080/ → should show ETag, Content-Type: text/html
```
