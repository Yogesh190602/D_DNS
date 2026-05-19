---
type: task
status: pending
sprint: 3
phase: 2
depends_on:
  - Phase1-DashboardAPI
unlocks:
  - Phase3-FileWatcher
---

# Phase 2 — Dashboard Frontend

---

## Goal

Plain HTML + vanilla JS + CSS web app. No npm, no build step, no framework. Embedded into the binary later.

---

## Files

| File | Action |
|------|--------|
| `src/gui/assets/index.html` | IMPLEMENT |
| `src/gui/assets/publish.html` | IMPLEMENT |
| `src/gui/assets/browse.html` | IMPLEMENT |
| `src/gui/assets/style.css` | IMPLEMENT |
| `src/gui/assets/app.js` | IMPLEMENT |

---

## Checklist

**index.html** (main dashboard):
- [ ] Header: PeerHost logo, node role badge (Publisher/Mirror), node ID (short), uptime
- [ ] Stats row: sites hosted, sites mirrored, peers connected, storage used/limit
- [ ] Sites table with correct columns for publisher vs mirror view
- [ ] "Publish new site" and "Join as Mirror" buttons

**publish.html**:
- [ ] Drag-and-drop zone for website folder
- [ ] Site name input with `.local` suffix preview
- [ ] Publish button → progress → success with URL

**browse.html**:
- [ ] Cards for ALL sites on LAN (from `/api/network/sites`)
- [ ] Auto-refresh every 10 seconds
- [ ] Search/filter bar

**style.css**:
- [ ] System font stack, light theme, max-width 900px centered
- [ ] Role accent colors: blue=publisher, green=mirror
- [ ] Responsive (works on phones on same WiFi)

**app.js**:
- [ ] Fetch all API endpoints, update DOM
- [ ] Auto-refresh status + peers every 5 seconds
- [ ] File upload handling for drag-and-drop
- [ ] Hash-based routing: `#/`, `#/publish`, `#/browse`

---

## Build Check

```bash
cargo build
# Serve assets directly from filesystem (debug mode)
# Open http://localhost:9090 → dashboard loads and shows data
```
