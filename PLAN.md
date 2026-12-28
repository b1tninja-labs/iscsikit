# iscsikit plan: iSCSI initiator: PDUs, login, discovery, LUN access read-only by default

Written 2026-12-19 as a plan-level project from the storage-protocols split memo (`docs/design-memo.md`). Nothing here is built:
there is no `Cargo.toml` yet, so no command in this directory will run. Wave: 2. The deliverable of this stage is
the decisions and the obligation matrix in `ROADMAP.md`.

## Scope

A Rust workspace. `iscsikit` is the RFC 7143 PDU codec, text-key login negotiation, CHAP (RFC 1994) and no-auth, SendTargets discovery, optional SLPv2 discovery (feature `slp`, below), and a sans-I/O initiator session carrying `scsikit` commands; `iscsikit-std` (planned) is the TCP adapter on the iSCSI port; a feature gives a LUN as a `diskkit::ByteSource`, so a LUN carries a partition table that `diskkit` reads and an NTFS volume that `ntfskit` reads. The standard in force is RFC 7143, which obsoletes RFC 3720.

## Language

Rust, sans-I/O core, a separate `std` adapter and a CLI, following `rdpkit`, `dnskit`, `pcapkit` and `diskkit`. Decided (D2, below); Python bindings are a later question.

## Depends on

`scsikit` (blocked on T10 sources); `cryptokit` (MD5 for CHAP; no CRC-32C there yet, owner decision D7); `diskkit` for the adapter.

## What is deliberately not built

- A general-purpose storage server. A target role for serving fake devices is planned, below.
- Error recovery above level 0, multiple connections per session, iSNS (RFC 4171), an IPsec or IKE implementation (RFC 7146; an optional use of Windows IPsec is planned, below).
- iSER and other RDMA transports; iSCSI boot.
- Bidirectional commands. Unsolicited write data (immediate data or unsolicited Data-Out) and task management are later rows, not exclusions.
- Mutual CHAP in the first milestone; it is a later row.

## Writes (owner decision D5, decided)

Relayed on 2026-12-25 by the planning session, which reports the owner saying of `smbkit` "we do want write support" on terms that session had
proposed (the codec encodes writes as the protocol defines them; client and CLI read-only by default, writes explicitly enabled), and then, asked
"Should write support also cover iSCSI disks?", answering "iSCSI too". This session did not hear it from the owner directly. It approves plan text,
not code, a push or a live connection.

- The codec covers the write PDUs (Data-Out, R2T). The session and CLI refuse to issue a write unless the caller enables writes explicitly.
- The first write milestone (M6) sends only solicited data: it offers `ImmediateData=No` and `InitialR2T=Yes`, so every byte answers an R2T.
  This is the plan's choice of the smallest conforming path, not an RFC requirement.
- A write whose outcome is unknown (timeout or lost connection) is reported as unknown and never reissued automatically (design choice).
- On a command timeout in M6, if the session is to continue, the initiator sends a "close the connection" Logout, which RFC 7143 7.11 allows in place of task management. With one connection that logout ends the session, so a new login follows.
- Write CDBs come from `scsikit`, whose plan was a read-only subset and which is blocked on T10 sources; durability (cache flush) is a SCSI matter
  for it too. `diskkit::ByteSource` is read-only, so writes go through `iscsikit`'s own API.
- With writes, the digest decision (D7) protects data being changed, not only data being read.

## SLP discovery (optional feature `slp`)

Relayed on 2026-12-27 by the planning session: asked "Plan SLP as an optional iscsikit feature?", the owner answered "Plan it there". This session did
not hear it from the owner directly; `lankit`'s `PLAN.md` records the same decision (its D8). It approves plan text, not code, a push or network traffic.

- A Cargo feature `slp`, off by default, finds iSCSI targets with SLPv2 (RFC 4018 over RFC 2608) beside SendTargets. `iscsikit` is the user agent only:
  it never registers or advertises anything. iSNS stays excluded.
