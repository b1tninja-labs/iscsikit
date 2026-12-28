//! The target side of one iSCSI connection (RFC 7143), one connection per session, ErrorRecoveryLevel 0, no digests.
//!
//! The only authentication method is `None`, offered when [`TargetConfig::allow_no_auth`] is set. CHAP, which RFC 7143
//! requires an implementation to support, is not here yet. Commands that would move data to the target are refused.

use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::sync::atomic::{AtomicU16, Ordering};

use scsikit::device::{CHECK_CONDITION, Command, Device, GOOD};

use crate::pdu::{Assembler, BHS_LEN, Pdu, RESERVED_TAG, encode_segments, opcode};
use crate::text;

/// Default MaxRecvDataSegmentLength (13.12). This target declares no other, so it bounds every received data segment.
const MAX_RECEIVE_DATA: usize = 8192;
/// Default and largest MaxBurstLength this target negotiates (13.13).
const MAX_BURST: u32 = 262_144;
/// Commands the initiator may send ahead: MaxCmdSN - ExpCmdSN + 1.
const COMMAND_WINDOW: u32 = 32;
/// Limit on one login or text key sequence; 6.1 requires at least 8192.
const MAX_TEXT: usize = 16_384;
/// Limit on the keys of one Full Feature Phase negotiation.
const MAX_EXCHANGE_KEYS: usize = 64;
/// Limit on Login Requests in one Login Phase.
const MAX_LOGIN_PDUS: u32 = 32;
/// Limit on refused writes still waiting for their unsolicited Data-Out.
const MAX_PENDING: usize = 32;
/// This target has one portal group.
const PORTAL_GROUP: u16 = 1;

const FINAL: u8 = 0x80;

/// Sense keys and additional sense codes of the refusals made here.
const DATA_PROTECT_WRITE_PROTECTED: (u8, u8, u8) = (0x07, 0x27, 0x00);
/// RFC 7143 11.4.7.2, "Unexpected unsolicited data".
const UNEXPECTED_UNSOLICITED_DATA: (u8, u8, u8) = (0x0b, 0x0c, 0x0c);

/// Login Response Status-Class and Status-Detail (11.13.5).
mod status {
    pub const INITIATOR_ERROR: u16 = 0x0200;
    pub const AUTHENTICATION_FAILURE: u16 = 0x0201;
    pub const NOT_FOUND: u16 = 0x0203;
    pub const UNSUPPORTED_VERSION: u16 = 0x0205;
    pub const MISSING_PARAMETER: u16 = 0x0207;
    pub const SESSION_TYPE_NOT_SUPPORTED: u16 = 0x0209;
    pub const SESSION_DOES_NOT_EXIST: u16 = 0x020a;
    pub const INVALID_DURING_LOGIN: u16 = 0x020b;
}

/// Reject reasons (11.17.1).
mod reason {
    pub const PROTOCOL_ERROR: u8 = 0x04;
    pub const NOT_SUPPORTED: u8 = 0x05;
    pub const TASK_IN_PROGRESS: u8 = 0x07;
    pub const INVALID_FIELD: u8 = 0x09;
    pub const LONG_OPERATION: u8 = 0x0a;
}

/// What a connection serves.
#[derive(Debug, Clone)]
pub struct TargetConfig {
    pub target_name: String,
    /// Accept `AuthMethod=None`. Without it every login is refused.
    pub allow_no_auth: bool,
}

/// Something the peer did that ends the connection without a reply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// A data segment longer than this target accepts.
    DataTooLong(usize),
    /// A PDU whose contents break the layout or phase rules (7.7).
    Format(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::DataTooLong(length) => {
                write!(f, "data segment of {length} bytes is over the limit")
            }
            Error::Format(what) => write!(f, "protocol error: {what}"),
        }
    }
}

impl std::error::Error for Error {}

/// What happened in the last call of [`Connection::receive`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionEvent {
    LoginAccepted {
        initiator_name: String,
        isid: [u8; 6],
        discovery: bool,
    },
    LoginRefused {
        class: u8,
        detail: u8,
    },
    Command {
        lun: [u8; 8],
        cdb: Vec<u8>,
        status: u8,
    },
    /// A Reject PDU was sent.
    Rejected {
        reason: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// No Login Request yet.
    Start,
    Login,
    Full,
    Closed,
}

#[derive(Debug, Default)]
struct Login {
    isid: [u8; 6],
    cid: u16,
    itt: u32,
    stage: u8,
    pdus: u32,
    text: Vec<u8>,
    seen: HashSet<String>,
    /// A complete key sequence has been processed, so the names are settled.
    named: bool,
    initiator_name: String,
}

#[derive(Debug, Clone, Copy)]
struct Parameters {
    /// The initiator's MaxRecvDataSegmentLength.
    max_send_data: u32,
    max_burst: u32,
    immediate_data: bool,
}

/// A refused command whose unsolicited Data-Out has not ended.
#[derive(Debug)]
struct Refused {
    itt: u32,
    cmd_sn: u32,
    lun: [u8; 8],
    cdb: Vec<u8>,
    write_length: u32,
    read_length: u32,
    sense: (u8, u8, u8),
}

/// A text negotiation in progress in the Full Feature Phase.
#[derive(Debug)]
struct Exchange {
    itt: u32,
    text: Vec<u8>,
    seen: HashSet<String>,
}

