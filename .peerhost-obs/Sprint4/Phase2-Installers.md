---
type: task
status: pending
sprint: 4
phase: 2
depends_on:
  - Phase1-Service
unlocks:
  - Phase3-CrossPlatform
---

# Phase 2 — Installer Scripts

---

## Files

| File | Action |
|------|--------|
| `scripts/install.sh` | CREATE |
| `scripts/install.ps1` | CREATE |

---

## Checklist

**install.sh** (Linux + macOS):
- [ ] Detect OS and architecture
- [ ] Download correct binary from GitHub Releases
- [ ] Move to `/usr/local/bin/peerhost`, make executable
- [ ] Optionally install as service (prompts user)
- [ ] Print success message with quick-start commands
- [ ] Usage: `curl -sSL https://peerhost.dev/install.sh | bash`

**install.ps1** (Windows):
- [ ] Download `.exe` for Windows x64
- [ ] Move to Program Files
- [ ] Add to PATH
- [ ] Optionally install as service

---

## Build Check

```bash
bash scripts/install.sh  # dry-run or test against local binary
```
