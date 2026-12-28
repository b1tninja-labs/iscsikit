# iscsikit sources

Queried through the `primarysource` tools on 2026-12-19. Nothing was downloaded. "Readable" means the tools return it;
it does not mean the sections a row needs were read. The section numbers below come from the `rfc_read` and `rfc_outline`
output, never from memory. M0 read pass: 2026-12-19, `rfc_read` for the sections listed under "Read", `rfc_errata`
(status `all`) for RFC 7143, RFC 1994 and RFC 3721.

| Document | State | Note |
|---|---|---|
| RFC 7143 | readable; PROPOSED STANDARD; current; obsoletes RFC 3720, 3980, 4850, 5048; updates RFC 3721 | M0: the sections under "Read" were read; the ones under "Not read" were not. Errata: none (`rfc_errata`, status all, and `rfc_info`, as of 2026-10-29) |
| RFC 3721 | readable; informational; updated by RFC 7143 | M0: section 3 read. Errata: none |
| RFC 1994 | readable; DRAFT STANDARD; current; updated by RFC 2484 | M0: section 4.1 read. Errata: none. RFC 2484 (PPP LCP internationalisation option) is not read and is not cited by RFC 7143 section 12.1.3 |
| RFC 4171 | readable | iSNS, not built |
| RFC 7146 | readable | IPsec, not built |
| RFC 4544 | obsolete, successor RFC 7147 | MIB: out of scope |
| T10 SAM, SPC, SBC | absent | see `scsikit` |
| IANA service names | readable | `iscsi-target` 3260 tcp and udp, reference RFC 7143 |

## Read (M0, 2026-12-19)

RFC 7143, each section read in full through `rfc_read` unless noted.

| Row | Sections read |
|---|---|
| `pdu.bhs` | 11.1, 11.2 with 11.2.1 to 11.2.1.8, 11.3 (11.3.1 to 11.3.6), 11.4 (11.4.1 to 11.4.11), 11.7 (11.7.1 to 11.7.7), 11.9 (11.9.1 to 11.9.4), 11.10, 11.11, 11.12, 11.13, 11.14, 11.15, 11.19 |
| `pdu.ahs` | 11.2.1.5, 11.2.2 with 11.2.2.1 to 11.2.2.4, 11.3.4, 11.3.5 |
| `pdu.digest` | 11.2.3, 13.1, A.4 |
| `text.keys` | 6.1, 6.2 with 6.2.1 and 6.2.2, 13.2 to 13.21 (13.22 only its first lines) |
| `login.phases` | 6.3 with 6.3.1 to 6.3.6, 11.12 (11.12.1 to 11.12.10), 11.13 (11.13.1 to 11.13.8) |
| `login.negotiate` | 6.2, 13.1, 13.2, 13.10 to 13.21 |
| `auth.chap` | 12.1, 12.1.3; RFC 1994 4.1 |
| `disc.sendtargets` | Appendix C, 13.3, 13.4, 13.8, 13.9, 13.21, 11.10.4, 11.11; RFC 3721 3 |
| `sess.cmdsn` | 4.2.2.1, 4.2.2.2, 11.3.2, 11.3.3, 11.4.9 to 11.4.11, 11.19 |
| `sess.read` | 11.3, 11.4.5 (11.4.5.1 to 11.4.5.3), 11.7, 13.12 to 13.14, 13.18, 13.19 |
| `sess.sense` | 11.4.2, 11.4.3, 11.4.7 (11.4.7.1, 11.4.7.2), 11.7.3 |
| `sess.logout` | 11.14 (11.14.1 to 11.14.5), 11.15 (11.15.1 to 11.15.4), 11.9.1, 11.17, 11.18 |

Second M0 pass, 2026-12-19: RFC 7143 11.17 (11.17.1 to 11.17.4), 11.18 (11.18.1 to 11.18.3) and 4.2.5 (4.2.5.1 to 4.2.5.4) were read in full through `rfc_read`; errata for RFC 7143 remain none. Rows citing them: `pdu.bhs`, `sess.cmdsn`, `sess.read`, `hostile.sweep`, `sess.logout`.

Facts the rows now rest on (all from the sections above; quote the text, not this summary, when building):

- Opcodes (11.2.1.2): initiator 0x00 NOP-Out, 0x01 SCSI Command, 0x02 Task Management Request, 0x03 Login Request, 0x04 Text
  Request, 0x05 SCSI Data-Out, 0x06 Logout Request, 0x10 SNACK, 0x1c to 0x1e vendor; target 0x20 NOP-In, 0x21 SCSI Response,
  0x22 Task Management Response, 0x23 Login Response, 0x24 Text Response, 0x25 SCSI Data-In, 0x26 Logout Response, 0x31 R2T,
  0x32 Async Message, 0x3c to 0x3e vendor, 0x3f Reject. "All other Opcodes are unassigned."
- BHS is 48 bytes (11.2.1); TotalAHSLength counts 4-byte words and is 0 when there is no AHS (11.2.1.5); DataSegmentLength is
  in bytes, excluding padding (11.2.1.6); every segment and digest is padded to 4 bytes (11.2, 11.1); Response PDUs have no AHS
  (11.2).
- AHS types (11.2.2.1): 1 Extended CDB, 2 Bidirectional Read Expected Data Transfer Length, 0 and 3 to 63 reserved; the AHSType
  top two bits are reserved. Extended CDB AHS must not be used when CDBLength is below 17 (11.2.2.3).
- The Login Phase uses a single Initiator Task Tag, one outstanding Login Request at a time, and the default
  MaxRecvDataSegmentLength (6.3). Stage codes: 0 security, 1 operational, 3 full feature (11.12.3). Version-max and
  Version-min are both 0x00 (11.12.4). Status-Class 0 success, 1 redirect, 2 initiator error, 3 target error; a non-zero class
  means both ends close the TCP connection (11.13.5).
- Text: key=value pairs, each followed by one NUL, may span PDUs through the C bit (6.1); a receiver must accept at least 8192
  bytes of key=value data in a negotiation, 64 KiB when the authentication method needs it (6.1); the default maximum simple
  value is 255 bytes (6.1); `None`, `Reject`, `Irrelevant`, `NotUnderstood` are reserved (6.2). Defaults read in 13.x:
  MaxRecvDataSegmentLength 8192 (range 512 to 2**24 - 1), MaxBurstLength 262144, FirstBurstLength 65536, InitialR2T Yes,
  ImmediateData Yes, MaxConnections 1, ErrorRecoveryLevel 0, DataPDUInOrder Yes, DataSequenceInOrder Yes, HeaderDigest and
  DataDigest None, SessionType Normal.
- CHAP (12.1.3): `CHAP_A`, `CHAP_I`, `CHAP_C`, `CHAP_N`, `CHAP_R`; algorithm 5 is CHAP with MD5 and initiators must always offer
  it; C and R are binary values of at most 1024 bytes in binary form. RFC 1994 4.1: the Response Value is the hash over the Identifier, then the secret, then the Challenge Value; the Response Value is 16 octets for MD5 and the Challenge length is independent of the hash.
- Command numbering (4.2.2.1): CmdSN, ExpCmdSN, MaxCmdSN use RFC 1982 serial number arithmetic with SERIAL_BITS 32; the window is
  ExpCmdSN to MaxCmdSN inclusive; an update with MaxCmdSN below ExpCmdSN - 1 is ignored; a PDU's MaxCmdSN or ExpCmdSN only
  replaces the local value when greater. StatSN (4.2.2.2) is a per-connection plain mod 2**32 counter.
- SendTargets (Appendix C): one Text Request with exactly one key; `SendTargets=All` on a discovery session only; an empty value
  on a normal session; the response is `TargetName` records each each with zero or more `TargetAddress=host[:port],tag` lines (Appendix C paragraph 19) and no other
  keys; long responses use the Target Transfer Tag continuation (11.10.4).
- Sense (11.4.7): data segment is a two-byte SenseLength, the sense data, then optional response data; CHECK CONDITION (0x02)
  must carry sense data. The sense bytes themselves are a T10 SPC layout and are not read (see gaps).
- Reject (11.17): opcode 0x3f; Reason byte 0x02 data digest error, 0x03 SNACK reject, 0x04 protocol error, 0x05 command not
  supported, 0x06 too many immediate commands, 0x07 task in progress, 0x08 invalid data ack, 0x09 invalid PDU field, 0x0a long
  op reject, 0x0c waiting for logout; 0x01 reserved; 0x0b is deprecated, MUST NOT be used, and a receiver treats it as a
  negotiation failure that ends the Login Phase and the TCP connection (11.17.1 Note 3, pointing at 7.12, not read). The data
  segment is the complete header of the bad PDU without its digest (11.17.4). StatSN advances after a Reject; ExpCmdSN and
  MaxCmdSN carry their usual values (11.17.3). The Initiator Task Tag field is 0xffffffff.
- NOP-Out (11.18): opcode 0x00; the Initiator Task Tag is valid only for a ping that wants a NOP-In, otherwise 0xffffffff with
  the I bit 1 and CmdSN not advanced (11.18.1); an initiator MUST answer a NOP-In whose Target Transfer Tag is not 0xffffffff
  with a NOP-Out copying that tag and the LUN, and SHOULD NOT answer any other NOP-In (11.18, 11.18.2); ping data is limited to
  MaxRecvDataSegmentLength (11.18.3).
- Full feature phase (4.2.5): connection allegiance, so a response and its data PDUs return on the connection that carried the
  command (4.2.5.1); initiator tags are unique session-wide and the other fields of task PDUs must match the task's
  instantiation, else a protocol error (4.2.5.3); a read implicitly solicits all of its data and initiators SHOULD NOT
  scoreboard transferred data, since the target computes residuals (4.2.5.2). The unsolicited-data rules in 4.2.5.2 concern
  writes and are out of scope under D5 (superseded 2026-12-25: writes are planned).
- Logout (11.14, 11.15): reason 0 close the session, 1 close the connection, 2 remove the connection for recovery; the
  response codes are 0 closed, 1 CID not found, 2 recovery unsupported, 3 cleanup failed. Async event 1 (logout request) and
  events 2 and 3 (drop notifications) are defined in 11.9.1.

## Not read

Rows stay `[open]` where their cited text is only partly read.

- RFC 7143 sections 4.2.1, 4.2.3, 4.2.4, 4.2.6, 4.2.7 and the rest of 4.x, 6.4, section 7 (error handling and recovery, including 7.7 format errors, 7.8 digest errors, 7.9 sequence errors),
  section 8 (state diagrams), 9 (security considerations, including 9.2), 10, 11.5, 11.6, 11.8, 11.16, the
  remainder of 13.22 to 13.26, 14, 15, Appendix A except A.4, Appendix B (login examples) and Appendices D and E.
- RFC 7143 7.3 (use of Reject in recovery), 7.12 (negotiation failures, cited by 11.17.1 Note 3), 7.7 to 7.9 and 7.13 are not
  read; the Reject reaction rules in a hostile sweep depend on them.
- RFC 1994 sections 1 to 3, 4.2 and the security considerations; RFC 2484. RFC 3721 sections 1, 2 and the appendices.
- Data-In ordering rules beyond 11.7.6 (the interaction of DataSN, DataPDUInOrder and gaps is in section 7 and Appendix D).
- Wire-level test vectors for login (Appendix B) and the read example (Appendix A.1) were not read.

## Gaps and what each blocks (`src.gaps`)