/// The Target Transfer Tag of text exchanges; there is at most one at a time.
const TEXT_TAG: u32 = 1;

/// The reply size at which held commands wait for the next call.
pub const REPLY_BUDGET: usize = 1024 * 1024;

pub struct Connection {
    config: TargetConfig,
    portal_address: String,
    assembler: Assembler,
    phase: Phase,
    login: Login,
    discovery: bool,
    parameters: Parameters,
    stat_sn: u32,
    exp_cmd_sn: u32,
    /// Commands that arrived ahead of ExpCmdSN; `None` marks a CmdSN settled by task management.
    held: BTreeMap<u32, Option<Pdu>>,
    refused: Vec<Refused>,
    exchange: Option<Exchange>,
    events: Vec<ConnectionEvent>,
}

impl Connection {
    /// `portal_address` is the `address:port` the peer connected to, as SendTargets reports it.
    pub fn new(config: TargetConfig, portal_address: String) -> Self {
        Connection {
            config,
            portal_address,
            assembler: Assembler::new(MAX_RECEIVE_DATA),
            phase: Phase::Start,
            login: Login::default(),
            discovery: false,
            parameters: Parameters {
                max_send_data: MAX_RECEIVE_DATA as u32,
                max_burst: MAX_BURST,
                immediate_data: true,
            },
            stat_sn: 0,
            exp_cmd_sn: 0,
            held: BTreeMap::new(),
            refused: Vec::new(),
            exchange: None,
            events: Vec::new(),
        }
    }

    /// The connection is over: send what [`receive`](Self::receive) returned, then close the transport.
    pub fn is_closed(&self) -> bool {
        self.phase == Phase::Closed
    }

    /// The Login Phase has completed successfully and the connection is open.
    pub fn is_logged_in(&self) -> bool {
        self.phase == Phase::Full
    }

    /// A held command is next in order and waits for another call of [`receive`](Self::receive).
    pub fn has_ready(&self) -> bool {
        !self.is_closed() && self.held.contains_key(&self.exp_cmd_sn)
    }

    /// What happened in the last call of [`receive`](Self::receive), including a call that failed.
    pub fn events(&self) -> &[ConnectionEvent] {
        &self.events
    }

    /// Take bytes from the transport and return the bytes to send back.
    ///
    /// Commands held back for CmdSN order stop being executed once the reply reaches [`REPLY_BUDGET`], so one call
    /// cannot be made to build an unbounded reply. While [`has_ready`](Self::has_ready) is true, send the reply and
    /// call again with no bytes. A caller that must bound memory also passes at most [`BHS_LEN`] bytes per call.
    ///
    /// On an error the connection is closed and nothing is to be sent.
    pub fn receive(&mut self, bytes: &[u8], device: &mut dyn Device) -> Result<Vec<u8>, Error> {
        self.events.clear();
        let mut input = bytes;
        let mut out = Vec::new();
        if self.phase == Phase::Full
            && let Err(error) = self.deliver(device, &mut out)
        {
            self.phase = Phase::Closed;
            return Err(error);
        }
        while !self.is_closed() {
            let step = match self.assembler.next(&mut input) {
                Ok(None) => break,
                Ok(Some(pdu)) if self.phase == Phase::Full => {
                    self.full_feature(pdu, device, &mut out)
                }
                Ok(Some(pdu)) => self.login_phase(&pdu, &mut out),
                Err(too_long) => Err(Error::DataTooLong(too_long.0)),
            };
            if let Err(error) = step {
                self.phase = Phase::Closed;
                return Err(error);
            }
        }
        Ok(out)
    }

    // Login Phase (6.3, 11.12, 11.13).

    fn login_phase(&mut self, pdu: &Pdu, out: &mut Vec<u8>) -> Result<(), Error> {
        if pdu.opcode() != opcode::LOGIN_REQUEST {
            if self.phase == Phase::Start {
                return Err(Error::Format(
                    "a PDU other than a Login Request before login",
                ));
            }
            self.refuse_login(status::INVALID_DURING_LOGIN, out);
            return Ok(());
        }
        if !pdu.immediate() || !pdu.ahs.is_empty() {
            return Err(Error::Format("Login Request header"));
        }
        let flags = pdu.flags();
        let (transit, more) = (flags & 0x80 != 0, flags & 0x40 != 0);
        let (current, next) = ((flags >> 2) & 3, flags & 3);
        if self.phase == Phase::Start {
            self.phase = Phase::Login;
            self.login.isid = pdu.array(8);
            self.login.cid = pdu.u16_at(20);
            self.login.itt = pdu.itt();
            self.login.stage = current;
            self.exp_cmd_sn = pdu.u32_at(24);
            self.stat_sn = pdu.u32_at(28);
            if pdu.bhs[3] != 0 {
                self.refuse_login(status::UNSUPPORTED_VERSION, out);
                return Ok(());
            }
            // One connection per session: there is never a session to add to.
            if pdu.u16_at(14) != 0 {
                self.refuse_login(status::SESSION_DOES_NOT_EXIST, out);
                return Ok(());
            }
        }
        self.login.pdus += 1;
        let consistent = self.login.isid == pdu.array(8)
            && self.login.cid == pdu.u16_at(20)
            && self.login.itt == pdu.itt()
            && pdu.u16_at(14) == 0
            && self.login.stage == current
            && current <= 1
            && !(transit && more)
            && !(transit && (next <= current || next == 2));
        if !consistent
            || self.login.pdus > MAX_LOGIN_PDUS
            || self.login.text.len() + pdu.data.len() > MAX_TEXT
        {
            self.refuse_login(status::INITIATOR_ERROR, out);
            return Ok(());
        }
        self.login.text.extend_from_slice(&pdu.data);
        if more {
            self.login_response(current << 2, 0, &[], out);
            return Ok(());
        }
        let data = std::mem::take(&mut self.login.text);
        let reply = match self.negotiate(&data, current, transit && next == 3) {
            Ok(reply) if reply.len() <= MAX_RECEIVE_DATA => reply,
            Ok(_) => {
                self.refuse_login(status::INITIATOR_ERROR, out);
                return Ok(());
            }
            Err(code) => {
                self.refuse_login(code, out);
                return Ok(());
            }
        };
        let mut response_flags = current << 2;
        let mut tsih = 0;
        if transit {
            response_flags |= 0x80 | next;
            self.login.stage = next;
            if next == 3 {
                tsih = next_tsih();
                self.phase = Phase::Full;
                self.events.push(ConnectionEvent::LoginAccepted {
                    initiator_name: self.login.initiator_name.clone(),
                    isid: self.login.isid,
                    discovery: self.discovery,
                });
            }
        }
        self.login_response(response_flags, tsih, &reply, out);
        Ok(())
    }

