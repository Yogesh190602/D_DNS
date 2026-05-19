# PeerHost — PoC Plan (LAN, with Fallback Mesh)

> **The product, in one sentence:**
> Any computer on a WiFi network becomes a website host under a name the
> owner picks. Other computers on the same network can join with one command
> and become *fallback hosts* — if the main computer is off, the site stays
> up. Zero hosting knowledge, zero monthly cost, zero internet dependency.
>
> **PoC scope: LAN only. WAN is a deliberate follow-up.**
> **Target user: MSMEs** (Micro / Small / Medium Enterprises) — shops,
> clinics, coaching institutes, restaurants, workshops, warehouses.

---

## 1. Who This Is For — MSME Personas

This plan is written against four concrete personas. Every decision below is
checked against whether it works for *them*, not for a developer.

### Persona 1 — Suresh, Bakery Owner (Pune)
- Has one Windows laptop at the counter, two cheap tablets for customers, one phone.
- Wants a digital menu showing today's items, prices, and a photo of each cake.
- Updates the menu twice a week from his laptop. Doesn't know what HTML is, but Canva exports a folder.
- Doesn't trust "the cloud" with prices, doesn't want a monthly bill.
- **What he should be able to do:** export from Canva, drag the folder onto PeerHost, type `bakery`, customers open `bakery.local` on the tablets.

### Persona 2 — Dr. Mehta, Solo-Practice Clinic (Delhi)
- Receptionist PC running Windows 11. Two waiting-room tablets.
- Wants patient-information pages (drug instructions, post-op care, vaccine schedules) on the tablets.
- HIPAA-adjacent: data must not leave the clinic.
- **What he should be able to do:** publish once from the reception PC. The two tablets keep working if the reception PC reboots, because they auto-mirror.

