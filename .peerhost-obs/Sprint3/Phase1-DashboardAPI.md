---
type: task
status: pending
sprint: 3
phase: 1
depends_on:
  - Sprint2 complete
unlocks:
  - Phase2-Frontend
---

# Phase 1 — Dashboard REST API

---

## Goal

REST API on localhost:9090 that the dashboard frontend and CLI commands (`peerhost status`, `peerhost browse`) use.

---

## Files

| File | Action |
|------|--------|
| `src/gui/api.rs` | IMPLEMENT |
| `src/gui/mod.rs` | MODIFY |

---

## Endpoints (all on port 9090, localhost only)

```
GET  /api/status         — node overview (uptime, role, counts, storage)
GET  /api/sites          — list sites this node hosts/mirrors
POST /api/sites          — publish via multipart upload (zip)
DELETE /api/sites/:name  — unpublish (origin only)
GET  /api/sites/:name    — detailed site info
PUT  /api/sites/:name    — re-publish (update)
GET  /api/peers          — connected peers with latency + transport type
GET  /api/network/sites  — ALL sites visible on LAN
GET  /api/storage        — chunk store stats
POST /api/sites/publish  — publish local directory by path
POST /api/join           — switch to mirror mode
POST /api/gc             — trigger GC, return bytes reclaimed
GET  /api/logs           — last 100 log lines
GET  /api/health         — { status: "ok" }
```

---

## Checklist

- [ ] All endpoints implemented and returning correct JSON
- [ ] GUI port binds to `127.0.0.1:9090` (localhost only — not exposed to LAN)
- [ ] `peerhost status` command wired to `/api/status`
- [ ] `peerhost browse` command wired to `/api/network/sites`
- [ ] Multipart upload → unpack zip → publish site

---

## Build Check

```bash
cargo build
cargo run -- serve tests/fixtures/sample-site --name test
curl http://localhost:9090/api/status  # → JSON response
curl http://localhost:9090/api/health  # → {"status":"ok"}
```