    fn login_response(&mut self, flags: u8, tsih: u16, data: &[u8], out: &mut Vec<u8>) {
        let mut pdu = Pdu::new(opcode::LOGIN_RESPONSE, flags);
        pdu.bhs[8..14].copy_from_slice(&self.login.isid);
        pdu.put_u16(14, tsih);
        pdu.put_u32(16, self.login.itt);
        self.put_status_numbers(&mut pdu);
        encode_segments(&pdu.bhs, &[], data, out);
    }

    fn refuse_login(&mut self, code: u16, out: &mut Vec<u8>) {
        let [class, detail] = code.to_be_bytes();
        let mut pdu = Pdu::new(opcode::LOGIN_RESPONSE, 0);
        pdu.bhs[8..14].copy_from_slice(&self.login.isid);
        pdu.put_u32(16, self.login.itt);
        pdu.bhs[36] = class;
        pdu.bhs[37] = detail;
        pdu.encode_into(out);
        self.events
            .push(ConnectionEvent::LoginRefused { class, detail });
        self.phase = Phase::Closed;
    }

    /// Process one complete key sequence of the Login Phase and return the reply text, or the status that refuses it.
    fn negotiate(&mut self, data: &[u8], stage: u8, finishing: bool) -> Result<Vec<u8>, u16> {
        let pairs = text::parse(data).map_err(|_| status::INITIATOR_ERROR)?;
        for (key, _) in &pairs {
            if !self.login.seen.insert((*key).to_owned()) {
                return Err(status::INITIATOR_ERROR);
            }
        }
        let find = |wanted: &str| {
            pairs
                .iter()
                .find(|(key, _)| *key == wanted)
                .map(|(_, value)| *value)
        };
        let mut reply = Vec::new();
        let first = !self.login.named;
        if first {
            self.login.named = true;
            self.login.initiator_name = find("InitiatorName")
                .filter(|n| !n.is_empty() && n.len() <= 223)
                .ok_or(status::MISSING_PARAMETER)?
                .to_owned();
            self.discovery = match find("SessionType") {
                None | Some("Normal") => false,
                Some("Discovery") => true,
                Some(_) => return Err(status::SESSION_TYPE_NOT_SUPPORTED),
            };
            if !self.config.allow_no_auth {
                return Err(status::AUTHENTICATION_FAILURE);
            }
            if !self.discovery {
                let name = find("TargetName").ok_or(status::MISSING_PARAMETER)?;
                if name != self.config.target_name {
                    return Err(status::NOT_FOUND);
                }
            }
        } else if find("SessionType").is_some() || find("TargetName").is_some() {
            return Err(status::INITIATOR_ERROR);
        }

        for &(key, value) in &pairs {
            if matches!(value, "Reject" | "Irrelevant" | "NotUnderstood") {
                // The one key this target proposes is ImmediateData, and it is proposed with the last response.
                return Err(status::INITIATOR_ERROR);
            }
            match (key, stage) {
                (
                    "InitiatorName" | "InitiatorAlias" | "SessionType" | "TargetName"
                    | "X#NodeArchitecture",
                    _,
                ) => {}
                ("AuthMethod", 0) => {
                    if !value.split(',').any(|method| method == "None") {
                        return Err(status::AUTHENTICATION_FAILURE);
                    }
                    text::push(&mut reply, key, "None");
                }
                (
                    "AuthMethod"
                    | "SendTargets"
                    | "TargetAlias"
                    | "TargetAddress"
                    | "TargetPortalGroupTag",
                    _,
                ) => {
                    return Err(status::INITIATOR_ERROR);
                }
                // Operational keys are not allowed during security negotiation (6.3).
                (key, 0) if is_operational(key) => return Err(status::INITIATOR_ERROR),
                (key, 1) if is_operational(key) => {
                    if let Some(answer) = self.operational(key, value) {
                        text::push(&mut reply, key, &answer);
                    }
                }
                _ => text::push(&mut reply, key, "NotUnderstood"),
            }
        }
        if first {
            text::push(
                &mut reply,
                "TargetPortalGroupTag",
                &PORTAL_GROUP.to_string(),
            );
        }
        // ImmediateData defaults to Yes and takes a statement to turn off (13.11). The answer to No is optional.
        if stage == 1 && finishing && !self.discovery && !self.login.seen.contains("ImmediateData")
        {
            text::push(&mut reply, "ImmediateData", "No");
            self.parameters.immediate_data = false;
        }
        Ok(reply)
    }