| Gap | Blocks | State |
|---|---|---|
| T10 SAM, SPC, SBC are absent from every collection | `scsikit`, so `sess.read` and `sess.sense` (CDB, sense data and INQUIRY layouts) | Owner decision D8. Nothing here guesses a SCSI layout. RFC 7143 only names SCSI status values (11.4.2) and iSCSI-to-SCSI sense mappings (11.4.7.2), cited as ASC and ASCQ pairs in the RFC's own table |
| `cryptokit` has CRC-32 and no CRC-32C | `pdu.digest` | Owner decision D7; see next section |
| MD5 for CHAP | `auth.chap` | `cryptokit` `hash.md4` and MD5 rows are named in the memo, not verified here |

## CRC-32C as RFC 7143 states it (owner decision D7)

RFC 7143 13.1 names the digest `CRC32C`, calls it a 32-bit CRC with generator `0x11edc6f41`, and says it MUST be implemented by
every initiator and target. The generator is printed with its x**32 term (a 33-bit constant). The RFC cites [RFC3385] and
[Castagnoli93] for the choice and does not name any other implementation or table.

What 13.1 specifies (paragraph refs from `rfc_read`):

1. Bit order (13.1 bullet 1): the PDU bits are the coefficients of M(x), bit 7 of the lowest-numbered byte first as the most
   significant coefficient.
2. Preset (bullet 2): "The most significant 32 bits are complemented."
3. Division (bullet 3): multiply by x**32, divide by G(x), remainder R(x) of degree 31 or less.
4. Output (bullet 4): the bit sequence of R(x) is complemented, and the result is the CRC.
5. Mapping to the digest word (bullet 6): the x**31 coefficient goes to bit 7 of the lowest-numbered digest byte, down to x**0
   in bit 0 of the highest-numbered byte.
6. Residue (last bullet): a CRC computed over a segment extended by its own CRC always gives the remainder `0x1c2d19ed`, "in
   its polynomial form (i.e., not mapped as the digest word)".
7. Scope: the header digest covers the header and the data digest covers the PDU data, "each including the padding bytes, if
   any" (11.2.3); padding SHOULD be zero and is included in the CRC (13.1). A zero-length data segment has no data digest
   (11.2.3). Digests are not counted in the length fields (11.2.3). When negotiated, a digest MUST be used for every PDU in
   the full feature phase (13.1); the default is None.

Test vectors in A.4 (hexadecimal, digest bytes as transmitted): 32 bytes of 0x00 gives `aa 36 91 8a`; 32 bytes of 0xff gives
`43 ab a8 62`; bytes 0x00 to 0x1f ascending give `4e 79 dd 46`; 0x1f to 0x00 descending give `5c db 3f 11`; the 48-byte Read(10)
Command PDU printed in A.4 gives `56 3a 96 d9`.

Not stated by the RFC (do not attribute these to it): a reflected polynomial constant, an "init = 0xFFFFFFFF, xorout =
0xFFFFFFFF" phrasing, any lookup-table or hardware (SSE4.2) method, and a byte order beyond the mapping in item 5. The
parameter set implied by items 1 to 4 and the vectors can be checked mechanically against the A.4 vectors; whichever shape
`cryptokit` adopts, the A.4 vectors and the residue are the RFC's own acceptance tests. Whether the existing `cryptokit` CRC-32
row can be parameterised or a separate CRC-32C row is added is for the owner under D7.

## What was not done

No connection to any host, no credentials, no download, no code and no `Cargo.toml`. No decision D1 to D8 was taken.

## Read in the third pass (2026-12-19)

Queried through the `primarysource` `rfc_*` tools; nothing was downloaded and nothing connected anywhere. Section numbers and
paragraph marks are as `rfc_read` returned them. `rfc_errata` (status all) for RFC 7143 and RFC 2484: none (re-run this pass).
`rfc_info` for RFC 2484: PROPOSED STANDARD, current, updates RFC 1570, RFC 1994 and RFC 2284, errata none.

### Read

| Document | Sections read in full | Rows they touch |
|---|---|---|
| RFC 7143 | 7.1.1 to 7.1.5 (7.1.4.1 to 7.1.4.4 included), 7.2 (7.2.1, 7.2.2), 7.3, 7.4 (7.4.1 to 7.4.3), 7.5 (7.5.1, 7.5.2), 7.6, 7.7, 7.8, 7.9, 7.10, 7.11, 7.12, 7.13, 7.14, 7.15 | `hostile.sweep`, `sess.logout`, `sess.cmdsn`, `sess.read`, `login.phases`, `login.negotiate`, `disc.sendtargets` |
| RFC 7143 | 8 (intro), 8.1.1, 8.1.2, 8.1.3 (initiator connection diagram and table), 8.2.1, 8.2.2, 8.3.1 to 8.3.4. 8.1.4 (target connection diagram) and 8.2 diagram text were not read; the target side is not built | `login.phases`, `sess.logout` |
| RFC 7143 | 9 (intro), 9.1, 9.2 (9.2 paragraphs 1 to 7), 9.2.1 (paragraphs 1 to 18) | `auth.chap`, `login.phases` |
| RFC 7143 | 12.1.3 read again (paragraphs 1 to 19), 11.12.3 re-read | `auth.chap`, `login.phases` |
| RFC 7143 | Appendix B (paragraphs 1 to 105), A.4 re-read | `login.phases`, `auth.chap`, `pdu.digest` |
| RFC 2484 | whole document: 1, 2, 3, 4.1, 5 (sections 6 to 9 are acknowledgements and addresses) | `auth.chap` (no change; see below) |

### Findings that change a row

1. Reject in recovery (7.3). A target MUST NOT implicitly terminate an active task by a Reject; the task is concluded by a
   Response PDU, so the initiator can expect a Response after a Reject for a non-command PDU, and "The non-command Rejects only have diagnostic value in logging the errors, and they can be used for retransmission decisions by the initiators" (7.3 paragraphs 1
   and 2). A Reject on a command PDU discards the command and the target sends nothing more for it (paragraph 1). The CmdSN of a
   rejected non-immediate command MUST NOT be considered received, a gap is to be assumed, and "the initiator MUST plug the CmdSN
   gap in order to continue to use the session", either by transmitting a command PDU with the same CmdSN or by aborting the task
   (paragraph 3, which points at 7.11). Row `sess.cmdsn` and `hostile.sweep` need a Reject-of-a-command state in the initiator
   model: the rejected CmdSN is a gap that must be closed before the window can be trusted.
2. Negotiation failure (7.12). A failure is: no acceptable choice for a negotiated key, an unacceptable declared value, a Text
   Request that timed out, or a Text Request answered with a Reject (paragraphs 2 to 5). During login any such failure MUST end
   the Login Phase and the connection (paragraph 7, rule a). In the full feature phase the whole negotiation sequence, which
   may be several Text Requests with one Initiator Task Tag, ends, and partial results MUST be discarded so the earlier agreed
   values stay (paragraph 8, rule b). This settles 11.17.1 Note 3: a Reject with the deprecated reason 0x0b is a negotiation
   failure, so in login it ends the connection. Row `login.negotiate` and `text.keys` need a "commit only on success" rule for
   the Full Feature Phase and a "close on any failure" rule for login.
3. What an ERL 0 initiator does (7.1.5, 7.1.4, 7.7, 7.8, 7.9, 7.13, 7.14, 7.15). ErrorRecoveryLevel 0 is "Session recovery class"
   only; digest failure recovery (within-connection and within-command, SNACK and recovery R2T) is level 1 and connection
   recovery is level 2 (7.1.5 paragraph 8). Implementations MUST support level 0 (7.1.5 paragraph 12); a party that attempts
   recovery beyond the negotiated level "MAY fail" (paragraph 11); the lower of the two exchanged values is operational
   (paragraph 4). Session recovery closes all TCP connections, terminates outstanding SCSI commands with an appropriate
   service response and restarts the session on new connections (7.1.4.4 paragraph 2), and "very simple initiators and targets
   MAY perform session recovery on all iSCSI errors" (7.1.4.4 paragraph 1). The consequences for the rows:
   - Format error (7.7): illegal header field contents other than the Opcode, or inconsistent contents, and every
     initiator-detected PDU construction error. The receiver MUST immediately terminate all transport connections in the
     session and escalate to session recovery (7.7 paragraph 5). Examples given: NOP-In with a valid TTT but an invalid LUN,
     NOP-In with a valid ITT and also a valid TTT, SCSI Response with CHECK CONDITION and DataSegmentLength 0 (7.7 paragraph 7).
     This is the rule for `hostile.sweep` malformed PDUs. Section 7.10 says an implementation is not required to do an
     exhaustive conformance check beyond what the RFC requires, so the row must list which checks are required rather than
     claim a full check.
   - Header digest error (7.8 paragraph 2): the receiver MUST either discard the header and all data up to a later PDU, or close
     the connection; the length field may be corrupt, so a later PDU can only be found by other means such as a Sync and
     Steering layer. This RFC reading does not describe such a layer in the sections read, so an ERL 0 initiator has only one
     safe choice, to close the connection (an inference from the text, not a sentence in the RFC).
   - Data digest error on the initiator (7.8 paragraphs 8 to 17): the PDU MUST be discarded. For a Data-In PDU the initiator
     MUST do a) SNACK or b) abort the task and end the command with an error. For a response or unsolicited PDU it MUST do
     a) SNACK, b) log out the connection for recovery, or c) log out to close the connection. At ERL 0 SNACK is outside the
     negotiated level, so the options left are abort (b) and logout-to-close (c). A discarded unsolicited PDU still advanced
     StatSN, so it is treated as a lost response, discarded whole including its header (7.8 paragraph 18).
   - Sequence error (7.9): an out-of-order DataSN or an ExpDataSN that implies missing data, implies a digest error and MUST be handled as 7.8 says (7.9 paragraphs 1 and 2); missing status from a StatSN gap MUST also be handled as 7.8 describes (paragraph 3); duplicate R2TSN or DataSN MUST be discarded (paragraph 4).
   - Protocol errors (7.13): all violations of PDU exchange sequences, "can only be addressed by fixing the implementations".
   - Connection failure (7.14 paragraphs 2 to 6): the initiator MUST do connection recovery (level 2), a close-the-connection logout with reissue (needs level 1, 7.14 paragraph 4), or session recovery, so at level 0 only session recovery is open; either side may escalate to session recovery and the other MUST give it precedence;
     immediate commands are not recoverable across a connection failure. Session errors (7.15): reset or close all
     transport connections, terminate every outstanding request with an appropriate response before a new session, and use
     session reinstatement (6.3.5) if the same I_T nexus is meant.
   - Retry (7.2.1): resend with the original ITT, attributes and CmdSN on the same connection, only to plug a CmdSN gap, never to
     request retransmission. Whether a retry counts as ERL 0 behaviour is not stated in 7.2.1; the text lists "requests not
     acknowledged for a long time" and the retry under within-connection recovery in 7.1.4.2 paragraph 2. Row `sess.cmdsn`
     must therefore treat the retry as optional and the default as: abort the task or escalate to session recovery. This is an
     open question for the owner, not decided here.
   - ULP timeout (7.11 paragraph 2): if the initiator intends to continue the session it MUST abort the command, by a Task
     Management Function Request or a close-the-connection logout. Task management is not in the PDU rows of `pdu.bhs` (11.5 and
     11.6 are unread and not cited), so a read-only initiator that does not send it must escalate to logout or reset.
   - Timers (7.5): Time2Wait and Time2Retain apply when a full feature connection is taken out of service (7.5.1 defaults to the
     negotiated DefaultTime2Wait and DefaultTime2Retain, 7.5.2 to the values in the Logout Response or Async Message). Under
     ERL 0 no reassignment is attempted, but Time2Wait still sets the minimum wait before reconnecting (11.9.1 paragraphs 6 and 12) or retrying a logout answered 2 or 3 (11.15.3 paragraph 3).