- `iscsikit` holds the SLP messages, the iSCSI service URL and the user-agent state sans-I/O. `lankit` owns the sockets and timers and calls it. The
  library does not depend on `lankit`; the CLI may.
- What SLP returns is a candidate, not a trusted target. The library never logs in to one on its own (design choice).
- `iscsikit` does not implement IPsec (the Windows option below covers only the iSCSI connection), so it neither uses nor relies on the `auth-name`, `auth-addr`, `auth-cred` and `boot-list` attributes obtained by
  SLPv2 (RFC 4018 6.1 paragraph 3 forbids using them without IPsec).
- Open: whether a query may filter on `auth-name` (RFC 4018 5.2 shows such queries; 6.1 paragraph 3 forbids using the attribute without IPsec, and
  whether a filter is a use is not stated). The plan sends no `auth-*` or `boot-list` predicate until decided.
- Known gap: RFC 4018 6.1 and RFC 3723 expect IPsec for IP storage clients. This adds to the IPsec non-conformance the plan already has.
- More gaps: RFC 4018 6 paragraph 4 also requires IP address range and DNS domain limits, which are not planned (read here as configuration of targets);
  RFC 2608 9.2 requires every SLP agent to implement DSA, and this plan verifies no SLP signatures (RFC 4018 6.1 makes SLPv2 authentication optional
  to implement and use for IP storage).
- IPv6 SLP (RFC 3111) has not been read and is not planned yet.

## Windows IPsec option (feature `windows-ipsec`)

Relayed on 2026-12-27 by the planning session, which quotes the owner: "plan the Windows IPsec option in iscsikit". This session did not hear it from
the owner directly. It approves plan text, not code, a push, network traffic or a change to any machine's IPsec settings. Names and layout below are
proposals.

- A feature `windows-ipsec` of `iscsikit-std`, off by default and Windows only, requires the operating system's IPsec on the iSCSI TCP connection and
  checks it. `iscsikit` implements no IPsec or IKE of its own.
- The calls are foreign functions, so they need `unsafe`. Proposed: a small member crate `iscsikit-ipsec-win` holds all of it behind a safe API, and
  the other crates keep `unsafe_code = "forbid"` (the layout `vcikit` uses for its J2534 backend).
- `std::net::TcpStream::connect` cannot be used: Windows takes the setting before `connect`, once per socket. That crate creates the socket, calls
  `WSASetSocketSecurity` (protocol `SOCKET_SECURITY_PROTOCOL_IPSEC`, `SOCKET_SETTINGS_GUARANTEE_ENCRYPTION` set, `SOCKET_SETTINGS_ALLOW_INSECURE`
  not set), connects, calls `WSAQuerySocketSecurity`, and hands the adapter a stream only when both the secured and the encrypted flags are present.
- Required means required: any failure closes the connection and is reported. There is no retry without IPsec. It applies to every connection of the
  run: discovery, normal and redirected.
- The default Windows policy needs a credential already present (a certificate or domain membership, for example), and an administrator's IPsec policy
  can override what the program asks for. `iscsikit` creates no policy, takes no user name or password for it, and changes no machine setting.
- **No conformance claim.** The query result does not say which IKE version or algorithms were used, and the pages read do not say whether the socket
  API uses tunnel or transport mode. RFC 7143 9.3 and RFC 7146 set requirements on both (IPsec v2 with ESP in tunnel mode is a MUST for an
  implementation). The policy documented for a NULL settings argument lists 3DES and `DH_GROUP_2` proposals among others, while RFC 7146 dropped the 3DES requirement and
  RFC 7143 9.3.3 says a group of at least 2048 bits SHOULD be offered in all proposals (that the plan's explicit settings get the same proposals is an
  inference). So the option is reported as "the operating system says the
  connection is secured and encrypted", never as RFC 7143 IPsec compliance.
- The flags are checked once, after the connection is established. No page read says they hold afterwards, or how an administrative policy (an
  exemption, say) interacts with the request for no cleartext. The plan does not use WFP to query or watch the policy.