    /// The answer to one operational key of section 13, or `None` for a declaration that needs none.
    fn operational(&mut self, key: &str, value: &str) -> Option<String> {
        let number = |low: u64, high: u64| text::number(value).filter(|n| (low..=high).contains(n));
        let boolean = matches!(value, "Yes" | "No");
        let listed = |wanted: &str| value.split(',').any(|item| item == wanted);
        let irrelevant_in_discovery = matches!(
            key,
            "MaxConnections"
                | "InitialR2T"
                | "ImmediateData"
                | "FirstBurstLength"
                | "MaxBurstLength"
                | "MaxOutstandingR2T"
                | "DataPDUInOrder"
                | "DataSequenceInOrder"
                | "TaskReporting"
        );
        if self.discovery && irrelevant_in_discovery {
            return Some("Irrelevant".to_owned());
        }
        let answer: Option<String> = match key {
            "HeaderDigest" | "DataDigest" => listed("None").then(|| "None".into()),
            "TaskReporting" => listed("RFC3720").then(|| "RFC3720".into()),
            "MaxConnections" => number(1, 65535).map(|_| "1".into()),
            "MaxOutstandingR2T" => number(1, 65535).map(|_| "1".into()),
            "InitialR2T" | "DataPDUInOrder" | "DataSequenceInOrder" => {
                boolean.then(|| "Yes".into())
            }
            "ImmediateData" => {
                if boolean {
                    self.parameters.immediate_data = false;
                }
                boolean.then(|| "No".into())
            }
            "MaxRecvDataSegmentLength" => match number(512, 0x00ff_ffff) {
                Some(n) => {
                    self.parameters.max_send_data = n as u32;
                    return None;
                }
                None => None,
            },
            "MaxBurstLength" => number(512, 0x00ff_ffff).map(|n| {
                self.parameters.max_burst = (n as u32).min(MAX_BURST);
                self.parameters.max_burst.to_string()
            }),
            // No unsolicited data is accepted, so the key has nothing to limit.
            "FirstBurstLength" => number(512, 0x00ff_ffff).map(|_| "Irrelevant".into()),
            "DefaultTime2Wait" => number(0, 3600).map(|n| n.max(2).to_string()),
            "DefaultTime2Retain" => number(0, 3600).map(|_| "0".into()),
            "ErrorRecoveryLevel" => number(0, 2).map(|_| "0".into()),
            "iSCSIProtocolLevel" => number(1, u64::MAX).map(|_| "1".into()),
            // The obsoleted marker keys (13.25).
            _ => None,
        };
        Some(answer.unwrap_or_else(|| "Reject".to_owned()))
    }

    // Full Feature Phase.

    fn full_feature(
        &mut self,
        pdu: Pdu,
        device: &mut dyn Device,
        out: &mut Vec<u8>,
    ) -> Result<(), Error> {
        let code = pdu.opcode();
        if code != opcode::SCSI_COMMAND && !pdu.ahs.is_empty() {
            return Err(Error::Format(
                "additional header segment on a PDU that has none",
            ));
        }
        match code {
            opcode::DATA_OUT => self.data_out(&pdu, out),
            opcode::SNACK_REQUEST => self.reject(&pdu, reason::NOT_SUPPORTED, out),
            opcode::LOGIN_REQUEST => return Err(Error::Format("Login Request after login")),
            opcode::NOP_OUT
            | opcode::SCSI_COMMAND
            | opcode::TASK_REQUEST
            | opcode::TEXT_REQUEST
            | opcode::LOGOUT_REQUEST => {
                if pdu.immediate() {
                    self.execute(&pdu, device, out)?;
                } else {
                    if pdu.itt() == RESERVED_TAG {
                        return Err(Error::Format("non-immediate request without a task tag"));
                    }
                    let cmd_sn = pdu.u32_at(24);
                    // Outside the window: silently ignored, as are duplicates (4.2.2.1).
                    if cmd_sn.wrapping_sub(self.exp_cmd_sn) < COMMAND_WINDOW {
                        self.held.entry(cmd_sn).or_insert(Some(pdu));
                    }
                }
                self.deliver(device, out)?;
            }
            _ => self.reject(&pdu, reason::NOT_SUPPORTED, out),
        }
        Ok(())
    }

    /// Execute the held commands that are next in CmdSN order.
    fn deliver(&mut self, device: &mut dyn Device, out: &mut Vec<u8>) -> Result<(), Error> {
        while !self.is_closed() && out.len() < REPLY_BUDGET {
            let Some(entry) = self.held.remove(&self.exp_cmd_sn) else {
                break;
            };
            self.exp_cmd_sn = self.exp_cmd_sn.wrapping_add(1);
            if let Some(pdu) = entry {
                self.execute(&pdu, device, out)?;
            }
        }
        Ok(())
    }