4. State diagrams (8.1.2, 8.1.3, 8.3). Initiator connection states: S1 FREE, S2 XPT_WAIT, S4 IN_LOGIN, S5 LOGGED_IN, S6 IN_LOGOUT,
   S7 LOGOUT_REQUESTED, S8 CLEANUP_WAIT; S5, S6 and S7 are the Full Feature Phase (8.1.3 paragraph 8). There is no S3 on the
   initiator (it is "Illegal", 8.1.1). Transition table, row to column (8.1.3 paragraph 11): S1 to S2 T1; S2 to S1 T2, to S4 T4;
   S4 to S1 T7, to S5 T5; S5 to S1 T8, to S6 T9, to S7 T11, to S8 T15; S6 to S1 T13, to S5 none, to S6 T14, to S8 T17; S7 to
   S1 T18, to S6 T10, to S7 T12, to S8 T16; S8 has no outgoing transition in the standard diagram (the cleanup diagram, 8.2,
   takes over). Events: T5 is the final Login Response with Status-Class 0; T7 is a final Login Response with a non-zero
   Status-Class, a login timeout, a transport disconnect or reset, an internal transport timeout, or a successful
   "close the session" Logout Response on another connection, and in all of them the transport connection is closed (8.1.2
   paragraphs 20 to 27); T9 and T10 start a Logout; T11 and T12 are an Async Message with AsyncEvent "Request Logout" (T14 is the
   same event again); T13 is a successful Logout Response; T15 and T16 are a transport timeout, reset or disconnect, an Async
   "Drop connection" for this CID, or an Async "Drop all connections"; T17 is a failed or timed-out Logout or any T15 event.
   The text and tables govern, the diagrams only illustrate (8 paragraph 4). The ASCII diagram of 8.1.3 and the table agree
   on the transitions listed above. Session states for an initiator: Q1 FREE, Q3 LOGGED_IN, Q4 FAILED; N1 (a connection reached
   LOGGED_IN) takes Q1 to Q3, N3 (graceful close) takes Q3 to Q1, N5 (session failure) takes Q3 to Q4, N4 (continuation
   succeeded) takes Q4 to Q3, N6 (session state timeout or reinstatement cleared it) takes Q4 to Q1 (8.3.1, 8.3.4). The
   cleanup machine (8.2.1, 8.2.2) has R1 CLEANUP_WAIT, R2 IN_CLEANUP, R3 FREE and transitions M1 to M4; its diagram (L6925 to
   L7030) was not read, only the descriptions. These tables are the natural source for the `login.phases` and `sess.logout`
   state enums, and a test can assert that no undefined cell is reachable.
5. CHAP rules (9.2, 9.2.1, 12.1.3). Rules that bind an initiator:
   - 9.2 paragraph 4: an initiator that gets a response whose keys or values are not those of the step definition MUST abort
     the connection. 9.2 paragraph 5 says a target answers with a Login reject, "Initiator Error" or "Missing Parameter" for
     structural faults, and "Authentication Failure" for a wrong CHAP response. The reflection attack it names is a peer that
     omits CHAP_R, reuses the target's challenge, and reflects the response.
   - 9.2.1 paragraph 1: CHAP is mandatory to implement, including the target authentication option.
   - 9.2.1 paragraph 2: implementations MUST support up to 128-bit random CHAP secrets, with a way to generate them and accept them
     from an external source, and MUST NOT provide secret generation or expansion other than random generation.
   - 9.2.1 paragraphs 3 and 4: where a secret has fewer than 96 random bits an administrative entity MUST enforce IPsec
     encryption (9.3.2); secrets MUST be an integral number of bytes; a compliant implementation SHOULD NOT go on to send CHAP_R
     unless it can verify that the secret is at least 96 bits or that IPsec protects the connection. `iscsikit` has no IPsec
     (RFC 7146 is not built), so a secret of fewer than 96 bits, which in whole bytes means fewer than 12 octets, is to be
     refused unless the owner decides otherwise. The RFC counts random bits, not bytes of a passphrase, so a byte count is
     a floor and not proof of strength.
   - 9.2.1 paragraph 5: a secret used for initiator authentication MUST NOT be configured for target authentication and
     conversely; and "If the CHAP response received by one end ... is the same as the CHAP response that the receiving endpoint
     would have generated for the same CHAP challenge, the response MUST be treated as an authentication failure and cause the
     connection to close". This needs the initiator to compute what it would have answered to the challenge it received
     and compare. Paragraph 10: originators MUST NOT reuse the challenge sent by the responder for the other direction, and
     responders MUST check for this and close the TCP connection. Paragraph 5's example attack is the cross-connection
     reflection of an initial challenge.
   - 12.1.3 paragraphs 7 to 13: the target-authentication reply is `CHAP_N` and `CHAP_R`; if target authentication fails
     the initiator MUST close the connection. Paragraph 15: N is text, A and I are numbers, C and R are binary values whose
     binary length MUST NOT exceed 1024 bytes; paragraph 19: initiators MUST always offer algorithm 5.
   - RFC 2484 does not change CHAP for iSCSI. It is a PPP LCP option (type 28, Internationalization: a four-octet MIBenum and
     a language tag, default charset UTF-8 with MIBenum 106 and default tag `i-default`, 4.1) for the human-readable text of
     LCP and authentication packets. It does not change the CHAP packet fields, the hash or the Challenge and Response
     lengths in RFC 1994. RFC 7143 12.1.3 does not cite it. Row `auth.chap` keeps RFC 1994 4.1 as its only RFC 1994 anchor;
     RFC 1994 sections 1 to 3 and 4.2 stay unread.
   - Row `auth.chap` therefore gains: secret length floor, reflection check, no challenge reuse, no secret in `Debug`. The
     mutual CHAP row stays a later milestone (PLAN.md), but the reflection rule applies the moment target authentication is
     offered. Implementing target authentication is itself a MUST (9.2.1 paragraph 1), so deferring it past the first milestone is a conformance gap; not offering it at run time is different from not implementing it.
6. Appendix B has no octets. Every example is a symbolic message flow (`I-> Login (CSG,NSG=0,1 T=1)` with `AuthMethod=...`,
   `CHAP_A=<A1,A2>`, `CHAP_I=<I>`, `CHAP_C=<C>`, `CHAP_N=<N>`, `CHAP_R=<R>`, and `... iSCSI parameters`), with placeholder
   values and no BHS bytes, no MD5 inputs and no digest, so it gives no test vector. It does give the stage sequence a
   conformance test can use as a scenario: security CSG 0 to operational CSG 1 to full feature NSG 3 with T=1 on the last
   exchange, CHAP initiator-only (paragraphs 83 to 95) and mutual (paragraphs 66 to 82), no security (paragraphs 96 to 98),
   and the target choosing `AuthMethod=None` (paragraphs 99 to 105). One example does not agree with the stage-code text: the
   initiator-only CHAP example shows `CSG,NSG=0,1 T=0` in its first request (paragraph 84) although 11.12.3 says the Next Stage
   value is reserved unless T is 1. Separately, the first Kerberos reply is written `Login` where the others write `Login-PR`
   (the abbreviation `Login-PR` is used by the examples; its expansion was not looked up in this pass). Treat the appendix
   as illustration, as 8 paragraph 4 treats diagrams, and test against 11.12 and 6.3.
7. CRC-32C vectors, recorded again verbatim from A.4 (all hexadecimal; the CRC row is the digest in transmitted order):

   | Input | CRC |
   |---|---|
   | 32 bytes, each `00` | `aa 36 91 8a` |
   | 32 bytes, each `ff` | `43 ab a8 62` |
   | 32 bytes `00 01 02 ... 1d 1e 1f` | `4e 79 dd 46` |
   | 32 bytes `1f 1e 1d ... 02 01 00` | `5c db 3f 11` |
   | 48-byte iSCSI SCSI Read (10) Command PDU, below | `56 3a 96 d9` |

   The Read (10) PDU, as printed (offset: four bytes per row):

   ```
    0: 01 c0 00 00
    4: 00 00 00 00
    8: 00 00 00 00
   12: 00 00 00 00
   16: 14 00 00 00
   20: 00 00 04 00
   24: 00 00 00 14
   28: 00 00 00 18
   32: 28 00 00 00
   36: 00 00 00 00
   40: 02 00 00 00
   44: 00 00 00 00
   ```

   Nothing else in A.4 is a vector, and A.4 does not say that this PDU has no digest, no AHS or no data segment beyond what
   the header bytes themselves show (the 48 bytes are the header); do not read more into it. The vector for the PDU
   is a header digest over the 48 header bytes, consistent with 11.2.3 as summarised in the CRC-32C section above. The
   residue `0x1c2d19ed` in 13.1 is not a vector and is not mapped as a digest word. A.4 prints no polynomial in reflected
   form and no intermediate values.

### Still unread

- RFC 7143 8.1.4 (target connection diagram), the 8.2 diagram art and its transition table drawing; 6.4 (negotiation outside
  login, only relevant to Text-based renegotiation); 7.2 is read but Appendix D (the algorithmic form of recovery) is not;
  4.2.1, 4.2.3, 4.2.4, 4.2.6, 4.2.7 and the rest of 4.x not cited by a row; 9.2.2 (SRP), 9.3 (IPsec), 9.4, 9.5; 10 (notes to
  implementers); 11.5, 11.6, 11.8, 11.16 (task management, R2T, SNACK: not cited by any row and outside a read-only ERL 0
  initiator, unless the abort of a command is added); 13.22 to 13.26; 14, 15; Appendix A.1 to A.3 (the read example and the
  R2TSN/DataSN examples; A.1 would give a PDU sequence with symbolic fields, not a trace) and Appendices D and E.
- RFC 1994 sections 1 to 3, 4.2 and its security considerations; RFC 3721 sections 1, 2 and the appendices.
- T10 SAM, SPC and SBC remain absent, so no CDB, sense or INQUIRY layout was read or guessed. Decision D8 stays open.
- No decision D1 to D8 was taken. CRC-32C placement in `cryptokit` (D7) stays open and no other repository was edited.

## Read in the fourth pass (2026-12-19)

Four read-only subagents covered the leftover "Not read" items and the section above was reviewed. Their reports are model
output; only what was re-read through `rfc_read` by the session itself is recorded here as read. Errata: none (as of
2026-10-29) for every section named.

### The third-pass section above, checked

Re-read through `rfc_read` and found to match: 7.1.5 (paragraphs 4, 8, 11, 12, 13), 7.2.1, 7.3, 7.7, 7.8, 7.11, 7.12, 8.1.3
(state list and the transition table, row for row), 9.2.1 (paragraphs 1 to 18), 12.1.3, A.4, and the Appendix B stage codes
(the request at paragraph 84 is `CSG,NSG=0,1 T=0`; `Login-PR` appears for the target's first reply in the CHAP, mutual and
target-choice examples). Not re-read by the session: 7.1.1 to 7.1.4, 7.4 to 7.6, 7.9, 7.10, 7.13 to 7.15, 8.1.2, 8.2, 8.3,
9 (intro), 9.2 paragraphs 1 to 7, and the Appendix B paragraph ranges quoted for each example; treat those as unverified
until a build step needs them.

### Read (session, this pass)

