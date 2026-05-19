---
type: task
status: pending
sprint: 4
phase: 3
depends_on:
  - Phase2-Installers
unlocks:
  - Phase6-Security
---

# Phase 3 — Cross-Platform CI/CD

---

## Files

| File | Action |
|------|--------|
| `.github/workflows/release.yml` | CREATE |

---

## Build Targets

| Target | Platform |
|--------|----------|
| `x86_64-unknown-linux-gnu` | Linux x64 |
| `x86_64-unknown-linux-musl` | Linux x64 static |
| `aarch64-unknown-linux-gnu` | Linux ARM64 (Raspberry Pi) |
| `x86_64-apple-darwin` | macOS Intel |
| `aarch64-apple-darwin` | macOS Apple Silicon |
| `x86_64-pc-windows-msvc` | Windows x64 |

---

## Checklist

- [ ] GitHub Actions workflow triggered on git tag push (`v*`)
- [ ] Builds all 6 targets in parallel
- [ ] Each binary < 10MB (release profile: `opt-level=z`, `lto=true`, `strip=true`)
- [ ] Uploads all binaries as GitHub Release assets
- [ ] Release notes auto-generated from tag message

---

## Build Check

```bash
cargo build --release --target x86_64-unknown-linux-musl
ls -lh target/x86_64-unknown-linux-musl/release/peerhost  # < 10MB
```
