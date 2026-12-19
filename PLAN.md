# iscsikit plan: iSCSI initiator: PDUs, login, discovery, read-only LUN access

Written 2026-12-19 as a plan-level project from the storage-protocols split memo (`docs/design-memo.md`). Nothing here is built:
there is no `Cargo.toml` yet, so no command in this directory will run. Wave: 2. The deliverable of this stage is
the decisions and the obligation matrix in `ROADMAP.md`.

## Scope

A Rust workspace. `iscsikit` is the RFC 7143 PDU codec, text-key login negotiation, CHAP (RFC 1994) and no-auth, SendTargets discovery, and a sans-I/O initiator session carrying `scsikit` commands; `iscsikit-std` (planned) is the TCP adapter on the iSCSI port; a feature gives a LUN as a `diskkit::ByteSource`, so a LUN carries a partition table that `diskkit` reads and an NTFS volume that `ntfskit` reads. The standard in force is RFC 7143, which obsoletes RFC 3720.

## Language

Rust, sans-I/O core, a separate `std` adapter and a CLI, following `rdpkit`, `dnskit`, `pcapkit` and `diskkit`. This is a
recommendation for the owner to confirm (decision D2); Python bindings are a later question.

## Depends on

`scsikit` (blocked on T10 sources); `cryptokit` (MD5 for CHAP; no CRC-32C there yet, owner decision D7); `diskkit` for the adapter.

## What is deliberately not built

- A target (server).
- Writes (owner decision D5), error recovery above level 0, multiple connections per session, iSNS (RFC 4171), IPsec (RFC 7146).
- iSER and other RDMA transports; iSCSI boot.
- Mutual CHAP in the first milestone; it is a later row.

## Owner decisions that touch this project

Decided by the owner on 2026-12-19 (relayed by the planning session): D1, extract `gsskit` from `rdpkit`; D2, Rust; D3, the names stay as named (still unchecked on crates.io, PyPI and GitHub, and nothing is reserved). D1 touches `iscsikit` only in that CHAP (MD5, RFC 1994) needs no `gsskit`, so the project does not wait for it. Still open: D4 to D8. The list below is the original wording of the decisions; read D1 to D3 as decided.

D1 authentication provider (extract `gsskit` from `rdpkit`, or depend on it by path); D2 language and bindings; D3 the
name (unchecked on crates.io, PyPI and GitHub); D4 licence, visibility and remotes; D5 write support; D6 which hosts may be
used for live verification (nothing has connected anywhere); D7 CRC-32C in `cryptokit`; D8 T10 documents. The full list is
in `docs/design-memo.md`. No decision was taken for the owner.