| Document | Sections read | Rows they touch |
|---|---|---|
| RFC 7143 | 4.2.4 (paragraphs 1 to 10), 4.2.6 (paragraphs 1 to 3), 4.2.7.1 (paragraphs 1 to 18), 11.8 with 11.8.1 to 11.8.5 | `login.phases`, `sess.logout`, `text.keys`, `hostile.sweep` |
| RFC 1994 | 2.3 (paragraphs 1 to 6) | `auth.chap` |

Facts, from the text just read:

- Login framing (4.2.4 paragraphs 9 and 10): before the full feature phase only Login Request and Login Response are allowed;
  the Login Phase MUST immediately follow TCP connection establishment and MUST NOT recur on the same connection; an
  initiator that receives any PDU other than a Login Response during login MUST immediately terminate the connection.
- The first Login Request must carry both InitiatorName and TargetName, except that a Discovery session may omit TargetName
  (4.2.7.1 paragraph 3). Names up to 223 bytes MUST be accepted (4.2.7.1 paragraph 2); uppercase is prohibited and the stringprep profile of RFC 3722 SHOULD be used to prepare names from input that may include uppercase (4.2.7.1 paragraph 14); RFC 3722 1 says the profile MUST be used with iSCSI. A target name
  is not tied to hardware (paragraph 17).
- Termination (4.2.6): a graceful TCP shutdown SHOULD only be initiated outside the full feature phase; a target MAY drop a
  full feature connection on an exception and SHOULD announce it with an Async Message; cleanup (7.14) is required before
  recovery.
- R2T (11.8): opcode 0x31, no AHS and no data segment (11.8.1), carries the next StatSN without advancing it (11.8.3), has a
  Desired Data Transfer Length that MUST NOT be 0 or exceed MaxBurstLength (11.8.4), and a Target Transfer Tag that MUST NOT
  be 0xffffffff (11.8.5). R2T answers a write; nothing in 11.8 says what an initiator that never writes does with one.
  Under D5 an unsolicited R2T is a protocol error to be treated as a format or protocol error by the initiator model, which
  is a design choice of this plan, not a sentence of the RFC.
- CHAP secrets (RFC 1994 2.3): at least 1 octet, SHOULD be well chosen, 16 octets preferred for MD5; challenges SHOULD be
  unique and unpredictable. RFC 7143 9.2.1 paragraphs 3 and 4 raise the floor to 96 random bits unless IPsec is used.

### Reported by subagents, not re-read, not recorded as read

- RFC 7143 4.2.1, 4.2.3.1, 4.2.7.2 to 4.2.7.6 (names encoding, `iqn.`, `eui.`, `naa.`), 6.4, 7.1.4.4 detail, 7.5, 7.14, 7.15, 8.1.1,
  8.2, 8.3: the reports are consistent with the third-pass section; no row cites a detail that rests only on them.
- RFC 7143 9.1, 11.5, 11.6, 11.16 and A.1: the reports say the text names no initiator action for an unsolicited TMF Response,
  R2T or SNACK and that SNACK types are 0 Data/R2T, 1 Status, 2 DataACK, 3 R-Data. Not re-read.
- RFC 1994 1 to 3 (except 2.3), 4.2, the security considerations and RFC 3721 1, 1.1, 1.2, 4 and Appendix A: reports on the
  reflection caveat and the `iqn.`/`eui.` forms. Not re-read; RFC 3721 2 and Appendices B and C were not read at all.

### Still unread after this pass

RFC 7143 6.4 (read only through a report), 7.1.1 to 7.1.4 detail, Appendix D and E, 9.2.2, 9.2.3, 9.3 to 9.5, 10, 13.22 to
13.26, 14, 15, A.1 to A.3; RFC 3722 (iSCSI stringprep, needed to validate names); RFC 1982 (serial number arithmetic, cited by
4.2.2.1 and needed for `sess.cmdsn`); RFC 3723 (security specification, cited by 9). T10 SAM, SPC and SBC remain absent. No
decision D4 to D8 was taken.

## Read in the fifth pass (2026-12-19)

RFC 3722 and RFC 1982 were read through `rfc_read` (RFC 3722 sections 1 to 11, lines 39 to 265; RFC 1982 sections 1 to 6,
lines 33 to 300). `rfc_info` and `rfc_errata` (status all) for both: errata none as of 2026-10-29. RFC 3722 is PROPOSED
STANDARD, current, 2004-04; RFC 1982 is PROPOSED STANDARD, current, 1996-08, updates RFC 1034 and RFC 1035. RFC 7143 4.2.7.2
was also read in full, to compare it with RFC 3722.

### RFC 3722 (iSCSI name string profile)

- The profile MUST be used with iSCSI (1 paragraph 16). Repertoire is Unicode 3.2 (3 paragraph 1). Mapping uses RFC 3454
  tables B.1 and B.2 (4). Normalization is "Unicode normalization form KC" (5 paragraph 1). Prohibited output is RFC 3454
  tables C.1.1, C.1.2, C.2.1, C.2.2, C.3 to C.9 (6 paragraph 2), plus U+3002 (6.1) and these ASCII ranges: 0000-002C, 002F,
  003B-0040, 005B-0060, 007B-007F (6.2 paragraph 4). Dash, dot and colon are therefore allowed (6.2 paragraph 2).
  Bidirectional strings are checked as in RFC 3454 section 6 (7). Table A.1 is the unassigned list if one is used (8).
  Security (9): the profile does not map look-alike characters together; names read differently by two implementations can
  grant access to the wrong target.
- For ASCII-only names the allowed set is `-`, `.`, `:`, `a` to `z`, `0` to `9`, and upper case entered by a user MUST be
  mapped to lower case (1 paragraphs 6 to 8).
- Mismatch to settle: RFC 3722 5 says normalization form KC; RFC 7143 4.2.7.2 paragraph 2 says Normalization Form C. Both are
  current. The profile is the stringprep input rule and the RFC 7143 text is the wire rule, and a check for form C alone would admit strings that are not NFKC. Whether a received name must itself be checked as NFC or NFKC is not decided by either text. Recorded as an open
  question for the owner, not resolved here. Implementing RFC 3454 tables is a heavy dependency for a client that only sees
  names from a target; 4.2.7.2 paragraph 10 says stringprep need not be implemented if names use only the characters it
  allows, so an initiator may restrict itself to lowercase ASCII, digits, dash, dot and colon on input and treat anything else
  as an error, at the cost of rejecting valid internationalized names. RFC 3454 itself is not read.

### RFC 1982 (serial number arithmetic)

- A serial number space is `SERIAL_BITS` wide (2 paragraph 3); the values are `0` to `2^SERIAL_BITS - 1`, and no value is
  special (2 paragraphs 1 and 2). Only addition of a positive integer and comparison are defined (3 paragraph 1).
- Addition (3.1): `s' = (s + n) mod 2^SERIAL_BITS` for `n` in `[0 .. 2^(SERIAL_BITS - 1) - 1]`; addition outside that range is
  undefined.
- Comparison (3.2 paragraphs 3 to 7): equal when the integers are equal; `s1 < s2` when `s1 != s2` and (`i1 < i2` and
  `i2 - i1 < 2^(SERIAL_BITS - 1)`) or (`i1 > i2` and `i1 - i2 > 2^(SERIAL_BITS - 1)`); `s1 > s2` when `s1 != s2` and
  (`i1 < i2` and `i2 - i1 > 2^(SERIAL_BITS - 1)`) or (`i1 > i2` and `i1 - i2 < 2^(SERIAL_BITS - 1)`). Pairs exactly
  `2^(SERIAL_BITS - 1)` apart are unequal but neither less nor greater, and the result of an ordering test on them is undefined
  (3.2 paragraphs 8 and 13): implementations may return either answer or flag an error.
- Consequence for `sess.cmdsn`: RFC 7143 4.2.2.1 uses `SERIAL_BITS = 32` for CmdSN, ExpCmdSN and MaxCmdSN, so the window
  comparisons are undefined for values 2**31 apart. The rows should treat that case as a protocol error rather than pick an
  order, and tests should cover the wrap (the 8-bit examples of 5.2 scale: `255+1 == 0`, `0 > 255`, and `100 > 255`). StatSN is
  not serial arithmetic (RFC 7143 4.2.2.2 says plain modulo 2**32), so it must not share the comparison function.

### Still unread

RFC 3454 (stringprep tables), RFC 3629 (UTF-8), RFC 3723, RFC 7143 4.2.7.3 to 4.2.7.6, Appendix D and E, 9.2.2, 9.3 to 9.5, 10,
13.22 to 13.26, 14, 15, A.1 to A.3; RFC 3721 2, B and C. T10 SAM, SPC and SBC remain absent. No decision D4 to D8 was taken.

## Read in the sixth pass (2026-12-19)

RFC 3454 and RFC 3629 were read through `rfc_read`. `rfc_info`: RFC 3454 is PROPOSED STANDARD but OBSOLETE, obsoleted by
RFC 7564 (current replacement RFC 8264, not read); RFC 3629 is INTERNET STANDARD (STD 63), current, 2003-11, obsoletes RFC 2279.
`rfc_errata` (status all): RFC 3629 none; RFC 3454 three entries (below).

### Read

- RFC 3454 lines 307 to 580 (sections 2, 3 with 3.1 and 3.2, 4, 5 intro) and lines 767 to 894 (sections 6 and 7 intro). The
  appendix tables (A.1, B.1 to B.3, C.1 to C.9, D.1, D.2, lines 1261 to 5088) were not read: they are the data an
  implementation would need and are large.
- RFC 3629 lines 158 to 302 (sections 2, 3, 4) and 532 to 582 (section 10).

### RFC 3454 findings

- The four steps are map, normalize, prohibit, check bidi, in that order (2 paragraphs 2 to 6). The output can be longer or
  shorter than the input (2 paragraph 7). The tables in appendices B and C govern if the prose differs (3 paragraph 2, 5
  paragraph 4).
- Normalization: a profile may use no normalization or form KC; "If a profile is going to use a Unicode normalization, it MUST
  use Unicode normalization form KC" (4 paragraph 6). RFC 3722 5 follows this. RFC 7143 4.2.7.2 paragraph 2 says Normalization
  Form C. The mismatch recorded in the fifth pass therefore stands in RFC 3454 itself: a profile using form C is not what 4
  paragraph 6 permits. Neither document resolves it; owner decision, not taken.
- Bidi (6): a profile that handles bidi MUST prohibit the 5.8 characters, and a string with any RandALCat character MUST NOT
  contain an LCat character and MUST start and end with a RandALCat character (paragraphs 5 to 8). RFC 3722 7 says its profile
  checks bidi strings.
- Unassigned code points (7): stored strings MUST NOT contain unassigned code points; queries MAY (paragraph 2). The list must be
  given by the profile (paragraph 4); RFC 3722 8 says table A.1. An initiator reading target names treats them as stored
  strings, so any code point unassigned in Unicode 3.2 is an error.
- Errata (rfc_errata, status all): eid 806 (verified; appendix C describes ranges, not single code points); eid 2686 (held;
  editorial, missing "be" in 3.2); eid 4577 (held; technical: U+1806 should not be in B.1, reported to the Unicode consortium).
  Table B.1 is not read, so the effect of eid 4577 on the iSCSI profile is not assessed. The profile uses B.1 and B.2 per
  RFC 3722 4.
- Status: RFC 3454 is obsolete. RFC 3722 and RFC 7143 still cite it, and RFC 7143 is current; a successor for the iSCSI
  profile was not looked for here. RFC 7564 and RFC 8264 are not read and may not be compatible with the tables RFC 3722 names.

