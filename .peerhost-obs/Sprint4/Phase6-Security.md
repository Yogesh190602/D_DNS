---
type: task
status: pending
sprint: 4
phase: 6
depends_on:
  - Phase4-ErrorHandling
  - Phase3-CrossPlatform
unlocks: []
---

# Phase 6 — Security Hardening

---

## Goal

Audit and harden all security surfaces before public release.

---

## Checklist

- [ ] GUI dashboard binds to `127.0.0.1` only (never `0.0.0.0`)
- [ ] Path traversal prevention: sanitize all file paths, reject `../` and absolute paths in requests
- [ ] No directory traversal from site serving: only serve files within the registered site directory
- [ ] Content-Security-Policy headers on served sites
- [ ] Rate limiting: max requests/second per client IP
- [ ] QUIC/TCP sync: verify peer certs against shared CA when TLS enabled
- [ ] Manifest signing: publisher signs manifests with node key; mirrors verify before serving
- [ ] Mirror nodes only accept SITE_UPDATED from verified `publisher_node_id`
- [ ] Reject manifest updates from non-origin nodes
- [ ] No secrets (node key, CA key) logged or exposed via API

---

## Build Check

```bash
cargo build
cargo clippy -- -D warnings
cargo test
# All tests pass with no security warnings
```

---

## Sprint 4 Complete ✓

When all phases are checked, PeerHost is release-ready. Tag `v0.1.0` and run the CI/CD pipeline.