    fn execute(
        &mut self,
        pdu: &Pdu,
        device: &mut dyn Device,
        out: &mut Vec<u8>,
    ) -> Result<(), Error> {
        let code = pdu.opcode();
        if code != opcode::NOP_OUT && pdu.itt() == RESERVED_TAG {
            return Err(Error::Format("reserved Initiator Task Tag"));
        }
        // A discovery session takes only Text and Logout (13.21).
        if self.discovery && !matches!(code, opcode::TEXT_REQUEST | opcode::LOGOUT_REQUEST) {
            self.reject_command(pdu, reason::PROTOCOL_ERROR, out);
            return Ok(());
        }
        match code {
            opcode::NOP_OUT => self.nop(pdu, out),
            opcode::SCSI_COMMAND => self.scsi_command(pdu, device, out),
            opcode::TASK_REQUEST => self.task_management(pdu, out),
            opcode::TEXT_REQUEST => self.text_request(pdu, out),
            _ => self.logout(pdu, out),
        }
    }

    fn put_status_numbers(&mut self, pdu: &mut Pdu) {
        pdu.put_u32(24, self.stat_sn);
        self.put_command_numbers(pdu);
        self.stat_sn = self.stat_sn.wrapping_add(1);
    }

    fn put_command_numbers(&self, pdu: &mut Pdu) {
        pdu.put_u32(28, self.exp_cmd_sn);
        pdu.put_u32(32, self.exp_cmd_sn.wrapping_add(COMMAND_WINDOW - 1));
    }

    fn reject(&mut self, bad: &Pdu, why: u8, out: &mut Vec<u8>) {
        let mut pdu = Pdu::new(opcode::REJECT, FINAL);
        pdu.bhs[2] = why;
        pdu.put_u32(16, RESERVED_TAG);
        self.put_status_numbers(&mut pdu);
        // The header of the bad PDU, cut to the smallest MaxRecvDataSegmentLength an initiator may declare.
        let mut header = bad.bhs.to_vec();
        header.extend_from_slice(&bad.ahs);
        header.truncate(512);
        encode_segments(&pdu.bhs, &[], &header, out);
        self.events.push(ConnectionEvent::Rejected { reason: why });
    }

    /// Reject a request that carries a CmdSN. A rejected non-immediate command is not counted as received (7.3).
    fn reject_command(&mut self, bad: &Pdu, why: u8, out: &mut Vec<u8>) {
        if !bad.immediate() {
            self.exp_cmd_sn = self.exp_cmd_sn.wrapping_sub(1);
        }
        self.reject(bad, why, out);
    }

    fn nop(&mut self, pdu: &Pdu, out: &mut Vec<u8>) -> Result<(), Error> {
        if pdu.itt() == RESERVED_TAG && !pdu.immediate() {
            return Err(Error::Format(
                "NOP-Out without a task tag must be immediate",
            ));
        }
        // This target sends no ping, so no Target Transfer Tag can be answered.
        if pdu.u32_at(20) != RESERVED_TAG {
            self.reject_command(pdu, reason::INVALID_FIELD, out);
        } else if pdu.itt() != RESERVED_TAG {
            let mut reply = Pdu::new(opcode::NOP_IN, FINAL);
            reply.put_u32(16, pdu.itt());
            reply.put_u32(20, RESERVED_TAG);
            self.put_status_numbers(&mut reply);
            let length = pdu.data.len().min(self.parameters.max_send_data as usize);
            encode_segments(&reply.bhs, &[], &pdu.data[..length], out);
        }
        Ok(())
    }

