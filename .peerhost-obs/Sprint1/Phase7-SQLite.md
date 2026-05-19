---
type: task
status: pending
sprint: 1
phase: 7
depends_on:
  - Phase1-ProjectSetup
unlocks:
  - Phase8-Config
---

# Phase 7 — SQLite Database

**Depends on: Phase 1 complete. Can be done in parallel with Phases 2–6.**

---

## Goal

Set up the SQLite metadata store at `~/.peerhost/peerhost.db` with the full schema. This replaces any JSON file usage.

---

## Files to Create / Modify

| File | Action | Purpose |
|------|--------|---------|
| `src/db.rs` | IMPLEMENT | Schema creation, connection, queries |

---

## Schema

Tables: `config`, `sites`, `peers`, `chunks`, `file_chunks`  
Full schema is in PEERHOST_PLAN_V2.md Task 1.7.

---

## Checklist

- [ ] Auto-create `~/.peerhost/` directory on first run
- [ ] Auto-create database and all 5 tables if they don't exist (idempotent)
- [ ] Generate `node_id` (UUID v4) on first run, persist in `config` table
- [ ] Default config values inserted on first run (see Task 1.8 in plan for defaults)
- [ ] `Db::open() -> Result<Db>` — opens connection, runs migrations
- [ ] Basic CRUD: `insert_site`, `get_site`, `list_sites`, `delete_site`
- [ ] Basic peer CRUD: `upsert_peer`, `list_peers`, `delete_peer`
- [ ] Connection uses WAL mode for concurrent read performance

---

## Build Check

```bash
cargo build
cargo test -- db
# Run the binary once: ls ~/.peerhost/ → peerhost.db should exist
```
