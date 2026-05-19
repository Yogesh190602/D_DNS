---
type: planning
status: pending
sprint: 2
---

# Sprint 2 — Phase 2: Peer Discovery + Replication (Week 4–6)

> **Read this after Sprint 1 is fully complete.**

---

## Sprint Goal

Publish on machine A → auto-copies to B and C → turn off A → site still loads from B or C.
Any device can run `peerhost join` to become a mirror node.

---

## Execution Order (Sequential)

### Week 4: Content-Addressed Storage

- [ ] **Phase 1** `src/storage/ignore.rs` — `.peerhostignore` parsing, default patterns *(depends on: Sprint 1 done)*
- [ ] **Phase 2** `src/storage/chunker.rs` — Split files into 64KB chunks, SHA-256 each *(depends on: Phase 1)*
- [ ] **Phase 3** `src/storage/store.rs` — On-disk chunk store at `~/.peerhost/chunks/` *(depends on: Phase 2)*
- [ ] **Phase 4** `src/storage/manifest.rs` — Site manifest: walk dir, chunk files, build JSON *(depends on: Phase 3)*
- [ ] **Phase 5** `src/storage/gc.rs` — Garbage collection for orphaned chunks *(depends on: Phase 4)*
- [ ] **Phase 6** `src/server/ + src/storage/` — Integrate storage with server (publisher=disk, mirror=chunks) *(depends on: Phase 5)*

> Build check: `cargo build && cargo test` must pass.

---

### Week 5–6: Peer Sync Protocol

- [ ] **Phase 7** `src/sync/transport.rs` — Transport abstraction (QUIC + TCP) *(depends on: Phase 6)*
- [ ] **Phase 8** `src/sync/protocol.rs` — Sync protocol messages (HELLO, WANT_CHUNKS, CHUNK_DATA, etc.) *(depends on: Phase 7)*
- [ ] **Phase 9** `src/sync/peer_manager.rs` — Peer map, health checks, reconnect logic *(depends on: Phase 8, Sprint1/Phase6)*
- [ ] **Phase 10** `src/sync/replicator.rs` — Push/pull chunks, join mode replication *(depends on: Phase 9)*
- [ ] **Phase 11** `src/sync/fallback.rs` — Serve replicated sites when origin offline *(depends on: Phase 10)*
- [ ] **Phase 12** `src/sync/` — QUIC (UDP 4433) + TCP (4434) listeners wired up *(depends on: Phase 11)*

> Build check: `cargo build && cargo test` must pass.

---

## Sprint 2 Deliverable Checklist

- [ ] Machine A publishes → Machine B (`peerhost join`) replicates automatically
- [ ] Turn off Machine A → `myshop.local` still loads from Machine B
- [ ] Turn Machine A back on → resumes as primary, Machine B stays as mirror
- [ ] Large site (100MB) → chunking + sync completes correctly
- [ ] QUIC blocked → falls back to TCP, replication still works
- [ ] Mirror storage full → stops replicating, sends STORAGE_STATUS

---

## Dependency Graph

```
Sprint 1 ──► Phase 1 (Ignore)
                  │
             Phase 2 (Chunker)
                  │
             Phase 3 (Store)
                  │
             Phase 4 (Manifest)
                  │
             Phase 5 (GC)
                  │
             Phase 6 (Server Integration)
                  │
             Phase 7 (Transport)
                  │
             Phase 8 (Protocol)
                  │
Sprint1/P6 ──► Phase 9 (PeerManager)
                  │
             Phase 10 (Replicator)
                  │
             Phase 11 (Fallback)
                  │
             Phase 12 (QUIC+TCP wired)
```
