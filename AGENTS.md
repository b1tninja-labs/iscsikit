# Instructions for coding agents

`iscsikit` has plans (`PLAN.md`, `ROADMAP.md`, `docs/`) and, since 2026-12-27, a first slice of Rust code (owner decision, `PLAN.md`, Implement without
the T10 standards). Run `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt` from this directory.

- No protocol number, field, layout or section from memory: use the `primarysource` tools and record what was read in
  `docs/sources.md`. The T10 standards are absent and are not being bought: for SCSI, take
  details from free sources, record where each came from, and mark what none confirms as unverified. For anything else absent, say so and stop.
- Read-only by default: writes are wanted (decision D5, `PLAN.md`, Writes). The codec encodes them as the protocol defines; the client
  and CLI issue one only when the caller enables writes explicitly, and a write with an unknown outcome is never reissued automatically.
- No credentials in the tree or in arguments. No connection to a real host without the owner naming it.
- Never run a formatter or linter from `D:\code`. Stage named paths. Commit with the git-config identity and no AI trailer.
- `D:\code\AGENTS.md` still applies.
