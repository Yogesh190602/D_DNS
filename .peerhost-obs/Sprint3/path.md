---
type: planning
status: pending
sprint: 3
---

# Sprint 3 — Phase 3: Web GUI + Site Management (Week 7–8)

> **Read this after Sprint 2 is fully complete.**

---

## Sprint Goal

Non-technical users can publish and manage sites through a browser. Anyone can discover all sites on the network.

---

## Execution Order (Sequential)

- [ ] **Phase 1** `src/gui/api.rs` — REST API endpoints (status, sites, peers, network, storage, gc) *(depends on: Sprint 2 done)*
- [ ] **Phase 2** `src/gui/assets/` — Dashboard HTML/CSS/JS (index, publish, browse pages) *(depends on: Phase 1)*
- [ ] **Phase 3** `src/watcher/` — File watcher + live reload SSE injection *(depends on: Phase 2)*
- [ ] **Phase 4** `src/gui/mod.rs` — Embed assets via rust-embed, wire all routes *(depends on: Phase 3)*

> Build check: `cargo build` must pass after each phase.

---

## Sprint 3 Deliverable Checklist

- [ ] `http://localhost:9090` loads dashboard with sites, peers, storage info
- [ ] Dashboard shows node role badge (Publisher / Mirror)
- [ ] Drag-and-drop publish → site goes live
- [ ] Browse page shows every site across all LAN peers
- [ ] Edit file with `--watch` → live reload fires in browser
- [ ] Mirror dashboard shows mirrored sites + storage usage
- [ ] "Join as Mirror" button works

---

## Dependency Graph

```
Sprint 2 ──► Phase 1 (API)
                  │
             Phase 2 (Frontend)
                  │
             Phase 3 (File Watcher)
                  │
             Phase 4 (Embedded Assets)
```
