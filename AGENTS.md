# Instructions for coding agents

`iscsikit` is a plan-level project (2026-12-19): `PLAN.md`, `ROADMAP.md`, `docs/sources.md` and `docs/design-memo.md`. There is no
`Cargo.toml`, so there is no build, test or lint command to run yet. Do not scaffold code until the owner decides the licence
(D4). The authentication provider (D1), language (D2, Rust) and names (D3) are decided; `PLAN.md` records the other open decisions.

- No protocol number, field, layout or section from memory: use the `primarysource` tools and record what was read in
  `docs/sources.md`. If a document is absent, say so and stop; do not guess.
- Read-only by default: writes are wanted (decision D5, `PLAN.md`, Writes). The codec encodes them as the protocol defines; the client
  and CLI issue one only when the caller enables writes explicitly, and a write with an unknown outcome is never reissued automatically.
- No credentials in the tree or in arguments. No connection to a real host without the owner naming it.
- Never run a formatter or linter from `D:\code`. Stage named paths. Commit with the git-config identity and no AI trailer.
- `D:\code\AGENTS.md` still applies.
