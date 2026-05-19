---
type: task
status: pending
sprint: 2
phase: 1
depends_on:
  - Sprint1 complete
unlocks:
  - Phase2-Chunker
---

# Phase 1 — File Ignore Patterns

---

## Goal

Parse `.peerhostignore` (gitignore syntax) and apply default ignore patterns during site publishing.

---

## Files

| File | Action |
|------|--------|
| `src/storage/ignore.rs` | IMPLEMENT |

---

## Default Patterns (always applied)

```
.git/  .gitignore  .DS_Store  Thumbs.db  node_modules/  __pycache__/
*.pyc  .env  .env.*  *.swp  *.swo  *~  .idea/  .vscode/  *.log
.peerhost/  .peerhostignore
```

---

## Checklist

- [ ] `IgnoreRules::load(dir) -> IgnoreRules` — loads `.peerhostignore` from dir + defaults
- [ ] `IgnoreRules::is_ignored(path) -> bool` — gitignore pattern matching
- [ ] Default patterns always applied regardless of `.peerhostignore`
- [ ] Works correctly with subdirectory paths

---

## Build Check

```bash
cargo build && cargo test -- storage::ignore
```