### RFC 3629 findings

- UTF-8 uses 1 to 4 octets for U+0000 to U+10FFFF (3 paragraph 2); there is exactly one valid encoding of a character
  (paragraph 6); U+D800 to U+DFFF are not encoded (paragraph 9); a decoder MUST protect against invalid sequences, with overlong
  `C0 80` and an encoded surrogate pair as examples (paragraph 14).
- The ABNF (4 paragraph 3) gives valid octet sequences: `%xC2-DF` lead for two octets, `%xE0 %xA0-BF`, `%xE1-EC`, `%xED %x80-9F`,
  `%xEE-EF` for three, `%xF0 %x90-BF`, `%xF1-F3`, `%xF4 %x80-8F` for four, tail `%x80-BF`. The RFC says the authoritative
  definition is Unicode's, not this grammar (4 paragraph 4).
- Security (10): validity checks run on the encoded form can be bypassed by illegal sequences (NUL as `C0 80`, `/../` as
  `2F C0 AE 2E 2F`); the range should be limited to U+10FFFF to avoid buffer overflow (paragraph 3 warns of the risk; 3 paragraph 2 defines the range); canonically equivalent sequences matter for matching and normalization is the
  remedy (paragraphs 2 to 4).
- For the rows: `text.keys` must validate UTF-8 on `iSCSI-local-name-value` (6.1) and on names, rejecting overlongs, surrogates,
  and values above U+10FFFF; a hand-written validator can follow the ABNF, and Rust `str::from_utf8` is a valid alternative
  that follows the same standard rule (the second half is a statement about the Rust library, not about these RFCs).

### Still unread

RFC 3454 appendices A to D and sections 5.1 to 5.9, 7.1, 7.3 and 9; RFC 3629 1, 5 to 9 and 12 (the BOM rule of 6 matters if a
name begins with U+FEFF); RFC 7564 and RFC 8264; RFC 3723; RFC 7143 4.2.7.3 to 4.2.7.6, Appendix D and E, 9.2.2, 9.3 to 9.5, 10, 13.22
to 13.26, 14, 15, A.1 to A.3; RFC 3721 2, B and C. T10 SAM, SPC and SBC remain absent. No decision D4 to D8 was taken.

## Read in the seventh pass (2026-12-19)

RFC 8264 (PRECIS framework) and RFC 7564, read through `rfc_read`, `rfc_grep` and `rfc_outline`. `rfc_info`: RFC 8264 is
PROPOSED STANDARD, current, 2017-10, obsoletes RFC 7564; RFC 7564 is PROPOSED STANDARD, OBSOLETE, obsoleted by RFC 8264,
obsoletes RFC 3454. `rfc_errata` (status all): RFC 8264 one reported entry (eid 5478, section 9.12, "Control" should be
General_Category Cc); RFC 7564 one reported entry (eid 4568, section 3, meaning of "preparation"); none verified.

### Read

- RFC 8264 lines 160 to 405 (sections 1, 2 and 3), section 5.1, lines 1150 to 1189 (section 7) and Appendix A. Not read: 4 (string
  classes), 5.2, 5.3, 6, 8 to 14.
- RFC 7564: only the `rfc_grep` hits for stringprep, RFC 3454, RFC 3722 and iSCSI, and its outline. Its body was not read. RFC 8264
  Appendix A says it differs from RFC 7564 only in recommending toLowerCase() over toCaseFold(), clarifying "preparation" and
  updating references, so reading RFC 8264 covers the current text.

### Findings

- PRECIS is a post-Stringprep framework for application protocols, restricted to Unicode (8264 1 paragraphs 1 and 4). It was
  written because Stringprep was tied to Unicode 3.2 (8264 1 paragraph 3). It obsoletes RFC 7564, which obsoleted RFC 3454, so RFC 3454 is not just superseded by a better description: IDNA2008 has moved off Stringprep and PRECIS is framed as the post-Stringprep approach (paragraph 4).
- No iSCSI PRECIS profile exists in the text read. The only iSCSI mention is in 8264 5.1 paragraph 2, listing iSCSI among existing application protocols with their own string quirks that need supporting. Neither RFC 8264 nor RFC 7564 says that the
  RFC 3722 profile is replaced, and the grep for "3722" finds nothing in either. So RFC 7143 and RFC 3722 stay the iSCSI rules
  (RFC 7143 is current and still cites RFC 3722). The PRECIS frameworks do not change what an iSCSI initiator checks on a name.
- Useful framing for the open NFC/NFKC question: PRECIS splits "enforcement" (the authority applies all rules) from
  "preparation" (mainly limiting the repertoire, sometimes also applying rules; it can suit constrained devices), and says a client cannot necessarily be trusted to generate strings and that in most cases servers are responsible for enforcement (8264 3 paragraphs 4 and 6). Mapping to iSCSI: the target is the authority and
  the initiator is the client; an initiator that restricts itself to lowercase ASCII, digits, dash, dot and colon (the
  RFC 3722 1 ASCII set) is in the "preparation" position. This is an analogy from PRECIS, not an iSCSI rule.
- Order of operations (8264 7 paragraph 1): width mapping, additional mapping, case mapping, normalization, directionality, then
  the behavioural rules. Rules may not be idempotent under form KC; an implementation SHOULD reapply them until stable and reject
  if they do not stabilise after three further passes (7 paragraph 9). RFC 3454 2 paragraph 6 gives a different order (map,
  normalize, prohibit, bidi); case mapping precedes normalization in both, and the difference is where directionality and the allowed-character check sit; 8264 7 paragraph 8 says its order is consistent with Stringprep. Neither is
  prescribed for iSCSI beyond RFC 3722.

### Still unread

RFC 8264 4, 5.2, 5.3, 6, 8 to 14; RFC 7564 body; RFC 8265 and 8266 (PRECIS profiles, not cited by iSCSI); the RFC 3454 appendix
tables; RFC 3723; RFC 7143 4.2.7.3 to 4.2.7.6, Appendix D and E, 9.2.2, 9.3 to 9.5, 10, 13.22 to 13.26, 14, 15, A.1 to A.3;
RFC 3721 2, B and C. T10 SAM, SPC and SBC remain absent. No decision D4 to D8 was taken.

## Read in the eighth pass (2026-12-19)

RFC 3723 ("Securing Block Storage Protocols over IP"), read through `rfc_read`. `rfc_info`: PROPOSED STANDARD, current,
2004-04, updated by RFC 7146 (IPsec for iSCSI, listed above as not built and not read). `rfc_errata` (status all): none.

### Read

Lines 390 to 551 (2.1 Security Requirements), 872 to 999 (2.4, 2.4.1 CHAP, 2.4.2 SRP), 1573 to 1606 (3.1 iSCSI Security Issues)
and 1785 to 1897 (3.6, 3.6.1, 3.6.2 Application-Layer CRC). Not read: 1 (introduction), 2.2, 2.3 (IPsec transforms, IKE, policy),
2.5 and 2.6 (SLPv2, iSNS), 3.2 to 3.5, 4, 5, 6, appendices.

### Findings

- IP block storage security as a whole (including IPsec) is mandatory to implement and optional to use (2.1 paragraph 16); authentication SHOULD be used (2.1 paragraph 21).
- CHAP (2.4.1) repeats RFC 7143 9.2.1 in near-identical words (random secrets up to 128 bits, no secret generation or expansion other
  than random, challenge not reused across directions, secrets never shared between the two roles, the response-equals-own-response
  check). Points that differ from RFC 7143 text already read:
  - Secret under 96 bits: RFC 3723 2.4.1 paragraph 3 says the implementation "MUST NOT continue with the iSCSI login" unless it can
    verify that IPsec encryption protects the connection. RFC 7143 9.2.1 paragraph 4 says it "SHOULD NOT continue" to send CHAP_R, and paragraph 3 says an administrative entity using a secret under 96 random bits MUST enforce IPsec. RFC 3723 2.4.1 paragraph 5 also lets one target secret serve several initiators without the external-server condition of RFC 7143 9.2.1 paragraphs 15 and 16.
    The newer document (RFC 7143, which does not cite this difference) is weaker. Treat RFC 3723's MUST NOT as the stricter reading and
    the plan's default for `auth.chap`; whether to follow RFC 7143's SHOULD is an owner choice, not decided here.
  - 2.4.1 paragraphs 6 to 9: a responder MUST NOT send its CHAP response if the initiator has not authenticated; an exchange where the
    initiator's third message lacks CHAP_R MUST result in the target closing the connection. This is target-side text and does not
    constrain an initiator, but it tells the test side what a conforming target does.
  - RFC 3723 cites RFC 3720 section numbers (11.1.4 for CHAP, 8.3.2 for IPsec); RFC 3720 is obsoleted by RFC 7143, whose
    equivalents are 12.1.3 and 9.3.2. The mapping is by title, not read from a table.
- 3.1: iSCSI Login authentication gives no per-packet authentication, integrity, confidentiality or replay protection and no protected
  ciphersuite negotiation; the RFC calls it "a weak security solution". After CHAP the stream is in the clear. `iscsikit` has no
  IPsec, so that is the project's actual exposure. The CLI help and the live-target row (M5, D6) should say so.
- 3.6 (CRC, relevant to D7): iSCSI uses a 32-bit CRC because the 16-bit TCP checksum is inadequate at high speed (3.6 paragraph 1); a
  failing CRC discards the PDU and TCP will not retransmit (paragraph 2). Where IPsec integrity is in place the iSCSI CRC may be
  omitted or recovery logic simplified so that any CRC failure is fatal (3.6.1 paragraph 2; 3.6.2 paragraph 1), and where the stack is
  purely software or a gateway sits in the path the CRC may still be wanted (3.6.2 paragraphs 3 to 6). For a TCP-only initiator with no
  IPsec, none of the IPsec-based omissions applies (3.6.2 paragraph 7 adds that on one segment the CRC is not needed against NIC and network errors): the digests are the only integrity beyond TCP and Ethernet CRC. This bears on D7: negotiating
  `None` is legal (RFC 7143 13.1), but a target that offers CRC32C and no IPsec gives the only per-PDU integrity check, so adding CRC-32C
  to `cryptokit` is a real feature, not a nicety. No change of D7 is made here.

### Still unread

RFC 3723 1, 2.2, 2.3, 2.5, 2.6, 3.2 to 3.5, 4, 5, 6 and appendices; RFC 7146; RFC 8264 4, 5.2, 5.3, 6, 8 to 14; RFC 3454 appendix tables;
RFC 7143 4.2.7.3 to 4.2.7.6, Appendix D and E, 9.2.2, 9.3 to 9.5, 10, 13.22 to 13.26, 14, 15, A.1 to A.3; RFC 3721 2, B and C. T10 SAM,
SPC and SBC remain absent. No decision D4 to D8 was taken.

## Read in the ninth pass (2026-12-19)

RFC 7146 ("Securing Block Storage Protocols over IP: RFC 3723 Requirements Update for IPsec v3"), read through `rfc_read`.
`rfc_info`: PROPOSED STANDARD, current, 2014-04; updates RFC 3720, RFC 3723 and others, and says its updated IPsec requirements also
apply to RFC 7143 (1.3 paragraph 19). `rfc_errata` (status all): none.

### Read

Lines 121 to 352 (sections 1, 1.1 to 1.3, 2, 2.1) and 440 to 664 (sections 3, 3.1, 3.2, 4). Not read: 2.2 (confidentiality
transforms, lines 353 to 439; its content is known only from the summaries in 1.2 and 4), the references and Appendix A.

### Findings