    fn scsi_command(
        &mut self,
        pdu: &Pdu,
        device: &mut dyn Device,
        out: &mut Vec<u8>,
    ) -> Result<(), Error> {
        let flags = pdu.flags();
        let (last, read, write) = (flags & FINAL != 0, flags & 0x40 != 0, flags & 0x20 != 0);
        let expected = pdu.u32_at(20);
        if !last && !write {
            return Err(Error::Format("SCSI Command with neither F nor W"));
        }
        if flags & 7 > 4 {
            return Err(Error::Format("reserved task attribute"));
        }
        if expected != 0 && !read && !write {
            return Err(Error::Format("data expected in no direction"));
        }
        if !write && !pdu.data.is_empty() {
            return Err(Error::Format("data on a command that writes none"));
        }
        let (extended, read_length) = additional_headers(&pdu.ahs)?;
        let mut cdb = pdu.bhs[32..BHS_LEN].to_vec();
        cdb.extend_from_slice(extended);
        let itt = pdu.itt();
        if self.refused.iter().any(|task| task.itt == itt) {
            self.reject_command(pdu, reason::TASK_IN_PROGRESS, out);
            return Ok(());
        }
        let lun = pdu.array(8);

        // No data is ever solicited or accepted: a command that would send some ends here, without reaching the device.
        if write && (read || expected != 0 || !pdu.data.is_empty() || !last) {
            let unsolicited = !last || (!pdu.data.is_empty() && !self.parameters.immediate_data);
            let task = Refused {
                itt,
                cmd_sn: pdu.u32_at(24),
                lun,
                cdb,
                write_length: expected,
                read_length: if read { read_length.unwrap_or(0) } else { 0 },
                sense: if unsolicited {
                    UNEXPECTED_UNSOLICITED_DATA
                } else {
                    DATA_PROTECT_WRITE_PROTECTED
                },
            };
            if last {
                self.finish_refused(task, out);
            } else if self.refused.len() < MAX_PENDING {
                // The response waits for the end of the unsolicited data (11.4.2).
                self.refused.push(task);
            } else {
                return Err(Error::Format("too many commands with unsolicited data"));
            }
            return Ok(());
        }

        let response = device.execute(&Command { lun, cdb: &cdb });
        let wanted = if read { expected as usize } else { 0 };
        let sent = &response.data[..response.data.len().min(wanted)];
        let data_pdus = self.data_in(itt, sent, out);

        let mut reply = Pdu::new(opcode::SCSI_RESPONSE, FINAL);
        reply.bhs[3] = response.status;
        reply.put_u32(16, itt);
        reply.put_u32(36, data_pdus);
        let presented = u32::try_from(response.data.len()).unwrap_or(u32::MAX);
        let length = if read { expected } else { 0 };
        if presented > length {
            reply.bhs[1] |= 0x04;
            reply.put_u32(44, presented - length);
        } else if presented < length {
            reply.bhs[1] |= 0x02;
            reply.put_u32(44, length - presented);
        }
        // CHECK CONDITION must carry sense data (11.4.7).
        let sense = match response.status {
            CHECK_CONDITION if response.sense.is_empty() => sense_data((0x04, 0, 0)),
            GOOD => Vec::new(),
            _ => response.sense,
        };
        self.scsi_response(reply, &sense, out);
        self.events.push(ConnectionEvent::Command {
            lun,
            cdb,
            status: response.status,
        });
        Ok(())
    }

    /// Send read data as Data-In sequences and return how many PDUs that took.
    fn data_in(&mut self, itt: u32, data: &[u8], out: &mut Vec<u8>) -> u32 {
        // Non-final data segments are whole words (11.7.7).
        let segment = self.parameters.max_send_data as usize & !3;
        let burst = self.parameters.max_burst as usize;
        let mut offset = 0;
        let mut burst_left = burst;
        let mut data_sn = 0;
        while offset < data.len() {
            let length = segment.min(burst_left).min(data.len() - offset);
            burst_left -= length;
            let end = offset + length;
            // A burst that is not a whole number of words leaves fewer than four bytes, which close the sequence.
            let last = end == data.len() || burst_left == 0;
            let mut pdu = Pdu::new(opcode::DATA_IN, if last { FINAL } else { 0 });
            pdu.put_u32(16, itt);
            pdu.put_u32(20, RESERVED_TAG);
            self.put_command_numbers(&mut pdu);
            pdu.put_u32(36, data_sn);
            pdu.put_u32(40, offset as u32);
            encode_segments(&pdu.bhs, &[], &data[offset..end], out);
            if last {
                burst_left = burst;
            }
            offset = end;
            data_sn += 1;
        }
        data_sn
    }

    fn scsi_response(&mut self, mut reply: Pdu, sense: &[u8], out: &mut Vec<u8>) {
        self.put_status_numbers(&mut reply);
        let mut data = Vec::new();
        if !sense.is_empty() {
            let length = sense
                .len()
                .min(self.parameters.max_send_data as usize - 2)
                .min(usize::from(u16::MAX));
            data.extend_from_slice(&(length as u16).to_be_bytes());
            data.extend_from_slice(&sense[..length]);
        }
        encode_segments(&reply.bhs, &[], &data, out);
    }

    fn finish_refused(&mut self, task: Refused, out: &mut Vec<u8>) {
        let mut reply = Pdu::new(opcode::SCSI_RESPONSE, FINAL);
        reply.bhs[3] = CHECK_CONDITION;
        reply.put_u32(16, task.itt);
        if task.write_length != 0 {
            reply.bhs[1] |= 0x02;
            reply.put_u32(44, task.write_length);
        }
        if task.read_length != 0 {
            reply.bhs[1] |= 0x08;
            reply.put_u32(40, task.read_length);
        }
        self.scsi_response(reply, &sense_data(task.sense), out);
        self.events.push(ConnectionEvent::Command {
            lun: task.lun,
            cdb: task.cdb,
            status: CHECK_CONDITION,
        });
    }

    fn data_out(&mut self, pdu: &Pdu, out: &mut Vec<u8>) {
        match self.refused.iter().position(|task| task.itt == pdu.itt()) {
            // The data is discarded; the last PDU releases the response.
            Some(index) if pdu.u32_at(20) == RESERVED_TAG => {
                if pdu.flags() & FINAL != 0 {
                    let task = self.refused.remove(index);
                    self.finish_refused(task, out);
                }
            }
            _ => self.reject(pdu, reason::INVALID_FIELD, out),
        }
    }