### Persona 3 — Anita, Coaching Institute Owner (Indore)
- Three laptops (Anita's, two faculty), six tablets for students.
- Wants schedules, study materials, recorded-class links, exam dates available offline on student tablets.
- Network sometimes has 30+ devices, intermittent power cuts.
- **What she should be able to do:** publish from her laptop. Faculty laptops `join` and become mirrors. When her laptop is in another room or shut, the site is still up because faculty laptops are serving.

### Persona 4 — Ramesh, Auto Spare Parts Shop (Coimbatore)
- One desktop PC, one tablet for staff, one tablet customers can browse on.
- Wants a searchable catalog of parts with photos and prices.
- Power cuts are daily. UPS is small.
- **What he should be able to do:** publish from desktop. When desktop is off (power cut, lunch), the staff tablet that also runs `peerhost join` keeps the catalog up for customers.

### What these personas have in common
- Windows-heavy, but Android phones/tablets are everywhere.
- Multiple devices already exist on the LAN — perfect for the mirror mesh.
- Zero IT budget, zero tolerance for monthly fees, zero technical sophistication on the operator side.
- Site content is static: catalogs, menus, schedules, documents. Updates are weekly, not real-time.
- Network is unreliable; a single PC going offline must not break the customer-facing experience.

**The fallback mesh is not a "nice to have" for these users — it is the entire reason this product exists rather than `miniserve` or `caddy file-server`.**

---

## 2. The Promise — Acceptance Criteria For PoC

The PoC is "done" when all six of these are true on a real LAN with at least three devices:

1. ✅ Suresh runs one command on his laptop → `bakery.local` is reachable on every device on the same WiFi within 10 seconds.
2. ✅ He drags-and-drops a folder onto the dashboard → site updates, mirrors pull the new files within 30 seconds.
3. ✅ An employee runs `peerhost join` on a second laptop → it becomes a mirror, dashboard shows "mirroring bakery."
4. ✅ Suresh closes his laptop → `bakery.local` still loads from the mirror within 15 seconds (the failover window).
5. ✅ Suresh reopens his laptop → it resumes as the publisher; the mirror gracefully steps back.
6. ✅ An Android customer scans the QR shown on the counter → site loads in Chrome (via the IP fallback, since Android Chrome doesn't resolve `.local`).

These six criteria are the entire PoC. If they pass on Windows + Android + iOS in one room, the PoC is shipped.

---

## 3. Scope — What's In, What's Out

### In Scope (PoC)
- Single binary for Windows, macOS, Linux.
- `peerhost serve <dir>` — become a publisher.
- `peerhost join` — become a mirror.
- mDNS-based name registration (`<name>.local`).
- HTTP only on port 80 (with 8080 fallback if no admin).
- Full-file replication from publisher to mirrors (no chunking yet — see §6 D5).
- Manifest-based versioning so mirrors detect updates.
- Mirror takeover when publisher goes offline (the failover loop).
- Graceful publisher-return: mirror yields back.
- QR code in the terminal banner + IP fallback for Android.
- Web dashboard at `127.0.0.1:9090` for drag-and-drop publish + status.
- TOFU trust: first publisher to register a name owns it, mirrors pin their `node_id`.
- Service install on first run (optional, prompted) so the site survives reboot.
- `peerhost doctor` command for diagnostics.

### Out of Scope (PoC) — explicitly deferred to V2
- ❌ WAN / internet access. Pure LAN.
- ❌ Real HTTPS (no `.local` cert problem to solve in PoC).
- ❌ Chunked content-addressed storage. Replication is whole-file. Sufficient for sites under ~50 MB.
- ❌ QUIC transport. TCP is fine for v1.
- ❌ Live-reload SSE. `Cache-Control: no-cache` on HTML is enough.
- ❌ Replication factor / placement policy. **Every mirror replicates every site** until storage limit, then LRU-evict.
- ❌ Multi-site per publisher. PoC supports one published site per node (you can mirror many).
- ❌ User accounts, billing, telemetry.
- ❌ Cross-network / cross-LAN. Single broadcast domain only.

### Why ruthlessly cutting matters
V2 promised 12 sync-layer phases. V3 cut sync entirely. **PoC keeps the mirror story (the differentiator) but slashes the implementation to the simplest thing that demonstrates the value.** Whole-file replication over TCP is one-fifth the code of a chunked QUIC sync layer and gets us to demo-able in 4 weeks instead of 12.

---

## 4. The Demo — What The Pitch Looks Like

The PoC ships when this exact scene plays cleanly in a real shop with real WiFi.

```
[Suresh's laptop]
$ peerhost serve ./bakery-menu --name suresh-bakery

  Found 18 files (1.2 MB) in ./bakery-menu

? Run automatically on every boot? (Y/n) Y
  [admin password prompt — once]

  ╔═════════════════════════════════════════════════════╗
  ║   suresh-bakery is LIVE                              ║
  ║                                                      ║
  ║   On this device:    http://suresh-bakery.local      ║
  ║   On iPhones:        http://suresh-bakery.local      ║
  ║   On Android:        http://192.168.1.42             ║
  ║                                                      ║
  ║   [QR code rendered here]                            ║
  ║                                                      ║
  ║   Peers on this network:  0                          ║
  ║   Fallback hosts:         0  (run `peerhost join`    ║
  ║                              on other devices)       ║
  ╚═════════════════════════════════════════════════════╝

[Employee tablet — 30 seconds later]
$ peerhost join

  Joined the PeerHost network.
  Mirroring 1 site:  suresh-bakery  (1.2 MB) ✓
  This device will keep suresh-bakery online if Suresh's laptop is off.

[Customer Android phone, scans QR]
  Browser opens → bakery menu loads → done.

[Suresh closes his laptop]

[Within 15 seconds, employee tablet auto-elects as host]

[Customer reloads → still works. They never knew.]

[Suresh reopens laptop 2 hours later]
  Laptop resumes as publisher. Tablet steps back to mirror.
  Tablet pulls any changes Suresh made while it was hosting.
```

If a stranger walks into Suresh's bakery, sees this happen, and immediately gets it — we've shipped.

---

## 5. Architecture

Two long-lived components running on every peer (publisher or mirror), one network protocol between them.

```
┌─────────────────────────────────────────────────────────────────────┐
│                          peerhostd (daemon)                          │
│                                                                      │
│   ┌──────────────┐   ┌─────────────────┐   ┌──────────────────┐    │
│   │ HTTP server  │   │ mDNS responder/ │   │ Replication      │    │
│   │ (axum)       │   │ resolver        │   │ engine           │    │
│   │ port 80/8080 │   │ (mdns-sd)       │   │ (TCP, port 7878) │    │
│   └──────┬───────┘   └────────┬────────┘   └────────┬─────────┘    │
│          │                    │                     │                │
│          └────────────────────┼─────────────────────┘                │
│                               │                                      │
│                      ┌────────┴─────────┐                            │
│                      │  Site Store      │                            │
│                      │                  │                            │
│                      │  ~/.peerhost/    │                            │
│                      │    state.db      │  ← sites, peers, version    │
│                      │    sites/        │  ← files for each site      │
│                      │      <name>/     │                            │
│                      └──────────────────┘                            │
└─────────────────────────────────────────────────────────────────────┘
```

### The Sites We Care About
- **Owned** — sites this node publishes (lives in `sites/<name>/` as a copy or symlink to the source folder).
- **Mirrored** — sites this node has pulled from another publisher (lives in `sites/<name>/` as files pulled over the replication channel).

The HTTP server doesn't care which kind it is — both serve from the same directory layout.

### mDNS Records

Each site is announced as a `_peerhost._tcp.local` service with TXT records:
```
name=suresh-bakery
node_id=<uuid-of-publisher>
role=publisher    (or "mirror")
version=42        (incremented on every publish)
http_port=80
sync_port=7878
last_seen=<unix-ts>
```

There is also a per-node "I am alive" record `_peerhost-node._tcp.local` with just the node's identity and role.

### The Failover Protocol

This is the heart of the PoC. Every mirror runs the following loop, once per second:

```
loop:
    publisher = lookup mDNS for `<site>._peerhost._tcp.local` where role=publisher
    if publisher is None or (now - publisher.last_seen) > 10 seconds:
        # Publisher is gone. Elect a takeover.
        all_mirrors = list of mirrors for <site>, sorted by node_id ascending
        if all_mirrors[0].node_id == my.node_id:
            # I have the lowest node_id — I'm elected.
            register mDNS as role=publisher for <site>
            mark site as "serving-as-fallback"
            keep serving until original publisher reappears
        else:
            # someone else is elected — keep mirroring quietly
            pass
    else:
        if I was serving-as-fallback:
            # original publisher is back — yield
            unregister my publisher mDNS record
            mark site as "mirror"
            pull any changes the original made since I started fallback
```

Three properties this gives us:
1. **Deterministic election** — lowest node_id always wins. No leader-election protocol needed; mDNS already gives every mirror the same view.
2. **Self-healing** — original publisher coming back automatically demotes the fallback.
3. **No split-brain** — fallback always pulls publisher's manifest on yield, so the publisher's version is authoritative.

There is a 10-second blind window after the publisher disappears. That's fine for an MSME LAN. Tunable later.

### The Replication Protocol (PoC version — boring on purpose)

Over TCP on port 7878, plain JSON-line framing.

```
mirror → publisher:  { "op": "manifest", "site": "suresh-bakery" }
publisher → mirror:  { "version": 42,
                       "files": [
                         { "path": "index.html", "sha256": "...", "size": 4321 },
                         { "path": "menu.png",   "sha256": "...", "size": 87000 },
                         ...
                       ] }

mirror → publisher:  { "op": "fetch", "site": "...", "path": "menu.png" }
publisher → mirror:  <raw bytes>
```

Mirrors poll the manifest every 30 seconds. If `version` changed or any file's `sha256` differs from local, fetch the changed files. That's it. No chunking, no diff algorithm, no resumable transfer for PoC. **An MSME menu is 5 MB. Re-downloading it over WiFi takes 0.5 seconds.** Optimize later, not now.

### Why This Won't Embarrass Us When We Add WAN Later

The seam to swap LAN→WAN is the **discovery + replication transport**. The dependencies are clean:

- HTTP serving and site-store layer have **zero** dependency on mDNS or LAN topology.
- The failover election uses the *output* of discovery, not its mechanism.
- The replication protocol is HTTP-shaped JSON — trivially upgradable to HTTPS over a tunnel.

V2 (WAN) will replace mDNS with a coordinator service (Cloudflare Workers or your own VPS), replace plain TCP with TLS-over-tunnel, and keep everything else. **The PoC is not a throwaway.**

---

## 6. The Critical Decisions

Numbered so they can be argued by name in code review.

| # | Decision | Rationale |
|---|---|---|
| **D1** | LAN-only PoC; WAN is a separate plan | Scope discipline. WAN is months of backend work and a different product shape. |
| **D2** | Two roles — publisher & mirror — fixed at start time | A node *can* run both daemons but they're conceptually distinct. Simpler than dynamic role-switching. |
| **D3** | Failover election by lowest `node_id` | Deterministic, stateless, requires no consensus protocol. |
| **D4** | 10-second publisher-absent timeout before failover triggers | Long enough to survive a WiFi blip, short enough that users perceive "no downtime." |
| **D5** | Whole-file replication, no chunking | One-fifth the code of chunked sync. Adequate for <50 MB sites, which is 99% of MSME content. |
| **D6** | TCP only, no QUIC | QUIC adds quinn dep, NAT-traversal hassle, and gives us nothing inside a LAN. |
| **D7** | TOFU trust — first publisher of a name owns it; mirrors pin `node_id` | Stops the casual LAN-spoof attack. Real signing comes in V2. |
| **D8** | HTTP only (no TLS) for PoC | `.local` cert UX is a separate war we shouldn't fight in the PoC. |
| **D9** | Dashboard binds 127.0.0.1 exclusively | Drag-and-drop publish must never be exposed to the LAN. |
| **D10** | Port 80 with 8080 fallback (D2 from V3 plan) | The URL bar tax — see V3 §1.2. |
| **D11** | Every mirror replicates every site until storage limit | Placement policy is a V2 problem; in MSME-scale LANs every device can hold every site. |
| **D12** | Service install prompted on first run | The python-http.server graveyard problem — see V3 §1.8. |
| **D13** | One published site per node (multi-site deferred) | Single-site keeps the daemon model simple. Most MSMEs only have one site. |

---

## 7. Build Plan — Four Weeks To Demo

Each phase ends with a concrete build gate. Don't move on until it passes on Windows, macOS, and Linux.

### Week 1 — Single-Node Publisher (carry forward from Sprint 1)

Sprint 1 already shipped: HTTP server, mDNS register/discover, SQLite state, network detection. What's left:

1. Wire all of it into a long-running daemon (not per-invocation), with a control socket for the CLI.
2. Add the 60-second first-run UX (banner, QR, IP fallback, service-install prompt).
3. Add `peerhost doctor`.

**Build gate:** Suresh on a Windows laptop runs `peerhost serve ./bakery --name suresh-bakery`. From an iPhone in the same room, `http://suresh-bakery.local` loads. From an Android phone, the QR scans into `http://192.168.1.x` and loads. After a laptop reboot, the site auto-resumes.

### Week 2 — `peerhost join` + Manifest Replication

1. `peerhost join` subcommand: launch in mirror role.
2. Mirror loop: enumerate publishers via mDNS, request their manifest, pull files into `sites/<name>/`.
3. Mirrors also serve their replicated content over HTTP (using the same axum stack) — but **do not** mDNS-register as publishers; they're standby.
4. Storage cap (`--storage 500MB` default) with LRU eviction when full.
5. Dashboard shows "mirroring N sites, X MB used."

**Build gate:** A second laptop in the room runs `peerhost join`. Within 60 seconds its dashboard shows it has mirrored `suresh-bakery`. Files on disk match.

### Week 3 — Failover Election + Graceful Yield

1. Heartbeat: publisher refreshes its mDNS TXT `last_seen` every 3 seconds.
2. Mirror failover loop (the algorithm in §5). Triggers after 10s of silence.
3. Elected mirror re-registers mDNS as `role=publisher`, keeps serving from its `sites/<name>/`.
4. Publisher return detection: mirror sees original `node_id` reappear with newer `last_seen` → unregister, sync down any changes, return to mirror state.
5. Conflict guard (D7): a new mirror seeing two publishers for the same name with different `node_id`s logs an error and refuses to mirror until the conflict resolves.

**Build gate:** Close the publisher laptop. Within 15 seconds, the mirror is serving `suresh-bakery.local` to a third device. Reopen the publisher. Within 30 seconds, things have flipped back. Both directions are clean — no error pages, no double-served responses, no version corruption.

### Week 4 — Dashboard, Drag-and-Drop Publish, Polish, Doctor

1. Web dashboard at `http://localhost:9090`. Embedded with `rust-embed`. Bound to 127.0.0.1 (D9).
2. Drag-and-drop publish: drop folder → set name → site goes live, mirrors pulled automatically.
3. Status panel: my role, my sites (owned + mirrored), peers visible, storage used, last failover events.
4. `peerhost doctor` improvements: probes mDNS multicast loopback, ports, firewall, sync port reachability, storage health.
5. Installers: shell installer for Linux/macOS, MSI/NSIS for Windows, `peerhost uninstall`.
6. README aimed at MSME owners, not developers. Hindi/regional translation can come post-PoC.

**Build gate:** The six acceptance criteria in §2 all pass on a real shop network with at least three real devices. Recorded as a video.

---

## 8. Risks, Open Questions, And How To Kill Them

### Top Risks (ordered by likelihood × impact)

| # | Risk | Mitigation |
|---|---|---|
| R1 | **mDNS works in lab but flakes on real consumer routers** (AP isolation, multicast filtering) | `peerhost doctor` detects and explains; document known-bad routers; consider unicast-DNS fallback in V2. |
| R2 | **Android stays a UX pain even with IP fallback** (IP changes when router restarts) | Banner pinned in dashboard always shows the current IP; consider a tiny captive-portal trick for V2. |
| R3 | **Failover election races** during simultaneous publisher restart on a flaky network → two nodes both elect themselves | Deterministic `node_id` ordering + 10s blind window + on-yield re-pull from authoritative `node_id`. Add a ~2s random jitter on register to break exact-time ties. |
| R4 | **MSME owner runs serve from a folder on a USB stick, then unplugs the stick** | File-not-found returns 503 with friendly message, daemon stays alive, dashboard shows the broken site. |
| R5 | **Two MSMEs on neighbouring shops, same WiFi (rare but real), both pick "shop"** | Name probe before register (D7 from V3); suggest `<owner>-shop`. |
| R6 | **Windows firewall dialog dismissed → mirrors never reach publisher** | Doctor checks reachability of the sync port; installer pre-creates the firewall rule. |
| R7 | **Power-cut scenario: publisher's UPS dies mid-write, SQLite corrupt** | SQLite WAL mode + `synchronous=NORMAL`; on startup, recover or rebuild manifest from filesystem. |

### Open Questions (decide before the relevant phase)

1. **What does "joining the network" actually look like to Suresh's employee?** Is it just `peerhost join`, or do we need a one-click installer? — Decide before Week 2.
2. **Should mirrors deliberately stagger their replication starts** to avoid hammering the publisher when many devices join at once? — Decide before Week 2.
3. **How does Suresh deliberately *remove* a mirror** that he doesn't trust anymore? — Decide before Week 3.
4. **What's the smallest acceptable storage limit per mirror** so a customer-facing tablet doesn't fill up? — Decide before Week 2. Default proposal: 500 MB.
5. **Hindi UI?** First version English-only. Translation is a post-PoC concern, but the strings should be externalized in `i18n/en.json` from day one so it's a translation cost, not a rewrite cost.

---

## 9. The Bridge To V2 (WAN)

When the PoC proves the mesh story works on LAN, V2 makes it work on WAN. The
architecture in §5 is designed so V2 is **additive**, not a rewrite.

What changes in V2:
- **Discovery** swaps from mDNS multicast to a public coordinator (your domain `name.peerhost.app` → your tunnel ingress). Local LAN discovery stays, as a faster path when peers are on the same network.
- **Replication transport** swaps TCP-on-7878 for TLS-tunneled HTTP/2. The protocol payload (manifest, fetch) is identical.
- **Trust** upgrades from TOFU + node_id pinning to per-publisher Ed25519 signing of manifests, registered against the user's account.
- **Naming** upgrades from `name.local` to `name.peerhost.app` (or BYO domain via DNS challenge).
- **Mesh** generalizes from "everyone on this WiFi" to "everyone the publisher has authorized."

The PoC stays usable as a pure-LAN mode after V2 ships. Some MSMEs (clinic data) will explicitly *not* want WAN exposure, and the LAN mode remains the right product for them.

---

## 10. Why This Plan Beats V3 For The Stated Motive

V3 was correct that V2 over-promised on peer replication. But V3 went too far — it cut replication entirely, leaving a product that competes on LAN UX alone against `miniserve` and `caddy`. **For the MSME persona, the fallback mesh is the entire value.** A bakery owner doesn't care that her single-PC HTTP server has nice URLs — she cares that her tablet keeps showing customers the menu after her PC goes to sleep.

The PoC plan:
- Brings the mesh back, **but the simplest version of it** — whole-file replication, deterministic election, no chunking, no QUIC. One-fifth the code.
- Keeps every V3 win on UX (port 80, Android IP fallback, QR, doctor, service install).
- Adds explicit MSME personas so every decision has a real user it must serve.
- Bounds the scope to four weeks, with six concrete acceptance criteria.
- Leaves clean seams for V2 (WAN) — discovery and transport are pluggable; the rest doesn't move.

---

## 11. The Six Questions Every Contributor Must Answer

1. *Why is replication back in scope after V3 cut it?*
   — Because the MSME value prop **is** the fallback mesh (§1, §10). Without it, we're a worse `miniserve`.

2. *Why whole-file replication instead of chunks?*
   — Because MSME content is small (D5), and chunked sync is 5× the implementation cost. Defer to V2.

3. *Why TCP instead of QUIC?*
   — Inside a LAN there's no benefit; QUIC's NAT-traversal value belongs to WAN (D6).

4. *Why does the failover election work without a consensus protocol?*
   — Deterministic ordering by `node_id` + mDNS giving all mirrors the same view (§5, D3).

5. *Why is the PoC LAN-only when the eventual goal is WAN?*
   — De-risking. LAN proves the mesh and failover stories. WAN adds backend, accounts, billing, abuse — a parallel product (D1, §9).

6. *Why a daemon model instead of one process per `serve`?*
   — Because mirrors and publishers must coexist on one node (a "join + serve" device), they need shared HTTP + mDNS state, and that means one daemon (D2, V3 §1.6).

If any answer feels wrong, this plan is the place to argue — **before code is written.**

---

*End of plan.*
