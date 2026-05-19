---
type: task
status: pending
sprint: 1
phase: 9
depends_on:
  - Phase3-StaticServer
  - Phase8-Config
unlocks:
  - Sprint2/Phase1-Ignore
---

# Phase 9 — Self-Signed TLS (opt-in)

**Depends on: Phase 3 and Phase 8 complete. Final phase of Sprint 1.**

---

## Goal

Enable HTTPS via `--tls` flag using auto-generated self-signed certificates. No OpenSSL dependency — rcgen + rustls only.

---

## Files to Create / Modify

| File | Action | Purpose |
|------|--------|---------|
| `src/server/tls.rs` | IMPLEMENT | CA cert generation, site cert generation, axum-server TLS |
| `src/server/mod.rs` | MODIFY | Conditionally start TLS server if `--tls` flag set |

---

## Checklist

- [ ] Only activated when `--tls` flag is passed
- [ ] On first TLS use: generate self-signed CA cert, store at `~/.peerhost/ca.pem` + `ca-key.pem`
- [ ] Per-site cert with SAN entries: `<sitename>.local`, current LAN IP, `localhost`
- [ ] Store site certs at `~/.peerhost/certs/<sitename>/`
- [ ] axum-server serves HTTPS using rustls with the generated cert
- [ ] Regenerate cert if LAN IP has changed since last cert was generated
- [ ] Print one-time message about importing ca.pem into browser
- [ ] HTTPS server binds to TLS port (default 8443 from config)

---

## Build Check

```bash
cargo build
cargo run -- serve tests/fixtures/sample-site --name test --tls
# https://localhost:8443 → loads (cert warning expected)
# curl -k https://localhost:8443/ → should return HTML
```

---

## Sprint 1 Complete ✓

When this phase is checked off, run the full Sprint 1 deliverable checklist in `path.md`.
