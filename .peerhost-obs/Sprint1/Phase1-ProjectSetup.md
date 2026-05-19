---
type: task
status: pending
sprint: 1
phase: 1
depends_on: []
unlocks:
  - Phase2-CLI
  - Phase7-SQLite
---

# Phase 1 — Project Setup

**No dependencies. Start here.**

---

## Goal

Initialize the Rust project with all dependencies and the full directory structure from the plan.

---

## Files to Create / Modify

| File | Action | Purpose |
|------|--------|---------|
| `Cargo.toml` | MODIFY | Add all dependencies from Appendix A |
| `src/main.rs` | CREATE | Entry point (stub — just `fn main() {}` for now) |
| `src/cli.rs` | CREATE | Empty module stub |
| `src/config.rs` | CREATE | Empty module stub |
| `src/db.rs` | CREATE | Empty module stub |
| `src/server/mod.rs` | CREATE | Empty module stub |
| `src/server/static_files.rs` | CREATE | Empty module stub |
| `src/server/tls.rs` | CREATE | Empty module stub |
| `src/server/middleware.rs` | CREATE | Empty module stub |
| `src/mdns/mod.rs` | CREATE | Empty module stub |
| `src/mdns/register.rs` | CREATE | Empty module stub |
| `src/mdns/discover.rs` | CREATE | Empty module stub |
| `src/mdns/resolver.rs` | CREATE | Empty module stub |
| `src/storage/mod.rs` | CREATE | Empty module stub |
| `src/storage/chunker.rs` | CREATE | Empty module stub |
| `src/storage/store.rs` | CREATE | Empty module stub |
| `src/storage/manifest.rs` | CREATE | Empty module stub |
| `src/storage/hasher.rs` | CREATE | Empty module stub |
| `src/storage/gc.rs` | CREATE | Empty module stub |
| `src/storage/ignore.rs` | CREATE | Empty module stub |
| `src/sync/mod.rs` | CREATE | Empty module stub |
| `src/sync/protocol.rs` | CREATE | Empty module stub |
| `src/sync/transport.rs` | CREATE | Empty module stub |
| `src/sync/peer_manager.rs` | CREATE | Empty module stub |
| `src/sync/replicator.rs` | CREATE | Empty module stub |
| `src/sync/fallback.rs` | CREATE | Empty module stub |
| `src/watcher/mod.rs` | CREATE | Empty module stub |
| `src/watcher/debounce.rs` | CREATE | Empty module stub |
| `src/gui/mod.rs` | CREATE | Empty module stub |
| `src/gui/api.rs` | CREATE | Empty module stub |
| `src/gui/assets/` | CREATE | Empty dir (index.html placeholder) |
| `src/utils/mod.rs` | CREATE | Empty module stub |
| `src/utils/network.rs` | CREATE | Empty module stub |
| `src/utils/mime.rs` | CREATE | Empty module stub |
| `tests/integration/` | CREATE | Empty dir |
| `tests/fixtures/sample-site/` | CREATE | Sample site: index.html, style.css, logo.png |
| `.gitignore` | CREATE | Standard Rust gitignore |

---

## Checklist

- [ ] `Cargo.toml` has all deps from Appendix A of PEERHOST_PLAN_V2.md
- [ ] `[profile.release]` set: `opt-level="z"`, `lto=true`, `strip=true`, `codegen-units=1`, `panic="abort"`
- [ ] All module stubs created (just `pub mod` declarations in mod.rs files)
- [ ] `tests/fixtures/sample-site/` has a minimal index.html
- [ ] `.gitignore` covers `/target`, `*.db`, `*.pem`

---

## Build Check

```bash
cargo build
# Must compile with zero errors. Warnings are OK at this stage.
```
