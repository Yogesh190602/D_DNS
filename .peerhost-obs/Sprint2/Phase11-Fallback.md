---
type: task
status: pending
sprint: 2
phase: 11
depends_on:
  - Phase10-Replicator
unlocks:
  - Phase12-QUICSetup
---

# Phase 11 — Fallback Serving

---

## Goal

When a site's original publisher goes offline, mirror nodes take over serving automatically.

---

## Files

| File | Action |
|------|--------|
| `src/sync/fallback.rs` | IMPLEMENT |

---

## Checklist

- [ ] When publisher goes offline (peer_manager health check fails):
  - [ ] If this node has the site replicated → start serving it from chunk store
  - [ ] Update mDNS record so `myshop.local` resolves to this node
- [ ] When publisher comes back online:
  - [ ] Detect via mDNS
  - [ ] Pull any newer version if available
  - [ ] Remove fallback mDNS record, let origin resume primary
- [ ] Fallback state tracked in DB (so it survives restarts)

---

## Build Check

```bash
cargo build
# Integration test: publish on A, replicate to B, kill A → B serves site
```
