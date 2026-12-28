//! Truncated, mutated and random input must never panic, and held input stays bounded by the assembler.

mod common;

use common::*;
use iscsikit::pdu::Pdu;

/// A session that reaches every handler.
fn session() -> Vec<Vec<u8>> {
    let name = ("InitiatorName", "iqn.2026-12.example:host");
    let mut pdus = vec![
        login(
            0x81,
            &[name, ("TargetName", TARGET), ("AuthMethod", "CHAP,None")],
        ),
        login(
            0x87,
            &[
                ("MaxRecvDataSegmentLength", "512"),
                ("MaxBurstLength", "1024"),
                ("X-a", "1"),
            ],
        ),
    ];
    let mut read = command(0xc0, 1, 100, 2000, &read_cdb(3000));
    read.ahs = vec![0, 2, 1, 0, 9, 0, 0, 0];
    let mut write = command(0x20, 2, 101, 512, &[0x2a]);
    write.data = vec![0; 16];
    let mut data = Pdu::new(0x05, 0x80);
    data.put_u32(16, 2);
    data.put_u32(20, u32::MAX);
    let mut ping = request(0x40, 0x80, 3, 102);
    ping.data = vec![1; 33];
    let mut abort = request(0x42, 0x81, 4, 104);
    abort.put_u32(32, 103);
    let mut text = request(0x04, 0x80, 5, 102);
    text.data = keys(&[("SendTargets", ""), ("MaxRecvDataSegmentLength", "4096")]);
    pdus.extend([read, write, data, ping, abort, text].map(|pdu| pdu.encode()));
    pdus.push(command(0x80, 6, 104, 0, &[0x03]).encode());
    pdus.push(request(0x06, 0x80, 7, 105).encode());
    pdus
}

fn run(wire: &[u8], step: usize) {
    let mut target = connection(true);
    let mut device = Tiny::default();
    let mut produced = 0;
    for chunk in wire.chunks(step.max(1)) {
        match target.receive(chunk, &mut device) {
            Ok(out) => produced += out.len(),
            Err(_) => assert!(target.is_closed()),
        }
    }
    // A Tiny read is the only large answer, and a mutated length is cut by the expected length.
    assert!(produced < 1 << 26);
}

/// Mutations can ask the tiny device for gigabytes; keep its length field as it was.
fn keeps_read_small(wire: &[u8]) -> bool {
    wire.len() < 48 || wire[0] & 0x3f != 0x01 || wire[32] != 0x28 || wire[33..35] == [0, 0]
}

#[test]
fn the_unmutated_session_runs_to_logout() {
    let mut target = connection(true);
    let out = target
        .receive(&session().concat(), &mut Tiny::default())
        .unwrap();
    assert!(target.is_closed());
    assert_eq!(decode(&out).last().unwrap().opcode(), 0x26);
}

#[test]
fn every_truncation() {
    let wire = session().concat();
    for length in 0..=wire.len() {
        run(&wire[..length], 48);
        run(&wire[..length], usize::MAX);
    }
}

#[test]
fn every_byte_mutated() {
    let pdus = session();
    for (index, pdu) in pdus.iter().enumerate() {
        for offset in 0..pdu.len() {
            for value in [
                0x00,
                0x01,
                0x04,
                0x20,
                0x40,
                0x7f,
                0x80,
                0xff,
                pdu[offset] ^ 0x01,
            ] {
                let mut changed = pdu.clone();
                changed[offset] = value;
                if !keeps_read_small(&changed) {
                    continue;
                }
                let mut wire = pdus[..index].concat();
                wire.extend(changed);
                wire.extend(pdus[index + 1..].concat());
                run(&wire, usize::MAX);
            }
        }
    }
}

#[test]
fn random_noise_after_login() {
    let prefix = session()[..2].concat();
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..4000 {
        let mut wire = prefix.clone();
        for _ in 0..1 + next() % 4 {
            let mut pdu = Pdu::new(0, 0);
            pdu.bhs.iter_mut().for_each(|b| *b = next() as u8);
            pdu.data = (0..next() % 64)
                .map(|_| if next() % 3 == 0 { b'=' } else { next() as u8 })
                .collect();
            // Keep the CmdSN near the window and the read length small.
            pdu.put_u32(24, 100 + (next() % 8) as u32);
            if pdu.bhs[32] == 0x28 {
                pdu.bhs[32] = 0;
            }
            wire.extend(pdu.encode());
        }
        run(&wire, 1 + (next() % 200) as usize);
    }
}