    /// Task management (11.5, 11.6). Device commands complete at once, so the only tasks left to abort are refused
    /// writes waiting for their data and commands held for ordering.
    fn task_management(&mut self, pdu: &Pdu, out: &mut Vec<u8>) -> Result<(), Error> {
        if !pdu.data.is_empty() {
            return Err(Error::Format("data on a task management request"));
        }
        let lun: [u8; 8] = pdu.array(8);
        let referenced = pdu.u32_at(20);
        let cmd_sn = pdu.u32_at(24);
        let ref_cmd_sn = pdu.u32_at(32);
        let response = match pdu.flags() & 0x7f {
            // ABORT TASK.
            1 => {
                if let Some(index) = self.refused.iter().position(|task| task.itt == referenced) {
                    self.refused.remove(index);
                    0
                } else if let Some(entry) = self
                    .held
                    .values_mut()
                    .find(|entry| entry.as_ref().is_some_and(|p| p.itt() == referenced))
                {
                    *entry = None;
                    0
                } else if ref_cmd_sn.wrapping_sub(self.exp_cmd_sn) < COMMAND_WINDOW
                    && is_before(ref_cmd_sn, cmd_sn)
                {
                    // Not here yet: count its CmdSN as received.
                    self.held.insert(ref_cmd_sn, None);
                    0
                } else {
                    1
                }
            }
            // ABORT TASK SET and CLEAR TASK SET act on the logical unit, LOGICAL UNIT RESET too.
            2 | 4 | 5 => {
                let any_order = pdu.flags() & 0x7f == 5;
                self.refused.retain(|task| {
                    task.lun != lun || !(any_order || is_before(task.cmd_sn, cmd_sn))
                });
                for (&held_sn, entry) in &mut self.held {
                    let affected = entry.as_ref().is_some_and(|p| {
                        p.opcode() == opcode::SCSI_COMMAND && p.array::<8>(8) == lun
                    });
                    if affected && (any_order || is_before(held_sn, cmd_sn)) {
                        *entry = None;
                    }
                }
                0
            }
            // TASK REASSIGN needs a recovery level this target does not have.
            8 => 4,
            // CLEAR ACA, the optional target resets and the functions of RFC 7144.
            3 | 6 | 7 | 9..=12 => 5,
            _ => 255,
        };
        let mut reply = Pdu::new(opcode::TASK_RESPONSE, FINAL);
        reply.bhs[2] = response;
        reply.put_u32(16, pdu.itt());
        self.put_status_numbers(&mut reply);
        reply.encode_into(out);
        Ok(())
    }

    /// Text Request (11.10, 11.11) and SendTargets (Appendix C).
    fn text_request(&mut self, pdu: &Pdu, out: &mut Vec<u8>) -> Result<(), Error> {
        let flags = pdu.flags();
        let (last, more) = (flags & FINAL != 0, flags & 0x40 != 0);
        if last && more {
            return Err(Error::Format("Text Request with both F and C"));
        }
        let tag = pdu.u32_at(20);
        let mut exchange = match self.exchange.take() {
            _ if tag == RESERVED_TAG => Exchange {
                itt: pdu.itt(),
                text: Vec::new(),
                seen: HashSet::new(),
            },
            Some(exchange) if tag == TEXT_TAG && exchange.itt == pdu.itt() => exchange,
            other => {
                self.exchange = other;
                self.reject_command(pdu, reason::INVALID_FIELD, out);
                return Ok(());
            }
        };
        if exchange.text.len() + pdu.data.len() > MAX_TEXT {
            self.reject_command(pdu, reason::LONG_OPERATION, out);
            return Ok(());
        }
        exchange.text.extend_from_slice(&pdu.data);
        let mut reply = Vec::new();
        if !more {
            let data = std::mem::take(&mut exchange.text);
            let Ok(pairs) = text::parse(&data) else {
                self.reject_command(pdu, reason::PROTOCOL_ERROR, out);
                return Ok(());
            };
            if exchange.seen.len() + pairs.len() > MAX_EXCHANGE_KEYS {
                self.reject_command(pdu, reason::LONG_OPERATION, out);
                return Ok(());
            }
            let mut max_send_data = self.parameters.max_send_data;
            for (key, value) in pairs {
                if !exchange.seen.insert(key.to_owned())
                    || matches!(value, "Reject" | "Irrelevant" | "NotUnderstood")
                {
                    self.reject_command(pdu, reason::PROTOCOL_ERROR, out);
                    return Ok(());
                }
                match key {
                    "SendTargets" => self.send_targets(value, &mut reply),
                    "MaxRecvDataSegmentLength" => {
                        match text::number(value).filter(|n| (512..=0x00ff_ffff).contains(n)) {
                            Some(n) => max_send_data = n as u32,
                            None => text::push(&mut reply, key, "Reject"),
                        }
                    }
                    "InitiatorAlias" | "X#NodeArchitecture" => {}
                    "AuthMethod"
                    | "InitiatorName"
                    | "SessionType"
                    | "TargetName"
                    | "TargetAlias"
                    | "TargetAddress"
                    | "TargetPortalGroupTag" => {
                        text::push(&mut reply, key, "Reject");
                    }
                    // Every other key of section 13 is for the Login Phase only.
                    key if is_operational(key) => text::push(&mut reply, key, "Reject"),
                    key => text::push(&mut reply, key, "NotUnderstood"),
                }
            }
            self.parameters.max_send_data = max_send_data;
        }
        if reply.len() > self.parameters.max_send_data as usize {
            self.reject_command(pdu, reason::LONG_OPERATION, out);
            return Ok(());
        }
        let mut response = Pdu::new(opcode::TEXT_RESPONSE, if last { FINAL } else { 0 });
        response.put_u32(16, pdu.itt());
        response.put_u32(20, if last { RESERVED_TAG } else { TEXT_TAG });
        self.put_status_numbers(&mut response);
        encode_segments(&response.bhs, &[], &reply, out);
        if !last {
            self.exchange = Some(exchange);
        }
        Ok(())
    }

