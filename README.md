# PeerHost

> **Your computer is your server.** Run one command, pick a name, and your
> folder is live at `http://yourname.local` for every phone, laptop, and
> tablet on the same WiFi. Other devices can join in one command and become
> automatic fallback hosts — if your computer goes offline, the site keeps
> serving from a peer. No cloud, no domain purchase, no hosting bill.

```
$ peerhost serve ./my-shop --name bakery

  ✓ bakery is LIVE

  Files:               18 files (1.2 MB)
  On this device:      http://bakery.local:8080
  On iPhones / iPad:   http://bakery.local:8080
  On Android phones:   http://192.168.1.42:8080
  Dashboard:           http://localhost:9090

  Scan from any phone:

    █▀▀▀▀▀█  ▀▀█▄   ▀ █▀▀▀▀▀█
    █ ███ █ ▄▀██ ▄▄▄█ █ ███ █
    █ ▀▀▀ █ ▀▄█ ▀▄█ ▄ █ ▀▀▀ █
    ▀▀▀▀▀▀▀ ▀▄▀ █ █ ▀ ▀▀▀▀▀▀▀
    …

  Other devices on this WiFi can run `peerhost join`
  to become fallback hosts. If this computer goes offline,
  one of them will keep the site live automatically.
```

---

## Why this exists

Hosting a small website on your local network today means one of:

- `python -m http.server --bind 0.0.0.0` — gives you a raw `192.168.x.x:8000`. No name. No HTTPS. No fallback. Nobody on the WiFi can find it without you typing the IP into their phone.
- Paying for cloud hosting — overkill for a menu board, a clinic info portal, a classroom resource page, a trade-show catalog. Costs money. Depends on the internet. Goes down when the internet does.

**PeerHost fills the gap.** Production-quality LAN hosting, zero technical knowledge required, zero dependencies, single 7.4 MB binary.

It's built for **MSMEs**: small shops, clinics, coaching institutes, restaurants, workshops, schools, events. Anywhere multiple devices on a WiFi need to reach the same content, and the publisher's laptop can't be the single point of failure.

---

## What it does

- **`http://name.local`** — pick any name, get a real-feeling LAN URL via mDNS / Bonjour. Works natively on iOS, macOS, modern Windows, Linux desktops.
- **Android fallback built-in** — Chrome on Android doesn't resolve `.local`. The startup banner shows the LAN-IP URL alongside the name, plus a QR code that works on every phone.
- **Fallback mesh** — any peer running `peerhost join` automatically replicates every published site (manifest + SHA-256-verified files). If the original publisher goes offline, the lowest-`node_id` mirror elects itself, re-registers the mDNS name, and serves the cached copy. When the original comes back, the mirror gracefully steps back.
- **Multi-site routing** — one binary, many sites. Demuxes by HTTP `Host:` header.
- **Read-only dashboard** at `http://localhost:9090` — see role, sites, peers, last sync, diagnostics. Bound to loopback only; never exposed to the LAN.
- **`peerhost doctor`** — probe LAN IP, ports, mDNS, database, peer scan. Answers most "why isn't it working" questions without a human.
- **TOFU trust** — first publisher of a name owns it; mirrors pin the `node_id` on first sight. Casual LAN spoofing rejected.
- **Path-traversal protected**, **ETag + 304** caching, **`Cache-Control: no-cache` on HTML**, automatic content-type detection, **CORS permissive** for LAN use.

## What it doesn't do (yet)

Honestly listed so nobody is surprised:

- ❌ **WAN / internet access.** LAN only. WAN is in the V2 roadmap.
- ❌ **Real HTTPS.** No public CA signs `.local`. TLS code exists but the local-CA flow isn't wired into the CLI. HTTP only for now.
- ❌ **Service install.** Site doesn't survive reboot automatically — you keep the terminal open or run it under `tmux`/`systemd` yourself.
- ❌ **Drag-and-drop publish from the dashboard.** Dashboard is read-only.
- ❌ **Live reload / file watcher.** `--watch` flag is plumbed but the SSE injection isn't built.
- ❌ **Chunked replication.** Whole-file only. Adequate for sites under ~50 MB.
- ❌ **SPA fallback routing.** A React/Vue SPA's deep links 404. Use `HashRouter` until this is added (V1.1 item).