- Unchanged unless the owner says otherwise: the CHAP secret minimum (`auth.chap` aborts under 96 bits; RFC 7143 9.2.1 allows a shorter secret only
  under IPsec encryption meeting 9.3.2, which the query cannot show), and SLP `auth-*` and `boot-list` attributes stay unused. The option covers the iSCSI TCP
  connection, not SLP traffic.
- Requiring a named peer is opt-in (relayed on 2026-12-27 by the planning session: asked "Let the client optionally require a named IPsec peer?", the
  owner answered "Add it as opt-in"). With no name, whatever peer the Windows policy accepts is accepted: the documented default policy lists `IKE_ANONYMOUS` and
  `Null-Root-Config` methods and the query flags say nothing about who the peer is, so the output never says it was authenticated. With a name, the crate sets it with
  `WSASetSocketPeerTargetName` before `WSAConnect`; if that call fails, there is no connection. The same name is required of every connection of the
  run, so a redirect to another computer is meant to fail (design choice). Microsoft says, of Vista and Server 2008, that the name should refer to the peer computer principal.
- **Not established:** that a wrong name is refused. The pages read do not give the name's format, the authentication methods it applies to, what
  happens on a mismatch or which call reports it. Until a live test shows a wrong name refused (`ipsec.live`), the output says the name was requested,
  not that the peer was verified. The query can return a token for the peer computer, but no page read says how to compare it with the name, so the
  plan does not do that.
- Open: which privileges the calls need (the pages read are silent).
- Not planned: the same option on Linux or other systems (no per-socket equivalent for unprivileged programs has been confirmed or looked for here).

## Target role: serving fake devices (planned)

Relayed on 2026-12-27 by the planning session: the owner said Windows' built-in iSCSI initiator "sounds like an interersting opportunity to serve fake
devices" (their spelling) and, asked "Plan an iSCSI target that serves fake devices?", answered "Plan it". This session did not hear it from the owner
directly. This lifts the earlier "A target (server)" exclusion for planning. It approves plan text, not code, a push, a listening socket, a connection
or a change to any machine.

**Split.** `iscsikit` gets the iSCSI target role (feature `target`, sans-I/O; a listener in `iscsikit-std`). It hands each command's CDB, LUN and data
to a device supplied by the caller. `scsikit` gets the device that answers: see its `PLAN.md`, Device side. The first peer of interest is Windows'
built-in initiator.

**Uses:** serving disk images read-only, generated contents, and fault injection.

**What can be planned from RFC 7143 (milestone M9):** login and negotiation as the target, CHAP as the authenticator (and target authentication),
discovery sessions with SendTargets, command and status numbering, Data-In, R2T and Data-Out, carriage of status and sense data, task management,
NOP, logout, Reject, and error recovery level 0. Faults below SCSI need nothing else: a delayed or missing reply, a dropped connection, a Reject, a
refused login.

**What is blocked on T10 (absent):** every answer that is SCSI's: the INQUIRY and capacity data, LUN reporting and LUN encoding, CDB formats, sense data
and what LOGICAL UNIT RESET does (RFC 7143 refers to SAM). So a target built from M9 alone can log in and
list targets but cannot present a disk. Bad sectors, not-ready, and a wrong or changing size are SCSI answers and wait with them.

**Decided (owner, 2026-12-27, "Wait for T10"):** planning the fake disk itself waits for the T10 standards, and the USB documents are not used in their place. The target role above is not affected. A separate `fakedisk` project (`../fakedisk/PLAN.md`,
asked for by the owner later the same day) is a scope plan for the program around it; it plans no SCSI details.