    fn send_targets(&self, value: &str, reply: &mut Vec<u8>) {
        let name = self.config.target_name.as_str();
        let report = match value {
            // All is for discovery sessions only, the empty value for operational sessions.
            "All" if self.discovery => true,
            "" if !self.discovery => true,
            "All" | "" => {
                text::push(reply, "SendTargets", "Reject");
                return;
            }
            // A named target: on an operational session only the one logged in to, which is the only one there is.
            other => other == name,
        };
        if report {
            text::push(reply, "TargetName", name);
            text::push(
                reply,
                "TargetAddress",
                &format!("{},{PORTAL_GROUP}", self.portal_address),
            );
        }
    }

    /// Logout (11.14, 11.15).
    fn logout(&mut self, pdu: &Pdu, out: &mut Vec<u8>) -> Result<(), Error> {
        if !pdu.data.is_empty() {
            return Err(Error::Format("data on a Logout Request"));
        }
        let why = pdu.flags() & 0x7f;
        if self.discovery && why != 0 {
            self.reject_command(pdu, reason::PROTOCOL_ERROR, out);
            return Ok(());
        }
        let response = match why {
            0 => 0,
            1 if pdu.u16_at(20) == self.login.cid => 0,
            // CID not found.
            1 => 1,
            // Connection recovery is not supported at ErrorRecoveryLevel 0.
            2 => 2,
            _ => {
                self.reject_command(pdu, reason::INVALID_FIELD, out);
                return Ok(());
            }
        };
        let mut reply = Pdu::new(opcode::LOGOUT_RESPONSE, FINAL);
        reply.bhs[2] = response;
        reply.put_u32(16, pdu.itt());
        self.put_status_numbers(&mut reply);
        reply.encode_into(out);
        if response == 0 {
            self.held.clear();
            self.refused.clear();
            self.phase = Phase::Closed;
        }
        Ok(())
    }
}

/// The keys of section 13 that are negotiated or declared as operational parameters.
fn is_operational(key: &str) -> bool {
    matches!(
        key,
        "HeaderDigest"
            | "DataDigest"
            | "MaxConnections"
            | "InitialR2T"
            | "ImmediateData"
            | "MaxRecvDataSegmentLength"
            | "MaxBurstLength"
            | "FirstBurstLength"
            | "DefaultTime2Wait"
            | "DefaultTime2Retain"
            | "MaxOutstandingR2T"
            | "DataPDUInOrder"
            | "DataSequenceInOrder"
            | "ErrorRecoveryLevel"
            | "TaskReporting"
            | "iSCSIProtocolLevel"
            | "IFMarker"
            | "OFMarker"
            | "IFMarkInt"
            | "OFMarkInt"
    )
}

/// The Extended CDB bytes and the bidirectional read length of a command's AHS (11.2.2).
fn additional_headers(mut ahs: &[u8]) -> Result<(&[u8], Option<u32>), Error> {
    const BAD: Error = Error::Format("additional header segment");
    let mut extended: &[u8] = &[];
    let mut read_length = None;
    while let [high, low, kind, ..] = *ahs {
        let length = usize::from(u16::from_be_bytes([high, low]));
        let segment = ahs.get(3..3 + length).ok_or(BAD)?;
        match kind & 0x3f {
            // One reserved byte, then the CDB beyond 16 bytes.
            1 if length >= 2 && extended.is_empty() => extended = &segment[1..],
            2 if length == 5 && read_length.is_none() => {
                read_length = Some(u32::from_be_bytes([
                    segment[1], segment[2], segment[3], segment[4],
                ]));
            }
            _ => return Err(BAD),
        }
        ahs = ahs.get((3 + length).next_multiple_of(4)..).ok_or(BAD)?;
    }
    if ahs.is_empty() {
        Ok((extended, read_length))
    } else {
        Err(BAD)
    }
}

/// Fixed-format sense data. The layout is SPC's, which was not read; see `docs/sources.md`.
fn sense_data((key, code, qualifier): (u8, u8, u8)) -> Vec<u8> {
    let mut sense = vec![0; 18];
    sense[0] = 0x70;
    sense[2] = key;
    sense[7] = 10;
    sense[12] = code;
    sense[13] = qualifier;
    sense
}

/// Serial number comparison with SERIAL_BITS = 32 (RFC 1982): `a` comes before `b`.
fn is_before(a: u32, b: u32) -> bool {
    a != b && b.wrapping_sub(a) < 1 << 31
}

/// A non-zero Target Session Identifying Handle.
fn next_tsih() -> u16 {
    static NEXT: AtomicU16 = AtomicU16::new(1);
    loop {
        let tsih = NEXT.fetch_add(1, Ordering::Relaxed);
        if tsih != 0 {
            return tsih;
        }
    }
}
