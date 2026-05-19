---
type: task
status: pending
sprint: 4
phase: 4
depends_on:
  - Sprint3 complete
unlocks:
  - Phase6-Security
---

# Phase 4 — Error Handling + Edge Cases

---

## Goal

All error conditions handled gracefully — no panics, no crashes, helpful user messages.

---

## Checklist

- [ ] Port in use → try next port, print: `Port 8080 in use, using 8081`
- [ ] mDNS name conflict → warn, suggest `myshop-2`, offer `--force`
- [ ] mDNS unavailable → log warning, continue with IP:port mode, print: `mDNS unavailable. Site at http://192.168.x.x:8080`
- [ ] No network interface → serve on localhost, warn user
- [ ] Port 443 permission denied → fall back to 8443, explain to user
- [ ] Large site (> 1GB) → warn, suggest optimization
- [ ] Symlinks in site dir → follow (configurable)
- [ ] Unicode filenames → handle correctly on all platforms
- [ ] Mirror storage full → stop accepting replicas, send STORAGE_STATUS to peers, log warning
- [ ] QUIC blocked → fall back to TCP, log once (not on every connection attempt)
- [ ] Invalid data from peer → reject, log, don't crash
- [ ] Two publishers claim same site name → first wins (lowest created_at), second gets clear error

---

## Build Check

```bash
cargo build
cargo test -- integration
# All edge case tests pass
```
