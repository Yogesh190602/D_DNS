---
type: task
status: pending
sprint: 2
phase: 2
depends_on:
  - Phase1-Ignore
unlocks:
  - Phase3-ChunkStore
---

# Phase 2 — File Chunker

---

## Goal

Split files into fixed-size 64KB chunks and SHA-256 hash each chunk.

---

## Files

| File | Action |
|------|--------|
| `src/storage/chunker.rs` | IMPLEMENT |
| `src/storage/hasher.rs` | IMPLEMENT |

---

## Checklist

- [ ] `chunk_file(path) -> Result<Vec<ChunkInfo>>` — reads file, returns chunks
- [ ] `ChunkInfo { hash: String, size: u64, index: u32 }`
- [ ] Default chunk size: 65536 bytes (64KB), configurable
- [ ] Files smaller than chunk size → single chunk
- [ ] `sha2::Sha256` hash of each chunk, hex-encoded
- [ ] `hasher.rs`: `hash_bytes(data: &[u8]) -> String` utility

---

## Build Check

```bash
cargo build && cargo test -- storage::chunker
```