**What a program around the target needs** (asked for by `fakedisk`, `../fakedisk/PLAN.md`): observing every PDU, a fault decision per request,
events the program starts, several targets changed at run time with caller-supplied policy and secrets, and running with no device (rows `tgt.observe`,
`tgt.events`, `tgt.targets` and the extended `tgt.faults`, `tgt.device`, `tgt.listen`). These are design choices of this project, not protocol
requirements. The hooks can also make the target break RFC 7143: above all, a SCSI command that is never answered while its session lasts (4.2.5.1; `tgt.device`,
`tgt.faults`). The caller switches such a fault on; it is never a default. Command line, profiles, fault scripts, the control interface and the request log belong to the program.

**Windows' initiator:** Microsoft Learn pages searched on 2026-12-27 state the default port 3260 and the choices none, one-way CHAP and mutual CHAP.
None states which device types it accepts, which commands or VPD pages a target must answer, sector sizes, read-only behaviour or a CHAP secret
length. Only a live test can settle these, and that test is the owner's to run or authorise, since adding a target portal changes the machine.

**Live test, 2026-12-28** (run by the owner): the initiator discovered, logged in to and read a `fakedisk` target on the same machine with no
authentication; results in `scsikit` `docs/sources.md`, Observed from Windows. CHAP, digests, reconnection and long idle were not tried.

**Terms.**

- The library allows what the protocol uses; restrictions are the caller's to turn on. Login without authentication is offered only if configured.
- Devices are read-only by default; accepting writes is enabled explicitly (decision D5).
- `iscsikit-cli` listens only on an address the caller names; it has no default (design choice). Windows connects to a target on the same
  machine (live test above).
- A listener reads input from untrusted peers: every length is bounded before use, as for the initiator.
- **Gaps:** RFC 7143 requires a target to implement IPsec, which this plan does not (the Windows IPsec option is planned for the initiator only);
  RFC 7143 13.1 requires CRC32C digests of every target, which this plan lacks until D7. LOGICAL UNIT RESET answers Function complete without telling the device (the first slice completes each command before reading the
  next; not checked against SAM).

**Images.** Serving an image needs only its bytes, through a byte source the caller supplies (`diskkit::ByteSource` in the adapter). Presenting a
directory or a `udfvol` or `iso9660` tree as a disk would need something to write a filesystem image, which nothing here is planned to do. An
optical-drive device type needs the MMC standard, which is not available, so it is not planned.

## Implement without the T10 standards

Decided by the owner on 2026-12-27, told to the `iscsikit` session: "I guess let's implement without the primarysources for now I don't want to pay the money and
we should be able to figure it out". Read here as: write the code now, without buying the T10 standards, working SCSI details out from free sources. It
supersedes the "Wait for T10" decision wherever this repository records it, and approves code, not a push, a change to this machine or a connection to another
host. Every SCSI number and layout is recorded in `docs/sources.md` with where it came from; what no source confirms is marked unverified.

## Owner decisions that touch this project

Decided by the owner on 2026-12-19 (relayed by the planning session): D1, extract `gsskit` from `rdpkit`; D2, Rust; D3, the names stay as named (still unchecked on crates.io, PyPI and GitHub, and nothing is reserved). D1 touches `iscsikit` only in that CHAP (MD5, RFC 1994) needs no `gsskit`, so the project does not wait for it. Still open: visibility and remotes (D4; the licence is decided, Apache-2.0) and D6 to D8 (D5 is decided, above). The list below is the original wording of the decisions; read D1 to D3 as decided.

D1 authentication provider (extract `gsskit` from `rdpkit`, or depend on it by path); D2 language and bindings; D3 the
name (unchecked on crates.io, PyPI and GitHub); D4 licence, visibility and remotes; D5 write support; D6 which hosts may be
used for live verification (nothing has connected anywhere); D7 CRC-32C in `cryptokit`; D8 T10 documents. The full list is
in `docs/design-memo.md`. No decision was taken for the owner.

**Observed 2026-12-27:** the repository has an `origin` on GitHub (`b1tninja-labs/iscsikit`), visibility public, last pushed 2026-12-21, with no licence
file. This session did not create or push it. The licence part of D4 was decided on 2026-12-27: the owner chose Apache-2.0 (`LICENSE`). Visibility and remotes are not recorded as decided.

