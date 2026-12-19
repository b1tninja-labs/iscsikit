# iscsikit roadmap: the obligation matrix

Written 2026-12-19. `PLAN.md` holds the scope and what is not built. Rows are `Status | Obligation | Anchor | Test`; the
row id leads the Obligation cell and the milestone closes it.

Status: `[open]` is unbuilt, and every test cell says `(to be written)` because no code or test exists. `[ok]` is reserved for a row
whose named test exists and passed. In the Anchor column, "found by search, not read in full" means a `primarysource` search
returned the section; "sections to be read" means the row's detail must be checked against the text before it is built;
"absent" means no collection holds the document. No field, number or section here comes from memory.

## Milestones

| Milestone | Ends with | Rows |
|---|---|---|
| M0 | Sources read; this matrix | src.read, src.gaps, kit.stubs |
| M1 | PDU codec and digests | pdu.bhs, pdu.ahs, pdu.digest, text.keys |
| M2 | Login, CHAP, discovery | login.phases, login.negotiate, auth.chap, disc.sendtargets |
| M3 | Initiator session carrying read commands | sess.cmdsn, sess.read, sess.sense, sess.logout, hostile.sweep |
| M4 | TCP adapter, CLI and `ByteSource` adapter | net.tcp3260, cli.bin, disk.bytesource |
| M5 | Real-target verification on a target the owner names | live.target |

## Obligations

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [open] | `src.read`: read the RFC 7143 sections each row cites with errata and record them in `docs/sources.md` (M0) | RFC 7143 (status read; errata none as of 2026-10-29) | (to be written) |
| [open] | `src.gaps`: record that T10 documents are absent and CRC-32C is absent from `cryptokit` and what each blocks (M0) | docs/sources.md | (to be written) |
| [open] | `kit.stubs`: every `[open]` row has an ignored test stub that names it (M0) | this file | (to be written) |
| [open] | `pdu.bhs`: basic header segment for the initiator opcodes the project uses, reserved bits preserved, unknown opcodes an error (M1) | RFC 7143 (sections to be read) | (to be written) |
| [open] | `pdu.ahs`: additional header segments parsed with a size cap (M1) | RFC 7143 (sections to be read) | (to be written) |
| [open] | `pdu.digest`: header and data digests with CRC-32C, verified before any field is trusted (M1) | RFC 7143 (sections to be read); blocked on D7 if `cryptokit` lacks CRC-32C | (to be written) |
| [open] | `text.keys`: key=value text parsing, the negotiation functions for each key type, and a size cap (M1) | RFC 7143 (sections to be read) | (to be written) |
| [open] | `login.phases`: the security, operational and full-feature phase transitions and the transit and continue bits (M2) | RFC 7143 (sections to be read) | (to be written) |
| [open] | `login.negotiate`: negotiate the operational parameters the read path depends on, each with a default and a refusal rule (M2) | RFC 7143 (sections to be read) | (to be written) |
| [open] | `auth.chap`: CHAP with MD5 per the iSCSI use of RFC 1994, secret never in `Debug` or logs (M2) | RFC 7143; RFC 1994 (sections to be read) | (to be written) |
| [open] | `disc.sendtargets`: discovery session and SendTargets reply parsing (M2) | RFC 7143; RFC 3721 (sections to be read) | (to be written) |
| [open] | `sess.cmdsn`: CmdSN, ExpCmdSN, MaxCmdSN and StatSN windowing and initiator task tags (M3) | RFC 7143 (sections to be read) | (to be written) |
| [open] | `sess.read`: issue a READ and reassemble Data-In PDUs by offset with a total-length cap (M3) | RFC 7143 (sections to be read); `scsikit` | (to be written) |
| [open] | `sess.sense`: a SCSI response with check condition carries sense data to `scsikit` (M3) | RFC 7143; `scsikit` | (to be written) |
| [open] | `sess.logout`: logout and connection close handling, and async messages ignored safely (M3) | RFC 7143 (sections to be read) | (to be written) |
| [open] | `hostile.sweep`: mutated and truncated PDUs cause errors and never a panic or an unbounded allocation (M3) | AGENTS.md invariant | (to be written) |
| [open] | `net.tcp3260`: a std TCP adapter on the iSCSI port with timeouts (M4) | IANA service-names `iscsi-target` 3260 (RFC 7143) | (to be written) |
| [open] | `cli.bin`: `iscsikit-cli discover|inquire|read` with the CHAP secret from the environment, never from arguments (M4) | PLAN.md | (to be written) |
| [open] | `disk.bytesource`: a LUN is a `diskkit::ByteSource` behind a feature, reads rounded out to whole blocks (M4) | `diskkit/src/source.rs` | (to be written) |
| [open] | `live.target`: discover, log in with CHAP and read the first blocks of a target the owner names (M5) | owner decision D6 | (to be written) |
