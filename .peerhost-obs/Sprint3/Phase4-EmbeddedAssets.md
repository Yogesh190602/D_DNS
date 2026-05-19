---
type: task
status: pending
sprint: 3
phase: 4
depends_on:
  - Phase3-FileWatcher
unlocks:
  - Sprint4/Phase1-Service
---

# Phase 4 — Embedded Assets

---

## Goal

Compile all dashboard files into the binary using rust-embed. Zero external files needed at runtime.

---

## Files

| File | Action |
|------|--------|
| `src/gui/mod.rs` | IMPLEMENT |

---

## Checklist

- [ ] `#[derive(RustEmbed)] #[folder = "src/gui/assets/"]` struct for all assets
- [ ] In debug mode: serve from filesystem directly (faster dev iteration)
- [ ] In release mode: serve from embedded binary
- [ ] Routes:
  - `GET /` → `index.html`
  - `GET /publish` → `publish.html`
  - `GET /browse` → `browse.html`
  - `GET /assets/*` → static CSS/JS
  - `GET /api/*` → API handlers
- [ ] GUI server starts as a separate tokio task
- [ ] Correct Content-Type headers for all embedded file types

---

## Build Check

```bash
cargo build --release
# Single binary: file target/release/peerhost
# ls -lh target/release/peerhost  → should be under 10MB
cargo run --release -- serve tests/fixtures/sample-site --name test
# http://localhost:9090 → dashboard loads from embedded assets
```

---

## Sprint 3 Complete ✓

When this phase is checked, run the full Sprint 3 deliverable checklist in `path.md`.
