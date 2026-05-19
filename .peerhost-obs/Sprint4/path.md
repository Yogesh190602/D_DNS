---
type: planning
status: pending
sprint: 4
---

# Sprint 4 — Phase 4: Polish + Release (Week 9–10)

> **Read this after Sprint 3 is fully complete.**

---

## Sprint Goal

Downloadable product. Works on all platforms. Install, run, publish or join. Ready for real users.

---

## Execution Order (can be partially parallelized)

- [ ] **Phase 1** `scripts/peerhost.service, src/` — System service support (systemd/launchd/Windows) *(depends on: Sprint 3 done)*
- [ ] **Phase 2** `scripts/install.sh, scripts/install.ps1` — Installer scripts for Linux/Mac/Windows *(depends on: Phase 1)*
- [ ] **Phase 3** `.github/workflows/` — GitHub Actions CI/CD, cross-platform builds *(depends on: Phase 2)*
- [ ] **Phase 4** `src/` — Error handling + edge cases (port conflict, mDNS conflict, no network) *(parallel with Phase 1–3)*
- [ ] **Phase 5** `README.md, GETTING_STARTED.md` — Documentation *(parallel with Phase 1–4)*
- [ ] **Phase 6** `src/` — Security hardening (GUI localhost-only, path traversal, rate limiting, manifest signing) *(depends on: Phase 4)*

---

## Sprint 4 Deliverable Checklist

- [ ] `peerhost install-service` → survives reboot on Linux/Mac/Windows
- [ ] Binaries built for all 6 platforms (< 10MB each)
- [ ] One-command install: `curl -sSL .../install.sh | bash`
- [ ] Fresh install on clean machine → works out of the box
- [ ] All error cases handled gracefully (port conflict, name conflict, no mDNS, storage full)
- [ ] README has quick-start guide
- [ ] Ready for GitHub release

---

## Dependency Graph

```
Sprint 3 ──► Phase 1 (Service)
                  │
             Phase 2 (Installers) ──► Phase 3 (CI/CD)

             Phase 4 (Errors)  ─ parallel ─────────┐
             Phase 5 (Docs)    ─ parallel ─────────┤
                                                     ▼
                                              Phase 6 (Security)
```
