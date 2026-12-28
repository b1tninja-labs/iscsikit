//! Request builders and a tiny device for the state machine tests.
#![allow(dead_code)]

use iscsikit::pdu::{Assembler, Pdu, RESERVED_TAG};
use iscsikit::target::{Connection, TargetConfig};
use iscsikit::text;
use scsikit::device::{CHECK_CONDITION, Command, Device, GOOD, Response};

pub const TARGET: &str = "iqn.2026-12.example:disk";
pub const PORTAL: &str = "127.0.0.1:3260";

/// CDB byte 0: `0x28` returns as many bytes as bytes 1 to 4 say, `0x03` fails with sense, anything else succeeds.
#[derive(Default)]
pub struct Tiny {
    pub seen: Vec<Vec<u8>>,
}

impl Device for Tiny {
    fn execute(&mut self, command: &Command<'_>) -> Response {
        self.seen.push(command.cdb.to_vec());
        match command.cdb[0] {
            0x28 => {
                let length = u32::from_be_bytes(command.cdb[1..5].try_into().unwrap()) as usize;
                Response {
                    status: GOOD,
                    data: (0..length).map(|i| i as u8).collect(),
                    sense: Vec::new(),
                }
            }
            0x03 => Response {
                status: CHECK_CONDITION,
                data: Vec::new(),
                sense: vec![0x70, 0, 5],
            },
            _ => Response::default(),
        }
    }
}

pub fn connection(allow_no_auth: bool) -> Connection {
    Connection::new(
        TargetConfig {
            target_name: TARGET.to_owned(),
            allow_no_auth,
        },
        PORTAL.to_owned(),
    )
}

pub fn keys(pairs: &[(&str, &str)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (key, value) in pairs {
        text::push(&mut out, key, value);
    }
    out
}

/// A Login Request with CmdSN 100. `flags` holds T, C, CSG and NSG.
pub fn login(flags: u8, pairs: &[(&str, &str)]) -> Vec<u8> {
    let mut pdu = Pdu::new(0x43, flags);
    pdu.bhs[8..14].copy_from_slice(&[0x80, 0, 0, 0, 0, 1]);
    pdu.put_u32(16, 1);
    pdu.put_u32(24, 100);
    pdu.data = keys(pairs);
    pdu.encode()
}

/// Security stage to full feature through the operational stage, as a normal session.
pub fn normal_login(connection: &mut Connection, operational: &[(&str, &str)]) -> Vec<Pdu> {
    let mut wire = login(
        0x81,
        &[
            ("InitiatorName", "iqn.2026-12.example:host"),
            ("TargetName", TARGET),
            ("AuthMethod", "None"),
        ],
    );
    wire.extend(login(0x87, operational));
    let replies = exchange(connection, &wire);
    assert!(connection.is_logged_in(), "{replies:?}");
    replies
}

/// Send bytes and decode what comes back.
pub fn exchange(connection: &mut Connection, wire: &[u8]) -> Vec<Pdu> {
    decode(&connection.receive(wire, &mut Tiny::default()).unwrap())
}

pub fn decode(mut bytes: &[u8]) -> Vec<Pdu> {
    let mut assembler = Assembler::new(1 << 24);
    let mut pdus = Vec::new();
    while !bytes.is_empty() {
        pdus.push(assembler.next(&mut bytes).unwrap().expect("a whole PDU"));
    }
    pdus
}

/// A request in the Full Feature Phase: opcode byte (with the I bit), flags, task tag and CmdSN.
pub fn request(opcode: u8, flags: u8, itt: u32, cmd_sn: u32) -> Pdu {
    let mut pdu = Pdu::new(opcode, flags);
    pdu.put_u32(16, itt);
    pdu.put_u32(20, RESERVED_TAG);
    pdu.put_u32(24, cmd_sn);
    pdu
}

/// A SCSI Command; `flags` holds F, R and W.
pub fn command(flags: u8, itt: u32, cmd_sn: u32, expected: u32, cdb: &[u8]) -> Pdu {
    let mut pdu = request(0x01, flags, itt, cmd_sn);
    pdu.put_u32(20, expected);
    pdu.bhs[32..32 + cdb.len()].copy_from_slice(cdb);
    pdu
}

pub fn read_cdb(length: u32) -> [u8; 5] {
    let [a, b, c, d] = length.to_be_bytes();
    [0x28, a, b, c, d]
}

pub fn pairs(data: &[u8]) -> Vec<(String, String)> {
    text::parse(data)
        .unwrap()
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}
