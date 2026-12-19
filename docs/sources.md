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
  it; C and R are binary values of at most 1024 bytes in binary form. RFC 1994 4.1: the response value is the hash over the
  Identifier, then the secret, then the Challenge Value (16 octets for MD5).
- Command numbering (4.2.2.1): CmdSN, ExpCmdSN, MaxCmdSN use RFC 1982 serial number arithmetic with SERIAL_BITS 32; the window is
  ExpCmdSN to MaxCmdSN inclusive; an update with MaxCmdSN below ExpCmdSN - 1 is ignored; a PDU's MaxCmdSN or ExpCmdSN only
  replaces the local value when greater. StatSN (4.2.2.2) is a per-connection plain mod 2**32 counter.
- SendTargets (Appendix C): one Text Request with exactly one key; `SendTargets=All` on a discovery session only; an empty value
  on a normal session; the response is `TargetName` records each followed by `TargetAddress=host[:port],tag` lines and no other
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
  writes and are out of scope under D5.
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
