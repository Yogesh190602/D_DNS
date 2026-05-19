---
type: task
status: pending
sprint: 1
phase: 4
depends_on:
  - Phase3-StaticServer
unlocks:
  - Phase5-mDNSRegister
---

# Phase 4 — Auto Network Detection

**Depends on: Phase 3 complete.**

---

## Goal

Detect the machine's LAN IP so we can display `http://192.168.x.x:8080` in the startup banner and register mDNS correctly.

---

## Files to Create / Modify

| File | Action | Purpose |
|------|--------|---------|
| `src/utils/network.rs` | IMPLEMENT | LAN IP detection, port availability check |
| `src/server/mod.rs` | MODIFY | Use detected LAN IP in startup banner |

---

## Checklist

- [ ] `get_lan_ip() -> Option<IpAddr>` — iterate interfaces, return first non-loopback IPv4 in private ranges (192.168.x.x, 10.x.x.x, 172.16-31.x.x)
- [ ] Also detect IPv6 link-local address if available
- [ ] `is_port_available(port: u16) -> bool` — try binding, return true if free
- [ ] `find_available_port(start: u16) -> u16` — scan from `start` upward until free port found
- [ ] Startup banner now shows real LAN IP: `Local: http://192.168.x.x:8080`
- [ ] If port is in use, auto-selects next available port and informs user

---

## Build Check

```bash
cargo build
cargo run -- serve tests/fixtures/sample-site --name test
# Banner must show a real LAN IP address, not 0.0.0.0 or 127.0.0.1
```
