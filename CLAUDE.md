# Claude Code Context

> Auto-loaded by Claude Code at session start.

## Your First Step

This is a solo Rust project. When starting a session:

1. Read `agent.md` (project root) — conventions, build commands, code style
2. Read `.project-obs/Sprint{N}/path.md` — find the first unchecked phase where all `depends_on` are checked
3. Read that phase file
4. Brief the developer: what they're building, which files to touch, and the build check command

## Key Files

| File | Purpose |
|------|---------|
| `agent.md` | Full conventions, build commands, code style |
| `PEERHOST_PLAN_V2.md` | Full project spec — source of truth for all task details |
| `.project-obs/Sprint{N}/path.md` | Phase checklist + progress tracker for Sprint N |
| `.project-obs/Sprint{N}/Phase{N}-*.md` | Detailed spec per phase |
| `.project-obs/Planning/Session Log.md` | Append a session entry when done |

## Build Commands

```bash
cargo build          # dev build — must pass as build gate
cargo test           # run all tests
cargo clippy -- -D warnings  # lint
```

## Rules (non-negotiable)

- Build gate (`cargo build`) passes before proceeding to next phase
- Check off phase in `path.md` immediately after it's complete
- Never skip phases — each assumes prior phases are done and tested
