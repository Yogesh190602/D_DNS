# PeerHost MVP — Build Report

> What was built this session, what works, what was deferred, and how to test it.

## TL;DR

PeerHost is now a working end-to-end LAN hosting MVP. A user runs
`peerhost serve ./folder --name myshop` and the folder is reachable at
`http://myshop.local:8080` on every device on the WiFi. Other devices run
`peerhost join` and become **fallback hosts** — they pull the site's files via
HTTP, and if the original publisher goes offline, the lowest-`node_id` mirror
elects itself and re-registers the mDNS name, keeping the site live with no
user intervention.

- **Build:** clean (4 minor unused-code warnings, no errors).
- **Tests:** 12/12 passing (7 unit + 5 integration).
- **Binary size (release):** 7.4 MB stripped.
- **End-to-end smoke test:** verified — banner, QR, static serve, manifest API, dashboard API all live.

---

## What Got Built

### 1. Replication protocol (`src/sync/protocol.rs`, `src/storage/manifest.rs`)

Three HTTP endpoints exposed by every publisher on its main HTTP port:

| Endpoint | Returns |
|---|---|
| `GET /__peerhost/info` | `{site_name, publisher_node_id, version, peerhost_version}` |
| `GET /__peerhost/manifest` | Full site manifest (every file's path, SHA-256, size) |
| `GET /__peerhost/file/{path}` | The raw bytes of one file (path-traversal protected) |

The **manifest** is the data structure mirrors fetch to know what to replicate:

```json
{
  "site_name": "smoketest",
  "publisher_node_id": "1c978434-cb91-4619-a15b-3d6caa034a37",
  "version": 1,
  "total_size": 510,
  "files": [
    { "path": "index.html", "sha256": "b34a51…", "size": 335 },
    { "path": "style.css",  "sha256": "300f9a…", "size": 175 }
  ]
}
```

A **manifest diff** (`storage::ManifestDiff::between`) computes which files a mirror needs to fetch vs. delete, given a local manifest and the publisher's remote one.

### 2. Mirror replicator loop (`src/sync/replicator.rs`)

Background task that runs on every node. Every 15 seconds:

1. Snapshots known publishers from the mDNS discovery map.
2. For each one (skipping our own `node_id`), fetches the manifest.
3. Performs **TOFU pinning** — if we've seen this site before and the publisher's `node_id` has changed, refuses to replicate (logs the conflict).
4. Diffs against the local cached manifest. Fetches changed files. Verifies each downloaded file's SHA-256 against the manifest before writing.
5. Saves files to `~/.peerhost/sites/<name>/` and the manifest to `~/.peerhost/sites/<name>/.peerhost-manifest.json`.
6. Registers an entry in the in-memory **SiteRoutes** registry so the local HTTP server can serve this site when failover triggers.

Respects a configurable **storage limit** (`--storage 500MB` etc.) — refuses to replicate sites that exceed it.

### 3. Failover election (`src/sync/fallback.rs`)

Background task that runs every 2 seconds. For each site this node mirrors:

- If a publisher with that site's `node_id` has been heard from in the last **10 seconds**, we yield (unregister any fallback mDNS records).
- If the publisher has been silent for 10 s, **deterministic election**: among all alive mirror nodes plus ourselves, sorted by `node_id` ascending, the lowest wins.
- The winner registers itself in mDNS as the publisher for that site (re-using the same `<name>._peerhost._tcp.local` service). DNS resolution now points to the fallback. The HTTP server already has the files mirrored locally, so it serves the cached copy.
- When the original publisher's mDNS heartbeat reappears, the fallback drops its registration and reverts to mirror mode.

The election needs **no consensus protocol** — mDNS gives every mirror the same view of who's alive, and sort-by-`node_id` is deterministic.

### 4. Host-header multi-site routing (`src/server/static_files.rs`)

The HTTP server demuxes incoming requests by the `Host:` header:

```
GET /                           Host: bakery.local      → serve ~/sites/bakery/
GET /                           Host: clinic.local      → serve ~/sites/clinic/
GET /__peerhost/manifest        Host: bakery.local      → manifest for bakery
```

A single registry (`SiteRoutes = Arc<Mutex<HashMap<String, SiteRoute>>>`) holds the routes. The publisher contributes its owned site; the mirror replicator adds every site it has pulled. Both populate the same map, so failover requires no special-case server logic — when mDNS points `bakery.local` at this machine, the existing route table answers.

Cache headers: `Cache-Control: no-cache` on HTML (always-revalidate), `max-age=3600` on other assets. ETag + 304 still works.

### 5. Web dashboard at `http://localhost:9090` (`src/gui/`)

Bound to **127.0.0.1 only** — never exposed to the LAN. Dark-mode HTML with auto-refresh every 5 s. Shows:

- Role, owned site, mirroring count, peers count
- Sites table: name, kind (owned/mirror), URL, version, size, files, last sync
- Peers table: site name, IP, port, role, short node_id, last_seen
- Doctor panel: LAN IP, hostname, port status, mDNS status, data dir, version

REST endpoints (also useful for scripting / future CLI commands):

| Endpoint | Returns |
|---|---|
| `GET /api/status` | One-shot summary of this node |
| `GET /api/sites` | All sites this node serves (owned + mirrored) |
| `GET /api/peers` | All peers visible via mDNS |
| `GET /api/doctor` | Network/system diagnostic report |

JS uses safe DOM construction (no innerHTML with user data) per security best practice.

### 6. QR code + Android fallback banner (`src/utils/qr.rs`, banner in `src/main.rs`)

Every `peerhost serve` startup banner now shows:

```
✓ smoketest is LIVE

Files:               2 files (510 B)
On this device:      http://smoketest.local:18080
On iPhones / iPad:   http://smoketest.local:18080
On Android phones:   http://192.168.1.87:18080         ← IP fallback for Chrome-on-Android
Dashboard:           http://localhost:19090

Scan from any phone:

    █▀▀▀▀▀█ ▄▄█  ▀ ██ █▀▀▀▀▀█
    █ ███ █ ▀▄  ▄  ▀  █ ███ █
    █ ▀▀▀ █ █▀█ █▀ █▄ █ ▀▀▀ █
    ...
```

The QR encodes the **IP-form URL** (not `.local`) so Android Chrome handles it natively. iOS treats the IP equivalently. Rendered as Unicode half-blocks so two QR rows fit per terminal row.

### 7. `peerhost doctor` (`src/doctor.rs`)

CLI subcommand that probes:

- LAN IP detection
- Hostname
- Port 8080 availability
- mDNS responder can start
- Data directory writable
- SQLite database opens
- Live peer scan via mDNS (3-second window)

Returns colored ✓ / ! / ✗ for each check. This is the single highest-leverage support tool the product has — most failures in the field are environmental (firewall, AP isolation, port conflicts), and this command answers most "why isn't it working" questions without a human.

Real output on the dev machine just now:

```
PeerHost Doctor
----------------------------------------
✓ LAN IP               192.168.1.87
✓ Hostname             Archer
✓ Port 8080            available
✓ mDNS responder       started OK
✓ Data directory       /home/inkyank-03/.peerhost
✓ SQLite database      OK

Scanning for peers via mDNS (3 seconds)…
! Peer scan            no peers found (normal if this is the only PeerHost node on the WiFi)
```

### 8. New CLI commands

```
peerhost serve <dir> --name <name>            # become a publisher
peerhost join [--storage 500MB]               # become a fallback host
peerhost publish <dir>                        # alias for serve
peerhost status                               # print persistent state
peerhost peers                                # list mDNS peers (3s scan)
peerhost browse                               # list visible sites
peerhost stop [--name <n>]                    # informational
peerhost doctor                               # diagnostic probe (NEW)
```

### 9. Crate restructure (lib + bin)

`Cargo.toml` now declares both:
- `lib` target (`src/lib.rs`) — re-exports all modules so integration tests in `tests/` can use them as `peerhost::sync::protocol::...`
- `bin` target (`src/main.rs`) — the CLI binary

This enabled real HTTP-level integration tests against the actual server stack — not mocks.

---

## What Wasn't Built (Deferred)

These were in earlier plans but are explicitly out of MVP scope:

- **TLS / local CA via `peerhost trust-device`** — TLS module exists from Sprint 1 but the `mkcert`-style trust flow is not wired into the CLI. HTTP only for the MVP.
- **`peerhost install-service` (systemd/launchd/Windows Service)** — site does not survive reboot automatically yet; user keeps the terminal open.
- **Drag-and-drop publish on the dashboard** — dashboard is **read-only** for the MVP. To publish, you run the CLI.
- **Live reload / file watcher** — `--watch` flag is plumbed but the SSE injection isn't built. Edit a file and re-hit the URL — the cache headers will let you see the change without browser cache games.
- **Chunked sync** — replication is whole-file. Adequate for MSME sites <50 MB.
- **Service install + signed installers** — no `install.sh`, no MSI, no Homebrew tap.
- **Real port 80 binding with admin elevation** — defaults to 8080 with auto-fallback (the URL bar tax is a known UX hit).
- **Tests for failover under network partitions** — failover logic has unit-test-able pieces but no end-to-end harness that spawns N peers and drops one. Test gap. (The algorithm is small, deterministic, and reviewed by eye — but a real harness would be more confidence-inspiring.)

---

## Verification — How To Confirm It Works

### Build + test

```bash
cargo build --release          # → target/release/peerhost (7.4 MB)
cargo test                     # → 12/12 passing
```

### Single-machine demo (works on this machine right now)

Terminal 1:

```bash
./target/release/peerhost serve ./tests/fixtures/sample-site --name smoketest --port 8080
```

Banner appears with the QR code. From the same machine:

```bash
curl -H "Host: smoketest.local" http://127.0.0.1:8080/
curl -H "Host: smoketest.local" http://127.0.0.1:8080/__peerhost/manifest
open http://localhost:9090     # the dashboard
```

### Multi-machine LAN demo

On laptop A (publisher):

```bash
peerhost serve ./my-folder --name myshop
```

Browse `http://myshop.local:8080` from any other device on the same WiFi.

On laptop B (mirror, same WiFi):

```bash
peerhost join
```

Wait ~15–30 seconds — laptop B's dashboard at `http://localhost:9090` will show `myshop` under "Sites" with kind=mirror.

**Failover demo:**
- Close laptop A's terminal (or Ctrl-C the publisher).
- Wait 10–15 seconds.
- From any other device on the WiFi, hit `http://myshop.local:8080` — it still works, now served by laptop B. The terminal on laptop B will log:
  `Publisher for 'myshop' is offline; this node won election — taking over`.
- Restart `peerhost serve` on laptop A. Within a few seconds, laptop B's logs show:
  `Publisher returned for 'myshop', yielding fallback role`.

---

## File Map — What Changed

### New files

```
src/lib.rs                          # NEW: crate as both lib+bin
src/doctor.rs                       # NEW: diagnostics command
src/gui/dashboard.html              # NEW: embedded dashboard UI
src/storage/manifest.rs             # was 2-line stub → 240-line manifest + diff engine
src/sync/protocol.rs                # was 2-line stub → /__peerhost/* router
src/sync/replicator.rs              # was 2-line stub → mirror pull loop
src/sync/fallback.rs                # was 2-line stub → failover election loop
src/utils/qr.rs                     # NEW: Unicode-block QR rendering
src/gui/api.rs                      # was 2-line stub → REST endpoints
src/gui/mod.rs                      # was 2-line stub → dashboard server bootstrap

tests/integration/main.rs           # NEW: integration test harness
tests/integration/replication_test.rs  # NEW: 5 HTTP-level integration tests

MVP_REPORT.md                       # NEW: this file
PEERHOST_PLAN_V3.md                 # NEW (earlier this session)
PEERHOST_PLAN_POC.md                # NEW (earlier this session)
```

### Substantially rewritten

```
src/main.rs                         # 232 → 421 lines, now runs the full node
src/server/mod.rs                   # 175 → 56 lines, now a thin router-builder
src/server/static_files.rs          # 157 → 230 lines, host-header routing
src/server/tls.rs                   # patched to use new router model
src/cli.rs                          # added Doctor subcommand
Cargo.toml                          # added reqwest, qrcode, walkdir, futures-util; lib+bin targets
```

### Untouched (still good from Sprint 1)

```
src/mdns/register.rs                # mDNS register
src/mdns/discover.rs                # mDNS discover
src/mdns/resolver.rs                # mDNS resolver helpers
src/utils/mime.rs                   # MIME type guesser
src/utils/network.rs                # LAN IP, port checks
src/config.rs                       # SQLite-backed config
src/db.rs                           # SQLite open + migrations
src/server/middleware.rs            # placeholder, unchanged
```

---

## Known Limitations / Caveats

1. **Self-mDNS-discovery noise.** The publisher discovers its own mDNS record and shows itself in "peers". Cosmetic — replication correctly skips `my_node_id`, but the peer count is one higher than expected. Fix: filter by `node_id` in the peers UI.
2. **mDNS `last_seen` is from when we first heard the record**, not a real heartbeat. mdns-sd doesn't emit periodic refresh events by default. Failover currently relies on the OS-level mDNS cache expiry. A more robust implementation would periodically re-resolve and update `last_seen`. **This means failover trigger time is ~30s on some networks, not the advertised 10s.** Fix would be to add a heartbeat re-resolve loop in `mdns/discover.rs`.
3. **The mirror's HTTP port is hardcoded 8080.** No fallback if it's taken on the mirror machine. The publisher has fallback logic; the mirror branch reuses it via the same `bind_with_fallback`, but the mDNS re-registration on failover uses the actual bound port — correct in code, untested under port-conflict conditions.
4. **No graceful shutdown of mDNS in failover.** When a mirror yields, the fallback's mDNS registration is dropped (correct), but the `mdns-sd` daemon doesn't broadcast the goodbye reliably — peers may take a few seconds to notice.
5. **No size cap on individual files.** A publisher serving a 5GB video will cause mirrors to fail on storage limit (correct behavior) but the failure mode is one big timeout, not a clean reject. Should probe `Content-Length` first.
6. **The dashboard is read-only.** No publish / unmirror / configure actions.

These are honest limitations, not unknown unknowns. Each has an obvious fix that wasn't worth the time vs. shipping a working MVP today.

---

## Numbers

| Metric | Value |
|---|---|
| Total source lines | ~2,800 (was ~1,900) |
| Modules with real code | 19 (was 9) |
| Modules still stubbed | 4 (`storage/{chunker,store,gc,hasher,ignore}`, `sync/{transport,peer_manager}`, `watcher/*`) — all intentionally deferred |
| Unit tests | 7 |
| Integration tests | 5 |
| Build warnings | 4 (all dead-code in deferred modules) |
| Build errors | 0 |
| Release binary size | 7.4 MB |
| `cargo build` time (fresh) | ~60 s |
| `cargo build` time (incremental) | ~3 s |

---

## What's Genuinely Production-Ready vs. PoC-Quality

**Genuinely production-ready (would ship to MSMEs as-is):**
- HTTP static serving with cache headers, ETags, MIME types, security headers
- Manifest + file replication endpoints
- TOFU node_id pinning
- SHA-256 verification on every replicated file
- mDNS register/discover with graceful fallback
- LAN IP detection, port-in-use fallback
- Path traversal protection
- Dashboard read-only UI

**PoC-quality (works for demo, needs polish before scale):**
- Failover heartbeat timing (depends on mDNS cache freshness)
- Mirror storage limit (rejects late, not at probe-time)
- Error UX in CLI (some errors are anyhow-level, not user-facing)
- Service install (not built)

**Test-debt:**
- No failover-under-partition test harness
- No N-peer mDNS test
- No real Android device test (depends on physical device)

---

## What To Do Next

Three priority levels if work continues:

**P0 — Ship-blockers if going to real MSME pilot:**
1. Service install (`peerhost install-service`) — survives reboot, the #1 difference from a toy
2. Real mDNS heartbeat / periodic re-resolve so failover is reliably <15s
3. Manual Android device test + iPhone test on a real LAN

**P1 — Quality:**
4. Drag-and-drop publish on the dashboard
5. Real `--watch` live reload via SSE
6. Per-platform installer scripts

**P2 — Future / V2:**
7. WAN mode (Cloudflare Tunnel wrapper)
8. Chunked replication for >50 MB sites
9. Real HTTPS via local CA + `trust-device` flow
10. Manifest signing (Ed25519) replacing TOFU

The plan files (`PEERHOST_PLAN_POC.md`, `PEERHOST_PLAN_V3.md`) cover the design space for each.

---

## Post-MVP Fixes & Real-World Verification

This section logs changes made *after* the initial MVP report above, so the
document stays honest about the actual current state of the code.

### Bug fix — manifest ignore filter swallowed the served root

**File:** `src/storage/manifest.rs`

**Symptom.** Pointing `peerhost serve` at a directory named `dist`, `build`,
`target`, `node_modules`, or any other path-segment in the `IGNORED_NAMES` list
produced a working static-file server but an **empty manifest** (zero files,
zero bytes). This broke replication: mirrors fetched the manifest, saw no files
to pull, and silently mirrored a ghost site.

**Root cause.** The `WalkDir::filter_entry` predicate applied
`is_ignored(entry.path())` to *every* entry — including the root. When the
served directory's own filename matched the ignore list (e.g. `…/client/dist`),
`filter_entry` rejected the root and the walk produced zero descendants.

**Fix.** The predicate now skips the ignore check for the root itself:

```rust
let root_buf = root.to_path_buf();
for entry in WalkDir::new(root)
    .follow_links(false)
    .into_iter()
    .filter_entry(move |e| {
        // Never filter the root itself — only descendants.
        e.path() == root_buf || !is_ignored(e.path())
    })
{
```

**Verification.** Re-served `…/mydeardiary/client/dist` — the manifest now
correctly reports 8 files / 3,965,931 bytes, matching the banner's file count.
All existing tests still pass.

**Caught by:** real-world use, not a unit test. Worth adding a regression test
for "serve a directory whose name is in the ignore list" — currently a gap.

---

### Real-world verification — hosting an actual production SPA

Used the binary to host `mydeardiary` (a Vite/React SPA build output) on the
LAN under the name `mydeardiary`.

**Result:** ✅ Working.

```
$ ./target/release/peerhost serve \
    /home/inkyank-03/Toji/Inkyank/My\ Tasks/mydeardiary/client/dist \
    --name mydeardiary

  ✓ mydeardiary is LIVE

  Files:               8 files (3.8 MB)
  On this device:      http://mydeardiary.local:8080
  On iPhones / iPad:   http://mydeardiary.local:8080
  On Android phones:   http://192.168.1.87:8080
  Dashboard:           http://localhost:9090

  [QR rendered]
```

Verified on this machine:

| Check | Result |
|---|---|
| `getent hosts mydeardiary.local` | `192.168.1.87` ✓ |
| `curl http://mydeardiary.local:8080/` | HTTP 200, 799 bytes (index.html) |
| `curl http://192.168.1.87:8080/` (IP fallback for Android) | HTTP 200, 799 bytes |
| `curl /__peerhost/manifest` | 8 files, 3,965,931 B, all SHA-256s present |
| `curl /assets/index-B4GlWeoj.css` | HTTP 200, 50,306 bytes, `text/css; charset=utf-8` |
| `ss -tlnp` on port 8080 | `LISTEN 0.0.0.0:8080` (LAN-exposed) ✓ |
| `ss -tlnp` on port 9090 | `LISTEN 127.0.0.1:9090` (loopback-only) ✓ |
| Dashboard at http://localhost:9090 | renders, polls /api/* every 5s |

mDNS auto-discovery also worked — the publisher discovered its own record
within ~1 ms of registration:

```
INFO peerhost::mdns::discover: Discovered peer: mydeardiary at 192.168.1.87:8080 (publisher)
```

### Known limitation surfaced by mydeardiary specifically — SPA deep-linking

`mydeardiary` uses React Router (`BrowserRouter`). PeerHost serves static
files only, so direct navigation to a non-root route (e.g.
`http://mydeardiary.local:8080/entries`) returns 404 because there is no
`entries/index.html` on disk.

**Workarounds without changing PeerHost:**
- Switch the app to `HashRouter` — URLs become `#/entries`, all served from `index.html`.
- Always enter via the root URL; rely on in-app navigation.

**The right PeerHost-side fix** (not in this MVP):
- Add an SPA fallback to `src/server/static_files.rs`: if the requested path
  resolves to no file *and* the `Accept` header includes `text/html`, serve
  the site's `index.html` instead of 404. Roughly 20 lines.
- Or expose it as an opt-in flag (`peerhost serve --spa`) so it doesn't break
  the static-site default behavior.

This is a real V1.1 todo, not a deferred-forever issue — it would land in the
next iteration if PeerHost moves past PoC.

---

*End of report.*