- Scope: the document changes only IPsec requirements, not iSCSI itself (1.3 paragraph 1). It does not update RFC 3721 (1.3 paragraph 18),
  which this project cites for SendTargets URLs. It restates RFC 3723's IPsec rules for IPsec v3 (ESPv3 and IKEv2), which SHOULD be
  implemented alongside v2 (1 paragraph 3; 2 paragraph 2).
- Relevance to `iscsikit`: RFC 7143 9.3.1 to 9.3.3 require a compliant initiator to implement IPsec (MUST; using it is optional, and a front-end device may provide it, 9.3 paragraph 2), so an initiator with no IPsec support is not fully compliant. RFC 3723 2.4.1 ties CHAP secrets under 96 bits to IPsec
  encryption, and this document does not change that. `iscsikit` does not implement IPsec (ESP, IKE); IPsec would be supplied by the
  operating system or a tunnel, and the initiator cannot verify it from inside the TCP stream. The practical consequence for the CHAP
  floor recorded in the eighth pass: with no way to verify IPsec, a secret of 96 bits or more is the only compliant case, so the
  initiator should refuse shorter secrets rather than try to detect IPsec. That is a design inference, not RFC text; the owner decides.
- Changes it makes (1.2): extended 64-bit ESP sequence numbers required for implementations at 1 Gbit/s or higher (2 paragraph 3); 3DES CBC
  and AES-CTR demoted to MAY, AES-CBC MUST (1.2 paragraph 6; 4 paragraphs 4 to 6); AES GMAC and GCM SHOULD when IKEv2 is supported (2.1
  paragraph 6; 4); DH groups of at least 2048 bits SHOULD be offered and 1024-bit groups are NOT RECOMMENDED (3 paragraph 3; 3.2
  paragraph 2); the UDP port 500 requirement is removed (3 paragraph 4); manual keying MUST NOT be used with any IPsec version (3
  paragraph 6); pre-shared key peer authentication MUST be supported and group pre-shared keys are discouraged where addresses are dynamic
  (3.1 paragraph 2 and 4); ID_KEY_ID MUST NOT be used (3.1 paragraphs 6 and 7).
- An IKE or ESP SA deletion SHOULD NOT tear down the iSCSI TCP connection (3 paragraph 8). Not an initiator rule here.
- No test vectors, no state tables and no wire layout: nothing in it becomes a ROADMAP row, so ROADMAP.md is unchanged.

### Still unread

RFC 7146 2.2 and Appendix A; RFC 3723 1, 2.2, 2.3, 2.5, 2.6, 3.2 to 3.5, 4, 5, 6 and appendices; RFC 8264 4, 5.2, 5.3, 6, 8 to 14; RFC 3454
appendix tables; RFC 7143 4.2.7.3 to 4.2.7.6, Appendix D and E, 9.2.2, 9.3 to 9.5, 10, 13.22 to 13.26, 14, 15, A.1 to A.3; RFC 3721 2, B
and C. T10 SAM, SPC and SBC remain absent. No decision D4 to D8 was taken.

## Read in the tenth pass (2026-12-19)

Four subagents read sections in parallel, read-only. I then re-read through `rfc_read` the sections that carry rules here and
checked each against the report. Every item below is marked **re-read** (I read the text myself and it matches) or **reported**
(subagent report only, not re-read, not relied on).

### RFC 7143 names (4.2.7.3 to 4.2.7.6), re-read

- Three name types: `iqn.`, `naa.`, `eui.` (4.2.7.3 paragraphs 2 to 9). RFC 3721 gives construction examples for `iqn.` and `eui.` only and leaves the rules to RFC 3720; it has no `naa.`; the `naa.` format is in RFC 7143. The text says additional designators may be created in separate RFCs (paragraph 10).
- `iqn.`: `iqn.` + `yyyy-mm` date + `.` + reversed domain + optional `:`-prefixed string. The date MUST be a month in which the authority
  owned the domain; four-digit year, two-digit month 01 to 12 and the dash are required (4.2.7.4 paragraph 6). The part after the
  colon is within "the character set and length boundaries that the owner of the domain name deems appropriate" (paragraph 9), so the
  RFC fixes no character set or length for it here. The bare form `iqn.2001-04.com.example` is shown as an example (paragraph 12).
- `eui.`: `eui.` + exactly 16 ASCII hexadecimal digits (4.2.7.5 paragraph 2). `naa.`: `naa.` + ASCII hex, 64-bit or 128-bit examples, at
  most 32 hex characters (4.2.7.6 paragraphs 2 to 8). Neither section says whether hex digits are case-sensitive; the examples are uppercase.
- Consequence for `text.keys`: a name parser needs three prefixes. Length (223 bytes, 4.2.7.1) and the RFC 3722 profile (uppercase
  prohibited, recorded earlier) still govern; how the uppercase hex in the `eui.` and `naa.` examples fits that rule is not stated in
  the sections read. Open owner question, not resolved here.

### RFC 3721, re-read (sections 1 and 2)

- RFC 3721 is INFORMATIONAL, current, not obsoleted, updated by RFC 7143; errata none. Section 1 is names and addresses (1.1 `iqn.`, 1.2
  `eui.`), section 2 is the alias, section 3 is discovery. The earlier "RFC 3721 2" anchor meant the alias; the ledger's earlier "Still
  unread: RFC 3721 2, B and C" is now partly read.
- Address form `<domain-name>[:<port>]` with IPv4 dotted decimal, IPv6 in brackets, or FQDN; the target port defaults to 3260; the initiator omits
  the port (1 paragraphs 5 to 11). A node has one name for life and any number of addresses that can change (paragraphs 15, 16).
- Alias: UTF-8, 0 to 255 characters, NUL-terminated; it MUST NOT be used to identify, address or authenticate (2 paragraphs 1 and 2); an alias
  that does not fit or seems invalid is ignored (2.3 paragraph 10). An initiator that does not show aliases can ignore a TargetAlias (2.2
  paragraph 9). A read-only initiator need not display an alias, but it must still understand the TargetAlias key (6.2 paragraph 18), and a configured InitiatorAlias SHOULD be sent (13.7).
- Appendices B and C: **reported** only (proxies and firewalls, names and security identifiers). Reported points: a target behind a port
  redirector returns a domain name, not an IP, in SendTargets (B.1); after authentication the installation must check authorization (C).

### RFC 7143 security, re-read

- 9.3.3 paragraph 17: if a target was discovered by SendTargets in a Discovery session without IPsec, the initiator should assume it needs no
  IPsec; if the Discovery session used IPsec the initiator SHOULD use IPsec to that target. 9.3.3 paragraphs 1 to 16 repeat the RFC 3723
  and RFC 7146 IKE rules read earlier (pre-shared key MUST, manual keying MUST NOT, DH 2048-bit SHOULD, SA delete SHOULD NOT close the TCP
  connection); a subagent reported 9.3.1 and 9.3.2 (ESP, integrity and confidentiality transforms) and they match RFC 7146 2.1 and 2.2,
  which I re-read. 9.3.1 and 9.3.2 themselves are **reported**.
- 9.2.2: the SRP prime modulus MUST be at least 768 bits and the allowed groups are in RFC 3723 (re-read). SRP is optional in
  RFC 3723 2.4.2 and this project does not plan it (`auth.chap` covers CHAP only).
- RFC 7146 2.2, re-read: 3DES CBC and AES CTR become MAY; AES CBC MUST with 128-bit keys; AES GCM SHOULD when IKEv2 is supported; NULL encryption
  MUST. These are IPsec requirements, which RFC 7143 9.3 places on compliant implementations.
- RFC 3723 3.3 to 3.5, 5.8.2 and 5.8.3, re-read. 3.5 paragraph 4: receipt of an IKE Phase 2 delete MUST NOT be read as a reason to tear down the
  iSCSI connection if no Logout has run. 3.3 paragraph 2: IKE completes before the initiator contacts TCP port 3260. 5.8.2 paragraph 3: with
  dynamically addressed hosts, group pre-shared keys and Main Mode, the responder is not authenticated unless application-layer mutual authentication (such as iSCSI login with target authentication) runs, and an attacker with the group key could mount a dictionary attack on CHAP. 5.8.3 paragraphs 6 to 8: IP block storage
  implementations MUST keep sockets exclusive on a multi-user OS and MUST protect login credentials from unauthorized access. These last two bind
  `iscsikit`: no credential in the tree or arguments (already a project rule) and the CHAP secret read from a protected source. Nothing in these
  sections says what an initiator without IPsec does; no rule found forbids login without it.

### RFC 7143 section 10 and later, partly re-read

- Re-read: 10.2 paragraph 1 (initiators and targets MUST support and use Autosense; so a read error arrives with sense data and sense decoding
  stays blocked on T10), 10.4 (after a retry, a non-immediate command must be issued and acknowledged within 2**31 - 1 CmdSNs; simplest technique is
  a non-retry non-immediate command or a NOP after each retry).
- Re-read: 13.22 (private keys `X-...`, only in Normal sessions, support optional), 13.23 (TaskReporting; default RFC3720; irrelevant in Discovery;
  an originator MUST offer at least RFC3720 and ResponseFence), 13.24 (iSCSIProtocolLevel "1"; the value is defined by RFC 7144, not read), 13.25
  (obsolete IFMarker, OFMarker, IFMarkInt, OFMarkInt: a responder MUST NOT answer NotUnderstood; IFMarkInt and OFMarkInt MUST be answered Reject;
  IFMarker and OFMarker SHOULD be answered Reject, MAY be answered No), 13.26 (X#NodeArchitecture, at most 255 bytes, not redeclared in Login, node
  behaviour MUST NOT depend on it).
- Re-read: sections 14 and 15. The X#, Y#, Z# formats MUST NOT be used except X#NodeArchitecture (14 paragraph 4). Default port 3260; port 860 only if
  explicitly specified and implementations MUST NOT default to it (15 paragraph 1). AuthMethod values SPKM1 and SPKM2 are obsolete (15 paragraphs 11,
  16).
- Reported, not re-read: 9.4 and 9.5 (9.5: iSCSI applies no access control to SCSI operations, so write protection is not provided by the transport),
  10.1, 10.3, 10.5 to 10.7 (including that initiators SHOULD support FastAbort, 10.7), Appendix A.1 to A.3 (example tables only, no state diagram),
  Appendix D (only the introduction and D.1 were read by the subagent; D.2.2 onward unread) and Appendix E (re-read only the first table and legend).

### Consequences

- `text.keys`: the obsolete keys and the TaskReporting and iSCSIProtocolLevel keys now have rules for what an initiator does when a target
  sends them; a read-only initiator offers none of them except as the negotiation requires.
- `net.tcp3260`: port 3260 is the default and 860 may be used only when explicitly given; the row's anchor already covers it.
- No row is closed. Appendix D is the next real gap.

### Still unread

RFC 7143 Appendix D (D.2 onward) and Appendix E.1 beyond the first table, A.4 (read in the M0 pass), 9.4, 9.5, 10.1, 10.3, 10.5 to 10.7 (reported only);
RFC 7144 (iSCSIProtocolLevel); RFC 3723 1, 2.2, 2.3, 2.5, 2.6, 3.6 beyond what is recorded, 4, 5 (except 5.8.2, 5.8.3), 6 and appendices; RFC 8264 4, 5.2, 5.3,
6, 8 to 14; RFC 3454 appendix tables. T10 SAM, SPC and SBC remain absent. No decision D4 to D8 was taken.

## Reported in the eleventh pass (2026-12-20): confirmed by a second reader, not read by me

