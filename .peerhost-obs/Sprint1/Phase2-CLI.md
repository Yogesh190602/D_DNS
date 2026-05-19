---
type: task
status: pending
sprint: 1
phase: 2
depends_on:
  - Phase1-ProjectSetup
unlocks:
  - Phase3-StaticServer
---

# Phase 2 — CLI Interface

**Depends on: Phase 1 complete.**

---

## Goal

Define all CLI commands using clap derive macros. No logic yet — just the argument definitions and command dispatch skeleton in `main.rs`.

---

## Files to Create / Modify

| File | Action | Purpose |
|------|--------|---------|
| `src/cli.rs` | IMPLEMENT | All CLI command structs and enums |
| `src/main.rs` | IMPLEMENT | Parse CLI args, match commands, call stubs |

---

## Commands to Implement

```
peerhost serve <directory>
    --name <name>         (default: directory name)
    --port <port>         (default: 8080)
    --tls
    --tls-port <port>     (default: 8443)
    --watch
    --gui / --no-gui      (default: gui on)
    --gui-port <port>     (default: 9090)
    --no-replicate

peerhost join
    --name <node-name>    (default: hostname)
    --storage <limit>     (default: "1GB")
    --gui / --no-gui
    --gui-port <port>

peerhost publish <directory>
    --name <name>

peerhost status
peerhost peers
peerhost browse
peerhost stop [--name <name>]
peerhost version
```

---

## Checklist

- [ ] `Cli` struct with `Commands` enum in `src/cli.rs`
- [ ] `serve`, `join`, `publish`, `status`, `peers`, `browse`, `stop`, `version` commands defined
- [ ] All flags/options with correct types, defaults, and help strings
- [ ] `main.rs` parses args with `Cli::parse()` and dispatches to stub functions
- [ ] `peerhost --help` prints clean usage output
- [ ] `peerhost version` prints `peerhost v0.1.0`

---

## Build Check

```bash
cargo build
cargo run -- --help
cargo run -- version
# Must not panic. Help must list all commands.
```
