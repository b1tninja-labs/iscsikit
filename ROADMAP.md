# iscsikit roadmap: the obligation matrix

Written 2026-12-19. `PLAN.md` holds the scope and what is not built. Rows are `Status | Obligation | Anchor | Test`; the
row id leads the Obligation cell and the milestone closes it.

Status: `[open]` is unbuilt, and every test cell says `(to be written)` because no code or test exists. `[ok]` is reserved for a row
whose named test exists and passed. In the Anchor column, "found by search, not read in full" means a `primarysource` search
returned the section; "sections to be read" means the row's detail must be checked against the text before it is built (after the M0 pass of 2026-12-19 no RFC row carries it; `docs/sources.md` lists what was read and what was not);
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
| M6 | Writes, explicitly enabled, solicited data only | write.optin, sess.write, sess.r2t, sess.write_errors, live.write |
| Later | Target authentication; unsolicited write data; task management | auth.mutual, sess.write_unsolicited, sess.tmf |

## Obligations

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [open] | `src.read`: read the RFC 7143 sections each row cites with errata and record them in `docs/sources.md` (M0) | RFC 7143; RFC 3721; RFC 3722; RFC 1994; RFC 1982; RFC 3454; RFC 3629; RFC 3723; RFC 7144; errata recorded per document (`docs/sources.md`, Read and Not read) | (to be written) |
| [open] | `src.gaps`: record that T10 documents are absent and CRC-32C is absent from `cryptokit` and what each blocks (M0) | docs/sources.md (Gaps; CRC-32C as RFC 7143 states it) | (to be written) |
| [open] | `kit.stubs`: every `[open]` row has an ignored test stub that names it (M0) | this file | (to be written) |
| [open] | `pdu.bhs`: basic header segment for the initiator opcodes the project uses (including Data-Out and R2T), reserved bits sent as zero and ignored on receipt, unknown opcodes an error (M1) | RFC 7143 11 (paragraph 2), 11.1, 11.2, 11.2.1, 11.3, 11.4, 11.7, 11.8, 11.9, 11.10 to 11.15, 11.17, 11.18, 11.19 | (to be written) |
| [open] | `pdu.ahs`: additional header segments parsed with a size cap (M1) | RFC 7143 11.1, 11.2.1.5, 11.2.2 to 11.2.2.4, 11.3.4, 11.3.5 | (to be written) |
| [open] | `pdu.digest`: header and data digests with CRC-32C, verified before any field is acted on, with the lengths that locate it bounded first, and a PDU failing its data digest discarded and followed at ERL 0 by logout or abort, no data digest on an empty data segment, digests covering padding (M1) | RFC 7143 7.8, 11.1, 11.2.3, 13.1, A.4; blocked on D7 if `cryptokit` lacks CRC-32C | (to be written) |
| [open] | `text.keys`: key=value text parsing, the negotiation functions for each key type, a full-feature text exchange ended with the F bit and reset on a repeated key except keys that allow repetition such as `TargetAddress`, aliases never used to identify or authenticate, and a size cap (M1) | RFC 7143 4.2.7.1, 4.2.7.2, 6.1, 6.2, 6.2.1, 6.2.2, 6.4, 4.2.7.3 to 4.2.7.6, 9.4, 13.2 to 13.22, 13.25; RFC 3722 1, 4, 5, 6, 7, 8; RFC 3454 2 to 7, appendices A, B and C (tables partly read); RFC 3629 3, 4, 10; RFC 3721 2; RFC 3722 3; RFC 7143 13.6, 13.7 | (to be written) |
| [open] | `login.phases`: the security, operational and full-feature phase transitions and the transit and continue bits, redirection, and closing on a non-zero Status-Class or any PDU other than a Login Response, TSIH 0 for a new session with ISID, TSIH and CID constant through the login, the leading CmdSN repeated and ExpStatSN acknowledging Login Responses (M2) | RFC 7143 4.2.4, 6.3 to 6.3.3, 6.3.5, 10.1.1, 11.12.5 to 11.12.9, 11.13.4, 8.1.3, 11.12, 11.13, 11.13.5 | (to be written) |
| [open] | `login.negotiate`: negotiate the operational parameters the read and write paths depend on, each with a default and a refusal rule, `TaskReporting` offers including `RFC3720` and `ResponseFence` if negotiated at all (M2) | RFC 7143 6.2, 7.12, 13.1, 13.2, 13.10 to 13.21, 13.23; RFC 7144 7.1.1 | (to be written) |
| [open] | `auth.chap`: CHAP with MD5 per the iSCSI use of RFC 1994, secret never in `Debug` or logs, login aborted for a secret under 96 bits (IPsec cannot be verified), connection aborted on a security response outside the step definition, no fall back to `None` when a secret is configured (design choice), CHAP name configurable apart from the iSCSI name, random secrets of up to 128 bits accepted and the secret source protected, only the keys section 12 lists in the security stage (M2) | RFC 7143 9.2, 9.2.1, 12, 12.1, 12.1.3; RFC 1994 2.3, 4.1; RFC 3723 2.1, 2.4.1, 3.1, 5.8.3 | (to be written) |
| [open] | `auth.mutual`: target authentication (mutual CHAP), mandatory to implement: a fresh unpredictable Identifier and Challenge, reflection refused (later than M2, see PLAN.md) | RFC 7143 9.2.1, 12.1.3; RFC 3723 2.1, 2.4.1; RFC 1994 2.3, 4.1 | (to be written) |
| [open] | `disc.sendtargets`: discovery session and SendTargets reply parsing (M2) | RFC 7143 4.3, 7.4, Appendix C, 13.3, 13.4, 13.8, 13.21, 11.10, 11.11; RFC 7143 9.3.3; RFC 3721 1, 3 | (to be written) |
| [open] | `sess.cmdsn`: CmdSN, ExpCmdSN, MaxCmdSN and windowing, StatSN tracking, initiator task tags, the CmdSN gap plugged after a rejected non-immediate command if the session continues, and a NOP-Out reply to a target ping (M3) | RFC 7143 4.2.2.1, 4.2.2.2, 7.3, 11.17.1, 10.4, 11.2.1.8, 11.19, 11.3.2, 11.3.3, 11.4.9 to 11.4.11, 11.17.3, 11.18; RFC 1982 2, 3.1, 3.2 | (to be written) |
| [open] | `sess.read`: issue a READ and reassemble Data-In PDUs by offset with a total-length cap, status accepted in the final Data-In, residuals honoured only when O or U is set (both set is a protocol error), a short read never reported as full, empty data segments accepted and the A bit ignored (M3) | RFC 7143 4.2.2.4, 4.2.5.1, 4.2.5.2, 4.2.5.3, 11.3, 11.4.1, 11.4.5, 11.7.3, 11.7, 13.12, 13.13, 13.18, 13.19, D.2.2 (illustrative); `scsikit` (T10 absent) | (to be written) |
| [open] | `sess.sense`: a SCSI response with check condition carries sense data to `scsikit`, and a non-zero Response code fails the command with Status and flags ignored (M3) | RFC 7143 10.2, 11.4.2, 11.4.3, 11.4.7; RFC 7144 5.2.1, 5.2.2; `scsikit` (T10 absent) | (to be written) |
| [open] | `sess.logout`: logout and connection close handling, and async messages acted on as 11.9.1 requires, on a command timeout where the session is to continue, a close-the-connection logout (task management is the later row `sess.tmf`), and a session restart, when chosen, that fails outstanding requests and reinstates if the same I_T nexus is wanted (M3) | RFC 7143 4.2.6, 6.3.5, 7.11, 7.14, 7.15, 8.1.3, 11.9.1, 11.14, 11.15, 11.18 | (to be written) |
| [open] | `hostile.sweep`: mutated and truncated PDUs cause errors and never a panic or an unbounded allocation, and a format error drops the session's connections, and an R2T for no outstanding write, outside its bounds, or with a length of zero or above `MaxBurstLength` is an error (M3) | robustness goal of this row (no RFC anchor); RFC 7143 7.3, 7.7, 7.8, 7.9, 7.10, 7.12, 7.13, 11.8, 11.17 | (to be written) |
| [open] | `net.tcp3260`: a std TCP adapter on the iSCSI port with timeouts and an exclusive socket (M4) | IANA service-names `iscsi-target` 3260 (RFC 7143); RFC 7143 10.3, 15; RFC 3723 5.8.3 | (to be written) |
| [open] | `cli.bin`: `iscsikit-cli discover|inquire|read` (and `write` only behind an explicit enable flag, M6) with the CHAP secret from the environment, never from arguments (M4) | PLAN.md | (to be written) |
| [open] | `disk.bytesource`: a LUN is a `diskkit::ByteSource` behind a feature, reads rounded out to whole blocks (M4) | `diskkit/src/source.rs` | (to be written) |
| [open] | `live.target`: discover, log in with CHAP and read the first blocks of a target the owner names (M5) | owner decision D6 | (to be written) |
| [open] | `write.optin`: client and CLI are read-only unless the caller enables writes explicitly, and a disabled session cannot emit a write command or Data-Out (M6) | owner decision D5 (`PLAN.md`, Writes) | (to be written) |
| [open] | `sess.write`: a WRITE command with the W and F bits and the Expected Data Transfer Length, `ImmediateData=No` and `InitialR2T=Yes` offered, status and residuals checked so a short write is never reported as complete (M6) | RFC 7143 4.2.5.2, 11.3, 11.3.1, 11.3.4, 11.4, 11.4.5, 13.10, 13.11; `scsikit` (T10 absent) | (to be written) |
| [open] | `sess.r2t`: every valid R2T honoured with all the requested data in the order received: Target Transfer Tag and LUN copied, offsets inside the R2T range, DataSN from 0 per sequence, F on the last PDU, each PDU within the target's `MaxRecvDataSegmentLength`, the sequence within `MaxBurstLength`, data PDUs and sequences in order as negotiated, data resendable until the command ends (M6) | RFC 7143 4.2.2.4, 4.2.5.2, 11.7, 11.7.1, 11.7.4, 11.7.5, 11.8, 13.12, 13.13, 13.17 to 13.19 | (to be written) |
| [open] | `sess.write_errors`: a write with unknown outcome is reported as unknown and not reissued (design choice); a command timeout closes the connection; a rejected write command's CmdSN gap is plugged or the session ended; a recovery R2T is honoured like any other; a check condition for a digest error fails the write (M6) | RFC 7143 7.3, 7.8, 7.11, 10.6, 11.4.7, 11.8, 11.17 | (to be written) |
| [open] | `live.write`: write and read back on a scratch target the owner names for writing (M6) | owner decision D6; naming a target for reads does not cover writes | (to be written) |
| [open] | `sess.write_unsolicited`: immediate data and unsolicited Data-Out within `FirstBurstLength`, only as `ImmediateData` and `InitialR2T` allow, all of it or `FirstBurstLength` when separate PDUs are used, in command order (later than M6) | RFC 7143 4.2.5.2, 11.3.4, 11.7.1, 13.10, 13.11, 13.14 | (to be written) |
| [open] | `sess.tmf`: ABORT TASK as an immediate request on the same connection with RefCmdSN and the referenced task tag, its response handled, the CmdSN gap it can plug accounted for (later than M6) | RFC 7143 4.2.3, 7.11, 11.5, 11.6 | (to be written) |
