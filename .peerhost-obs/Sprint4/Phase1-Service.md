---
type: task
status: pending
sprint: 4
phase: 1
depends_on:
  - Sprint3 complete
unlocks:
  - Phase2-Installers
---

# Phase 1 — System Service Support

---

## Goal

`peerhost install-service` sets up an auto-start background service on Linux, macOS, and Windows.

---

## Files

| File | Action |
|------|--------|
| `scripts/peerhost.service` | CREATE |
| `src/main.rs` | MODIFY |

---

## Checklist

**Linux (systemd)**:
- [ ] `peerhost.service` template file (see plan Task 4.1 for content)
- [ ] `peerhost install-service --mode serve` → copies binary, creates service, enables it
- [ ] `peerhost install-service --mode join` → mirror mode service
- [ ] `peerhost uninstall-service` → removes service

**macOS (launchd)**:
- [ ] `com.peerhost.agent.plist` LaunchAgent template
- [ ] `install-service` installs to `~/Library/LaunchAgents/`

**Windows**:
- [ ] `sc.exe` registration or Startup folder shortcut

---

## Build Check

```bash
cargo build
peerhost install-service --mode serve
# Linux: systemctl status peerhost → active
# macOS: launchctl list | grep peerhost → running
```