See [`MVP_REPORT.md`](./MVP_REPORT.md) for the full state-of-the-code report.

---

## Install / build

Requires Rust 1.75+.

```bash
git clone https://github.com/Yogesh190602/D_DNS.git peerhost
cd peerhost
cargo build --release
# binary is at ./target/release/peerhost
```

Optionally, copy it onto `$PATH`:

```bash
sudo cp target/release/peerhost /usr/local/bin/
```

---

## Quick start (single machine)

```bash
peerhost serve ./your-folder --name myshop
```

Open `http://myshop.local:8080` from the same computer, an iPhone on the same WiFi, or scan the QR code from any phone.

## Quick start (mesh / fallback)

On computer **A** (the publisher):

```bash
peerhost serve ./my-shop --name bakery
```

On computer **B** (a peer on the same WiFi):

```bash
peerhost join
```

Within 15–30 seconds, B's dashboard at `http://localhost:9090` shows it has mirrored the `bakery` site.

**Test the failover:**

1. Close terminal on A (or Ctrl-C the publisher).
2. From any phone on the WiFi, reload `http://bakery.local:8080`.
3. Within ~15 seconds, the site is still up — now served from B.
4. Restart `peerhost serve` on A. Within ~30 seconds B steps back to mirror mode and A is publisher again.

## All commands

```
peerhost serve <dir> [--name <name>] [--port <p>] [--tls]   # publish a folder
peerhost join [--storage 500MB]                              # join as a mirror / fallback host
peerhost publish <dir> [--name <name>]                       # alias of serve
peerhost status                                              # show persisted state from SQLite
peerhost peers                                               # list peers (3-second mDNS scan)
peerhost browse                                              # list visible sites
peerhost doctor                                              # network + system diagnostics
peerhost stop [--name <n>]                                   # informational (Ctrl+C in the running terminal stops it)
```

---

## Architecture (one paragraph)

The binary runs an HTTP server (axum) and an mDNS responder/discoverer (mdns-sd) in one process. The HTTP server demuxes by `Host:` header into a per-site static-file handler. Three replication endpoints live under `/__peerhost/`: `info`, `manifest` (the site's file list with SHA-256 of every file), and `file/<path>` (raw bytes). A background **replicator loop** on every node polls every visible publisher's manifest every 15 seconds, diffs against the local cache, fetches changed files, verifies hashes, and writes them to `~/.peerhost/sites/<name>/`. A separate **failover loop** runs every 2 seconds: if a publisher's mDNS record has been silent for 10 seconds, all alive mirrors sort by `node_id` ascending; the lowest wins and re-registers the mDNS name as the publisher. When the original publisher reappears, the fallback drops its registration and reverts to mirror mode.

For more depth see [`PEERHOST_PLAN_POC.md`](./PEERHOST_PLAN_POC.md).

---

## Tests

```bash
cargo test
```

12 tests: 7 unit + 5 HTTP-level integration tests that spin up a real publisher and exercise the manifest / file endpoints.

---

## Why MSMEs care

Four real personas this is built for:

- **Suresh, bakery owner.** Exports a menu from Canva. Drags onto PeerHost. Customers open `bakery.local` on the counter tablet. Updates the menu twice a week.
- **Dr. Mehta, clinic.** Receptionist PC + two waiting-room tablets. Patient info pages stay up even when reception PC reboots, because the tablets mirror.
- **Anita, coaching institute.** Schedules + study materials. When power cuts hit her laptop, faculty laptops keep serving students.
- **Ramesh, auto parts shop.** Searchable catalog. Power cuts daily; the staff tablet that joined the mesh keeps customers browsing.

The fallback mesh is not a "nice to have" for these users. It is the reason this product exists rather than `python -m http.server`.

---

## License

MIT (see `Cargo.toml` for now; a `LICENSE` file will land alongside the V1 release).

---

## Status

**MVP / Proof of Concept.** Working end-to-end on one developer machine and verified with a real production SPA. Not yet hardened for distribution — see [`MVP_REPORT.md`](./MVP_REPORT.md) §"Known Limitations" and §"What To Do Next" before deploying anywhere it actually matters.