The session that started this one relayed a subagent's read of RFC 7143 Appendix D.2 to D.4, 9.4, 9.5, 10 and RFC 7144. I could not re-read any of it: the
`primarysource` server timed out on connect in this session, so `rfc_read` was unavailable. Nothing below is recorded as read by me. A second subagent then read part of it through `primarysource` and the
peer relayed that result (2026-12-20); items it confirmed or corrected are marked below. That is still subagent output, so the tags read "confirmed by a second reader", not "re-read". Recheck
against `rfc_read` before a row relies on any item.

- Appendix D.2 to D.4 (reported): at ERL 0, D.2.2 paragraph 2 (corrected by the second reader) Recover-Data-if-Possible sets reason "Protocol Service CRC error", clears the missing-PDU list and builds an abort only if TCB.StatusXferd is not TRUE; the link from a Data-In digest error to this routine was inferred, not read, and the D.2.2 callers were not read; D.3.2
  sends a Status SNACK only at ERL above 0 and at ERL 0 sets PerformConnectionCleanup with a cleanup timer of 0; Retransmit-Command does nothing at ERL 0;
  Status-Expect-Timeout at ERL 0 sends a Status SNACK only if InitiatorProactiveSNACKEnabled is set and the connection is LOGGED_IN, and at ERL above 0 sends a NOP-Out, not a SNACK (D.3.2 items confirmed by a second reader); D.4.2 asynchronous events lead to cleanup timers; reissue on a new connection has no ERL test in D.4.2 (section 7 ties connection recovery to level 2). The peer said the Appendix D introduction and D.1 were not re-read by the subagent either.
- 9.4 paragraphs 6, 8, 9 (confirmed by a second reader): an implementation of this key MUST provide an administrative way to disable sending the X#NodeArchitecture key, SHOULD provide a verbosity level,
  and MUST require administrator rights to display logged values; paragraph 10 adds a SHOULD to allow disabling disk logging and keeping logs for a fixed time.
- 9.5 paragraph 1 (confirmed by a second reader): iSCSI applies no access control to SCSI operations, and the design inference is that a read-only initiator is read-only only because it never builds write or task-management PDUs.
  This matched D5 in `AGENTS.md` at the time (superseded 2026-12-25: writes are planned).
- 10: 10.1.1 paragraph 2 (corrected): the SHOULD is on a stable presentation of SCSI initiator ports, and conservative ISID reuse is only the suggested means; 10.1.2 paragraph 4 (corrected):
  rediscovery after an unexpected session end is lowercase "should", not RFC 2119; 10.6 paragraph 4 state-changing commands MUST be non-immediate (confirmed by a second reader). 10.3 (timeouts relate to the NOP round
  trip times a safety factor, SCSI timeouts exceed iSCSI ones) stays reported only. Only 10.2 and 10.4 were re-read by me.
- RFC 7144 (confirmed by a second reader for 7.1.1, 5.1.1, 5.2.1, 5.2.2): 7.1.1 `iSCSIProtocolLevel` range 0 to 31, default 1, function Minimum, Irrelevant for Discovery sessions; if the answer is ignored
  or NotUnderstood, level-2 features MUST NOT be used; 5.1.1 PRI is a four-bit field in byte 2 that the sender MUST NOT set non-zero unless level 2; 5.2.1 Status Qualifier MUST be ignored unless
  level 2; 5.2.2 at level 2 the data segment MAY carry sense data at any time, and CHECK CONDITION still carries sense data. Section 3 is a terminology table with no requirements; section 6 adds
  TMFs 9 to 12 that need level 2 (6.1 to 6.3 read, 6.3.1 to 6.5 not read; a read-only initiator builds no TMF); section 9 is IANA only; sections 4 and 8 were not read. RFC 7143 13.24 (re-read) says the level for that document is "1".
- Anchors applied 2026-12-20: `login.negotiate` gains RFC 7144 7.1.1, `sess.sense` gains RFC 7144 5.2.1 and 5.2.2, `text.keys` gains 9.4. The `net.tcp3260` anchor to 10.3 was not applied because no second
  reader confirmed 10.3. The anchors point where to read; the rows stay `[open]`.

NOT READ in this pass by me: all of the above. Still unread overall: RFC 7143 Appendix D (except as reported), Appendix E.1 beyond the first table, RFC 7144, the
RFC 3454 tables, T10 SAM, SPC and SBC. No decision D4 to D8 was taken.

## Read in the twelfth pass (2026-12-24)

`primarysource` was available again. Three subagents read in parallel, read-only. "Re-read" means I read the text myself through `rfc_read` and it matches;
"reported" means subagent only. This pass supersedes the status (not the text) of the eleventh pass where an item is marked re-read here.

### Re-read by me

- RFC 7144 5 (5.1.1, 5.2.1, 5.2.2) and 7.1.1: as recorded in the eleventh pass. 5.2.2 paragraph 1 also restates that CHECK CONDITION data segments MUST contain sense data.
- RFC 7143 9.4 (paragraphs 6, 8 to 10) and 9.5 paragraph 1: as recorded in the eleventh pass.
- RFC 7143 10.1: 10.1.1 paragraph 2 the SHOULD is a stable presentation of SCSI initiator ports, and conservative ISID reuse ("should", lowercase) is how to achieve it; 10.1.2 paragraph 4
  rediscovery after an unexpected session end is lowercase "should"; 10.1.2 paragraph 7 a hardware vendor MUST make the node name configurable.
- RFC 7143 10.3: a basic delay estimate is the average NOP-Out/NOP-In turnaround times a safety factor such as 4 (paragraph 1); text negotiations MAY have time or exchange limits and
  those SHOULD be generous (paragraph 2); SCSI timeouts should (lowercase) exceed iSCSI timeouts plus recovery (paragraph 3). The `net.tcp3260` anchor to 10.3 is now applied.
- RFC 7143 Appendix D.2.2 and D.3.2 initiator pseudocode (illustrative, D intro). At ERL 0:
  - Recover-Data-if-Possible sets reason "Protocol Service CRC error", clears the missing list and builds an abort only if TCB.StatusXferd is not TRUE; no SNACK.
  - A bad data digest on Data-In does lead to Recover-Data-if-Possible: the digest branch sets send-data-SNACK and the call test follows the if/else by brace count. The
    eleventh pass called this link inferred; it is shown, though the pseudocode braces are irregular.
  - A Response with a mismatched ExpDataSN also calls it, with StatusXferd already TRUE, so no abort. A Response with a bad data digest only sets send-status-SNACK, which D.2.2 does not then use.
  - Recover-Status-if-Possible sets PerformConnectionCleanup and starts the cleanup timer at 0; Retransmit-Command-if-Possible does nothing; Status-Expect-Timeout-Handler sends a
    Status SNACK if InitiatorProactiveSNACKEnabled (LOGGED_IN, not failed). Above ERL 0 it sends a NOP-Out.
  - Note for the design: the appendix performs connection cleanup at ERL 0, while section 7 ties connection recovery to level 2. The appendix is illustrative, so follow section 7;
    that reading is mine, not the RFC's wording.
- RFC 3722, read whole. Unicode 3.2 (3); map B.1 and B.2 (4); NFKC MUST (5); prohibit C.1.1 to C.9 (6), U+3002 (6.1) and the ASCII ranges 0000-002C, 002F, 003B-0040, 005B-0060,
  007B-007F (6.2); bidi per RFC 3454 6 (7); table A.1 if the processing calls for an unassigned list (8). The permitted ASCII set is `-`, `.`, `0-9`, `:`, `a-z` (1 paragraph 7).
  Upper-case input from a user interface MUST be mapped to lower case (1 paragraph 8). RFC 3722 6 paragraph 3: iSCSI has further naming rules outside the profile.
  This narrows the eleventh-pass question about uppercase hex in `eui.` and `naa.` examples: entered names are lower-cased by B.2. Whether to reject or lower-case an uppercase name
  received from a target is still not stated in what was read.

### Reported, not re-read

- RFC 3454 tables: B.1 (lines 1753 to 1793, 27 code points mapped to nothing, none ASCII); B.2 maps 0041-005A to 0061-007A (lines 1794 onward, partly read); C tables at lines
  4427 to 4601; A.1 partly read. eid 4577 (held) would remove U+1806 from B.1; eid 806 (verified): table lines are ranges. NFKC's effect on ASCII was not stated by either RFC.
- RFC 7144: section 4.1 level "2" MUST be negotiated to use its features; 6 new TMFs 9 to 12 need level 2; 8 to 11 nothing for an initiator. All of 1 to 11 read by the subagent.
- RFC 7143 10.5 to 10.7 and Appendix E.1 (target behaviour tables, no RFC 2119 keywords); Appendix D.4.2 (connection recovery, no ERL test) and target sides (at ERL 0 a SNACK is rejected or the connection dropped).

### Still unread

RFC 3454 A.1 and B.2 in full, appendix D; RFC 7143 Appendix E.2 by me; RFC 3723 1, 2.2, 2.3, 2.5, 2.6, 4, 6 and appendices; RFC 8264 4, 5.2, 5.3, 6, 8 to 14. T10 SAM, SPC and SBC remain
absent. No row is closed and no decision D4 to D8 was taken.

## Review pass (2026-12-25)

Four read-only subagents checked this file and `ROADMAP.md` against the RFC text. I re-read the main findings (SendTargets records, 7.3, 7.9, 7.14, 9.2.1,
9.3.1, 11.9.1, 11.15.3, 11.19.1, 13.14, 4.2.7.1, RFC 1994 4.1) and corrected the statements above in place; the other corrections and the added anchors rest
on the reviewers' quotations. Each reviewer listed what it did not check, so this is not a full audit.

- Precedence: RFC 3723 3.5 paragraph 4 says MUST NOT tear down on an IKE delete and RFC 7143 9.3.3 paragraph 14 says SHOULD NOT; RFC 7143 9.3 paragraph 3 makes RFC 7146
  govern on a discrepancy.
- Reading the A.4 PDU vector as a header digest is my inference: A.4 prints only a PDU and "CRC:".
- Still-unread lists above dropped some items over time: RFC 7143 9.2.3, RFC 3723 3.2 (read by a subagent only) and the rest of RFC 3723 5.

- Second round, same day: `primarysource` did not connect, so the reviewers and I read the local RFC mirror (`D:\reference\rfc\mirror\rfc`) that it is
  built from; paragraph numbers were not checked through its tools and errata not re-checked by me. Corrected three RFC 8264 statements above. Added to
  `ROADMAP.md` initiator duties no row stated (6.4, 7.3 gap plugging, 7.7, 7.11, 7.15 with 6.3.5, 12, 13.23, 4.2.4, 11.13.5), dropped 13.14 from
  `sess.read`, and replaced a `hostile.sweep` citation of an `AGENTS.md` invariant that does not exist. The sections this round used were not
  all re-read in full.
- Third round, same day, again from the local mirror: corrected rows that overstated 6.4, 7.11, 7.15, 7.3 and 12; added duties from 7143 9.2, 11.4, 11.7,
  11.12 and RFC 3723 5.8.3, and a row `auth.mutual`. Also covers the 7.8 data-digest duty omitted above. In RFC 8264 section 1, the statement that IDNA2008
  no longer uses Stringprep is paragraph 3 and the "post-Stringprep" framing is paragraph 4. A reviewer found no errata entries for RFC 7143, 7144, 3723,
  1994 or 3722 in the mirror database. The R2T rule and the no-fallback rule are design choices, not RFC text.

## Read for write support (2026-12-25)

The owner's D5 decision (relayed; `PLAN.md`, Writes) makes earlier statements in this file that writes are out of scope, or that the initiator
never builds write PDUs, historical. Read through `primarysource` this pass, errata none for RFC 7143 (`rfc_errata`, status all):
4.2.2.4, 4.2.5.2, 7.3, 7.8, 7.11, 10.6, 11.7.1, 11.7.4, 11.7.5, 11.8, 13.10 to 13.14, 13.17, 13.18 in text; 11.3, 11.5, 11.6, 11.7, 4.2.2.1
and 4.2.3 in the normative view only (statements with requirement words), so their other prose is unread.

- An initiator MUST honour an R2T for a valid outstanding command and deliver all requested data (4.2.5.2 paragraph 8); its action for an R2T
  outside the command bounds is unspecified, so treating it as an error is this project's choice. R2Ts within a task are fulfilled in order (11.8).
- With `ImmediateData=No` and `InitialR2T=Yes` no unsolicited data is sent (13.11 paragraph 6).
- On a command timeout, an initiator that intends to continue the session MUST abort by task management or a "close the connection" logout (7.11 paragraph 2).
- Not stated in what was read: a Target Transfer Tag value for unsolicited Data-Out. Read 11.7 in full before `sess.write_unsolicited`.

## Review of the write rows (2026-12-27)

Three subagents reviewed the write rows; I re-read 4.2.5.3, 6.3.5, 7.9, 11.14.1 and 11.17.1 for the fixes. The T10 gap above also blocks `sess.write`.
The R2T statement above holds only for a command that sends data and an R2T within its bounds (4.2.5.2 paragraph 8). A Target Transfer Tag of 0xffffffff
means none is supplied (11.7.4 paragraph 3), which answers the open note on unsolicited Data-Out, though 11.7 has not been read in full.

## Read for SLP discovery (2026-12-27)

Read through `primarysource`. Status: RFC 4018 current, Proposed Standard, updated by RFC 7146, no errata; RFC 2608 current, Proposed Standard,
updates RFC 2165, updated by RFC 3224, one verified editorial erratum (eid 4290, section 4.1 cross-reference).

- In text: RFC 4018 4 (all subsections), 5, 6, 6.1. RFC 2608 4 (all), 6 (all), 7, 8 (all), 9.1, 11 (all), 12.2 (all), 13. RFC 3723 2.5.3.
- Requirement statements only: RFC 2608 17 (none found), RFC 7146 3 (IPsec; a search of RFC 7146 for 4018 and SLP found only the update and reference entries).
- Not read: RFC 2608 1 to 3, 5, 9.2 to 9.4, 10, 12.1, 12.3 to 12.5, 14 to 16, appendices; RFC 3111 (IPv6); RFC 3224; the service template and
  `service:` URL scheme RFCs that RFC 2608 cites; the rest of RFC 3723 2.5.
- Facts the rows rest on: UAs and SAs supporting the iSCSI target template MUST implement SLP over TCP (4018 4.1 paragraph 19). UAs MUST support
  SrvRqst, SrvRply and DAAdvert (2608 8 paragraph 6). A negative cache for authentication failures is a MUST (4018 6 paragraph 4; 3723 2.5.3
  paragraph 3, where security is not implemented). 4018 6 paragraph 4 also requires IP address and DNS domain limits, described there as configuration
  of each target. A service URL carries host, port, iSCSI name and optional identity; portal group and alias are attributes, which need the optional
  Attribute Request (2608 10, unread), so they are not planned.
- Unclear: the URL grammar in 4018 5.2 writes `iscsi-name = iscsi-char` with no repetition, though the text means a whole name. A port omitted from the
  URL has no default stated in what was read.

## Read for the Windows IPsec option (2026-12-27)

Microsoft Learn, read by a fetch subagent of this session (not by this session itself; `primarysource` `msdocs` has no page for these calls). Each page
showed `updated_at` 2024-02-22.

- `.../win32/api/ws2tcpip/nf-ws2tcpip-wsasetsocketsecurity`, `-wsaquerysocketsecurity`, `-wsasetsocketpeertargetname`.
- `.../win32/api/mstcpip/ns-mstcpip-socket_security_settings`, `-socket_security_settings_ipsec`, `-socket_security_query_info`,
  `ne-mstcpip-socket_security_protocol`.
- Stated: the set call is once per socket and before connect (client); the query is usable after connect; flags for guaranteed encryption and for
  allowing cleartext, the latter's absence meaning nothing is sent in clear; query flags for secured and encrypted; no IKE version or algorithm
  fields; a default policy needs a credential; an administrative policy overrides the request; minimum Windows Vista and Server 2008; `Fwpuclnt.lib`.
- Not stated in those pages: required privileges; tunnel or transport mode; the IKE version (AuthIP is called an enhanced IKE); the connect error when
  negotiation fails.
- Not read: the Secure Socket Extensions overview, `SOCKET_SECURITY_QUERY_TEMPLATE`, `SOCKET_PEER_TARGET_NAME`, any WFP page.

RFCs through `primarysource`: RFC 7143 9 (requirement statements); RFC 7146 1 (text), 3 and 4 (requirement statements).

## Read for naming the IPsec peer (2026-12-27)

Read by the same fetch subagent, not by this session. Each page showed `updated_at` 2024-02-22.

- `.../win32/api/mstcpip/ns-mstcpip-socket_peer_target_name`, `-socket_security_query_template`; `nf-ws2tcpip-wsasetsocketpeertargetname` again.
- Stated: the name is for a client to securely identify the peer to be authenticated, to prevent trusted man-in-the-middle attacks; on Windows Vista
  and Server 2008 it should refer to the peer computer principal; set before `WSAConnect` (error `WSAEISCONN` on a connected socket); peer token
  handles are returned only for a nonzero `PeerTokenAccessMask`.
- Not stated: the name's format, the authentication method, behaviour on a mismatch, valid access masks, any rule for comparing a peer token with the
  name, the order relative to `WSASetSocketSecurity`.
- Not read: the Secure Socket Extensions overview pages (no link was found to them).

## Read for the target role (2026-12-27)

- Through `primarysource`, RFC 7143: requirement statements of 6, 11.5, 11.6, 11.7, 11.17; text of 11.4.7, Appendix C, and 4.2.2 up to the start of
  4.2.2.3.4 paragraph 3. RFC 7143 9 (requirement statements, read the same day for the IPsec option).
- Rows also cite sections read in earlier passes for the initiator side (11.3, 11.4, 11.8, 11.14, 11.15, 11.18, 11.19, 12.1.3, 13); they have not been
  re-read for the target's duties. 7 and 15 have not been re-read for this.
- Microsoft Learn, read by a fetch subagent, not by this session: the iSCSI PowerShell module pages (`New-IscsiTargetPortal`,
  `Set-IscsiChapSecret`), the iSCSI Target Server overview, the storage driver index and the storage class driver introduction. They state port 3260
  and the authentication choices; nothing on device types, commands, VPD pages, sector sizes, read-only disks or CHAP length. Four guessed addresses,
  including an initiator overview page, returned 404. Not searched further: hardware certification requirements.
- Read while checking a reviewer's findings on the rows: requirement statements of 11.13 and 11.14; text of 4.3, 7.3, 7.7, 13.11. The reviewer (a
  subagent) reported no errata for RFC 7143; other findings it cited from 4.2, 6, 9.2.1, 11 and 13 were applied without a second reading by this session.
- The statement that an optical-drive device type needs the MMC standard is general knowledge, not read from any source here.

## Review of the SLP, IPsec and target rows (2026-12-27)

Three subagents reviewed the rows and their findings were applied. Read by this session while applying them: RFC 2608 9.2 (requirement statements),
RFC 3723 2.5.1 paragraphs 12 to 15, RFC 7143 11.4.11, 13.24, 13.25. Taken from the reviewers without a second reading: RFC 2608 6 and 8 details,
RFC 7143 4.2.3.3, 6.3.1, 11.6.1, 11.12, RFC 1994 4.1, and the Microsoft Learn statements about the default policy's authentication methods (a reviewer
fetched the pages directly). RFC 2608 6 paragraph 2 also requires a user agent to interpret SAAdverts.

## Read for the `fakedisk` hooks (2026-12-27)

RFC 7143 11.9.1 (event codes 1 to 3 and their parameters), 11.13.5 paragraphs 1 to 12 (a redirection carries `TargetAddress`), 11.19 (requirement
statements), 13.9.

## Read to check the `fakedisk` rows (2026-12-27)

Through `primarysource`, RFC 7143 (`rfc_info`: PROPOSED STANDARD, current, errata none as of 2026-10-29). Read with `rfc_read`: 4.2.2.1, 4.2.2.2,
4.2.5.1, 4.2.6, 6.3 paragraphs 1 to 24, 7.1.4.1, 7.3, 7.11, 11.4.2, 11.4.3, 11.9.1, 11.13.5, 11.17.1, 11.19, 13.9, 13.15, 13.16, Appendix C.

- 4.2.5.1 paragraph 1: the response to any request MUST be sent over the same connection. Paragraph 2: for a read the target MUST send the data, if any,
  followed by the status on that connection; for a write it MUST return R2T, if any, and the status there. The sentences are about connection allegiance.
- No sentence read permits a target to leave a SCSI command unanswered, and none gives a time limit (7.1.4.1 paragraph 12: timeout values are outside
  the document). A missing response is foreseen when the session ends (11.4.3 paragraph 8) and for tasks dropped after an Async Message drop
  notification (11.9.1 paragraphs 8 and 14). Reading a permanent silence as non-conforming is this project's inference.
- On its own timeout the initiator aborts by task management or a close-the-connection logout (7.11 paragraph 2), which the target still answers.

## Read for the first target code (2026-12-27)

Read with `rfc_read` for RFC 7143 (errata field on each page read: none): 4.2.2.1, 4.2.4, 4.2.5.2, 6 (6.1 to 6.4), 7.3, 7.7, 11.2,
11.3, 11.4, 11.5, 11.6, 11.7, 11.10, 11.11, 11.12, 11.13, 11.14, 11.15, 11.17, 11.18, 11.19, 12.1 (first page), 13 (13.1 to 13.26) and
Appendix C. Searched with `rfc_grep` only: 11.16 (SNACK), not read.

The owner decided on 2026-12-27 to implement without buying the T10 standards (`PLAN.md`). The SCSI facts the code states:

| Fact | Where it came from |
|---|---|
| CHECK CONDITION is 0x02, GOOD 0x00 | RFC 7143 11.4.2; `scsikit::device` |
| Unexpected unsolicited data: sense key 0x0B, ASC 0x0C, ASCQ 0x0C | RFC 7143 11.4.7.2 |
| Fixed-format sense data: byte 0 = 0x70, byte 2 key, byte 7 = 10, bytes 12 and 13 ASC and ASCQ, 18 bytes | Linux `drivers/scsi/scsi_common.c`, `scsi_set_sense_buffer` (WebFetch of `torvalds/linux` master, as summarised by the fetch tool). SPC not read |
| Sense key DATA PROTECT is 0x07 | Linux `include/scsi/scsi_sense.h` (same way) |
| ASC 0x27, ASCQ 0x00 (write protected), sent when a write is refused | Unverified: no source read |
| Sense key 0x04 (hardware error), used only if a device returns CHECK CONDITION with no sense data | Unverified: no source read |
| LOGICAL UNIT RESET is answered Function complete: no task is running and the device keeps no state a reset would clear | Design choice. SAM not read, so this is unverified; no Unit Attention is established |
