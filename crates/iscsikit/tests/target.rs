mod common;

use common::*;
use iscsikit::pdu::{Pdu, RESERVED_TAG};
use iscsikit::target::{ConnectionEvent, Error};

fn value<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

#[test]
fn login_answers_every_operational_key() {
    let offered = [
        ("HeaderDigest", "CRC32C,None"),
        ("DataDigest", "CRC32C"),
        ("MaxConnections", "8"),
        ("InitialR2T", "No"),
        ("ImmediateData", "Yes"),
        ("MaxRecvDataSegmentLength", "65536"),
        ("MaxBurstLength", "16776192"),
        ("FirstBurstLength", "65536"),
        ("DefaultTime2Wait", "0"),
        ("DefaultTime2Retain", "20"),
        ("MaxOutstandingR2T", "16"),
        ("DataPDUInOrder", "No"),
        ("DataSequenceInOrder", "Yes"),
        ("ErrorRecoveryLevel", "2"),
        ("IFMarker", "No"),
        ("OFMarker", "Yes"),
        ("IFMarkInt", "2048~4096"),
        ("OFMarkInt", "1"),
        ("TaskReporting", "FastAbort,RFC3720"),
        ("iSCSIProtocolLevel", "2"),
        ("X-com.example.thing", "1"),
    ];
    let mut target = connection(true);
    let replies = normal_login(&mut target, &offered);
    let security = pairs(&replies[0].data);
    assert_eq!(value(&security, "AuthMethod"), Some("None"));
    assert_eq!(value(&security, "TargetPortalGroupTag"), Some("1"));
    assert_eq!(replies[0].flags(), 0x81);
    assert_eq!(replies[0].u16_at(14), 0);

    let last = &replies[1];
    assert_eq!(last.flags(), 0x87);
    assert_ne!(last.u16_at(14), 0);
    assert_eq!(last.u16_at(36), 0);
    assert_eq!(last.u32_at(28), 100);
    assert_eq!(last.u32_at(32), 131);
    assert_eq!(last.u32_at(24), replies[0].u32_at(24) + 1);
    let answers = pairs(&last.data);
    for (key, answer) in [
        ("HeaderDigest", Some("None")),
        ("DataDigest", Some("Reject")),
        ("MaxConnections", Some("1")),
        ("InitialR2T", Some("Yes")),
        ("ImmediateData", Some("No")),
        ("MaxRecvDataSegmentLength", None),
        ("MaxBurstLength", Some("262144")),
        ("FirstBurstLength", Some("Irrelevant")),
        ("DefaultTime2Wait", Some("2")),
        ("DefaultTime2Retain", Some("0")),
        ("MaxOutstandingR2T", Some("1")),
        ("DataPDUInOrder", Some("Yes")),
        ("DataSequenceInOrder", Some("Yes")),
        ("ErrorRecoveryLevel", Some("0")),
        ("IFMarker", Some("Reject")),
        ("OFMarker", Some("Reject")),
        ("IFMarkInt", Some("Reject")),
        ("OFMarkInt", Some("Reject")),
        ("TaskReporting", Some("RFC3720")),
        ("iSCSIProtocolLevel", Some("1")),
        ("X-com.example.thing", Some("NotUnderstood")),
    ] {
        assert_eq!(value(&answers, key), answer, "{key}");
    }
}

#[test]
fn immediate_data_is_turned_off_when_the_initiator_does_not_mention_it() {
    let replies = normal_login(&mut connection(true), &[]);
    assert_eq!(value(&pairs(&replies[1].data), "ImmediateData"), Some("No"));
}

#[test]
fn refused_logins_carry_their_status() {
    let name = ("InitiatorName", "iqn.2026-12.example:host");
    let target = ("TargetName", TARGET);
    let cases: &[(bool, Vec<u8>, u16)] = &[
        (
            false,
            login(0x81, &[name, target, ("AuthMethod", "None")]),
            0x0201,
        ),
        (false, login(0x87, &[name, target]), 0x0201),
        (
            true,
            login(0x81, &[name, target, ("AuthMethod", "CHAP")]),
            0x0201,
        ),
        (true, login(0x81, &[target]), 0x0207),
        (true, login(0x81, &[name]), 0x0207),
        (
            true,
            login(0x81, &[name, ("TargetName", "iqn.2026-12.example:other")]),
            0x0203,
        ),
        (
            true,
            login(0x81, &[name, target, ("SessionType", "Other")]),
            0x0209,
        ),
        (true, login(0x81, &[name, target, name]), 0x0200),
        (
            true,
            login(0x81, &[name, target, ("MaxConnections", "1")]),
            0x0200,
        ),
        (true, login(0xc1, &[name, target]), 0x0200),
    ];
    for (index, (open, wire, status)) in cases.iter().enumerate() {
        let mut target = connection(*open);
        let replies = exchange(&mut target, wire);
        assert_eq!(
            (replies.len(), replies[0].opcode(), replies[0].u16_at(36)),
            (1, 0x23, *status),
            "case {index}"
        );
        assert_eq!(replies[0].flags(), 0, "case {index}");
        assert!(target.is_closed());
        let [class, detail] = status.to_be_bytes();
        assert_eq!(
            target.events(),
            [ConnectionEvent::LoginRefused { class, detail }]
        );
    }
}

#[test]
fn nothing_but_login_before_login() {
    let mut target = connection(true);
    let result = target.receive(&command(0x80, 1, 1, 0, &[0]).encode(), &mut Tiny::default());
    assert!(matches!(result, Err(Error::Format(_))));
    assert!(target.is_closed());

    let mut target = connection(true);
    let mut wire = login(
        0x00,
        &[
            ("InitiatorName", "iqn.2026-12.example:host"),
            ("TargetName", TARGET),
        ],
    );
    wire.extend(command(0x80, 2, 100, 0, &[0]).encode());
    let replies = exchange(&mut target, &wire);
    assert_eq!(replies[1].u16_at(36), 0x020b);
    assert!(target.is_closed());
}

#[test]
fn continued_login_text() {
    let mut target = connection(true);
    let all = keys(&[
        ("InitiatorName", "iqn.2026-12.example:host"),
        ("TargetName", TARGET),
    ]);
    let (head, tail) = all.split_at(9);
    let mut first = Pdu::new(0x43, 0x40);
    first.data = head.to_vec();
    let mut second = Pdu::new(0x43, 0x81);
    second.data = tail.to_vec();
    let replies = exchange(&mut target, &first.encode());
    assert_eq!((replies[0].flags(), replies[0].data.len()), (0, 0));
    let replies = exchange(&mut target, &second.encode());
    assert_eq!(replies[0].u16_at(36), 0);
    assert_eq!(
        value(&pairs(&replies[0].data), "TargetPortalGroupTag"),
        Some("1")
    );
}

#[test]
fn read_is_split_by_segment_and_burst_length() {
    let mut target = connection(true);
    normal_login(
        &mut target,
        &[
            ("MaxRecvDataSegmentLength", "1024"),
            ("MaxBurstLength", "2048"),
        ],
    );
    let replies = exchange(
        &mut target,
        &command(0xc0, 5, 100, 5000, &read_cdb(5000)).encode(),
    );
    let (response, data) = replies.split_last().unwrap();
    assert_eq!(
        data.iter().map(|p| p.data.len()).collect::<Vec<_>>(),
        [1024, 1024, 1024, 1024, 904]
    );
    assert_eq!(
        data.iter().map(Pdu::flags).collect::<Vec<_>>(),
        [0, 0x80, 0, 0x80, 0x80]
    );
    assert_eq!(
        data.iter().map(|p| p.u32_at(36)).collect::<Vec<_>>(),
        [0, 1, 2, 3, 4]
    );
    assert_eq!(
        data.iter().map(|p| p.u32_at(40)).collect::<Vec<_>>(),
        [0, 1024, 2048, 3072, 4096]
    );
    assert!(
        data.iter()
            .all(|p| p.opcode() == 0x25 && p.itt() == 5 && p.u32_at(20) == RESERVED_TAG)
    );
    assert_eq!(
        data.iter().flat_map(|p| p.data.clone()).collect::<Vec<_>>(),
        (0..5000).map(|i| i as u8).collect::<Vec<_>>()
    );
    assert_eq!(
        (
            response.opcode(),
            response.flags(),
            response.bhs[2],
            response.bhs[3]
        ),
        (0x21, 0x80, 0, 0)
    );
    assert_eq!(
        (
            response.u32_at(36),
            response.u32_at(44),
            response.u32_at(28)
        ),
        (5, 0, 101)
    );
}

#[test]
fn residuals_and_sense() {
    let mut target = connection(true);
    normal_login(&mut target, &[]);
    let overflow = exchange(
        &mut target,
        &command(0xc0, 1, 100, 100, &read_cdb(300)).encode(),
    );
    assert_eq!(overflow[0].data.len(), 100);
    assert_eq!((overflow[1].flags(), overflow[1].u32_at(44)), (0x84, 200));
    let underflow = exchange(
        &mut target,
        &command(0xc0, 2, 101, 300, &read_cdb(100)).encode(),
    );
    assert_eq!((underflow[1].flags(), underflow[1].u32_at(44)), (0x82, 200));
    let failed = exchange(&mut target, &command(0x80, 3, 102, 0, &[0x03]).encode());
    assert_eq!(
        (failed[0].bhs[3], &failed[0].data[..]),
        (2, &[0, 3, 0x70, 0, 5][..])
    );
    assert_eq!(
        target.events(),
        [ConnectionEvent::Command {
            lun: [0; 8],
            cdb: command(0x80, 0, 0, 0, &[3]).bhs[32..].to_vec(),
            status: 2
        }]
    );
}

#[test]
fn extended_cdb_reaches_the_device() {
    let mut target = connection(true);
    normal_login(&mut target, &[]);
    let mut pdu = command(0x80, 1, 100, 0, &[0x7f]);
    pdu.ahs = vec![0, 5, 1, 0, 9, 9, 9, 9];
    let mut device = Tiny::default();
    target.receive(&pdu.encode(), &mut device).unwrap();
    assert_eq!(device.seen[0].len(), 20);
    assert_eq!(device.seen[0][16..], [9, 9, 9, 9]);
}

#[test]
fn writes_are_refused_without_reaching_the_device() {
    let mut target = connection(true);
    normal_login(&mut target, &[]);
    let mut device = Tiny::default();
    let out = target
        .receive(&command(0xa0, 1, 100, 4096, &[0x2a]).encode(), &mut device)
        .unwrap();
    let replies = decode(&out);
    assert_eq!(
        (replies.len(), replies[0].opcode(), replies[0].bhs[3]),
        (1, 0x21, 2)
    );
    assert_eq!((replies[0].flags(), replies[0].u32_at(44)), (0x82, 4096));
    assert_eq!((replies[0].data[4], replies[0].data[14]), (0x07, 0x27));

    // Unsolicited data announced by F=0: the response waits for the last Data-Out.
    assert!(exchange(&mut target, &command(0x20, 2, 101, 4096, &[0x2a]).encode()).is_empty());
    let mut data = Pdu::new(0x05, 0);
    data.put_u32(16, 2);
    data.put_u32(20, RESERVED_TAG);
    data.data = vec![1; 512];
    assert!(exchange(&mut target, &data.encode()).is_empty());
    data.bhs[1] = 0x80;
    let replies = exchange(&mut target, &data.encode());
    assert_eq!(
        (
            replies[0].opcode(),
            replies[0].data[4],
            replies[0].data[14],
            replies[0].data[15]
        ),
        (0x21, 0x0b, 0x0c, 0x0c)
    );

    // Immediate data that was not negotiated.
    let mut immediate = command(0xa0, 3, 102, 512, &[0x2a]);
    immediate.data = vec![2; 512];
    let replies = decode(&target.receive(&immediate.encode(), &mut device).unwrap());
    assert_eq!((replies[0].data[4], replies[0].data[15]), (0x0b, 0x0c));
    assert!(device.seen.is_empty());

    // A stray Data-Out is rejected.
    let replies = exchange(&mut target, &data.encode());
    assert_eq!((replies[0].opcode(), replies[0].bhs[2]), (0x3f, 0x09));
}

#[test]
fn command_numbering() {
    let mut target = connection(true);
    normal_login(&mut target, &[]);
    // Ahead of ExpCmdSN: held. Behind or beyond the window: ignored.
    assert!(exchange(&mut target, &command(0x80, 2, 101, 0, &[0]).encode()).is_empty());
    assert!(exchange(&mut target, &command(0x80, 3, 99, 0, &[0]).encode()).is_empty());
    assert!(exchange(&mut target, &command(0x80, 4, 132, 0, &[0]).encode()).is_empty());
    let replies = exchange(&mut target, &command(0x80, 1, 100, 0, &[0]).encode());
    assert_eq!(replies.iter().map(Pdu::itt).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(replies[1].u32_at(28), 102);
    assert_eq!(replies[1].u32_at(24), replies[0].u32_at(24) + 1);
    // An immediate command does not advance ExpCmdSN.
    let mut immediate = command(0x80, 5, 102, 0, &[0]);
    immediate.bhs[0] |= 0x40;
    assert_eq!(
        exchange(&mut target, &immediate.encode())[0].u32_at(28),
        102
    );
}

#[test]
fn nop_task_management_reject_and_logout() {
    let mut target = connection(true);
    normal_login(&mut target, &[("MaxRecvDataSegmentLength", "512")]);
    let mut ping = request(0x40, 0x80, 7, 100);
    ping.data = vec![3; 600];
    let replies = exchange(&mut target, &ping.encode());
    assert_eq!(
        (
            replies[0].opcode(),
            replies[0].itt(),
            replies[0].u32_at(20),
            replies[0].data.len()
        ),
        (0x20, 7, RESERVED_TAG, 512)
    );
    assert!(
        exchange(
            &mut target,
            &request(0x40, 0x80, RESERVED_TAG, 100).encode()
        )
        .is_empty()
    );

    for (function, response) in [
        (1, 1),
        (2, 0),
        (3, 5),
        (4, 0),
        (5, 0),
        (6, 5),
        (7, 5),
        (8, 4),
        (20, 255),
    ] {
        let mut task = request(0x42, 0x80 | function, 8, 100);
        task.put_u32(32, 90);
        let replies = exchange(&mut target, &task.encode());
        assert_eq!(
            (replies[0].opcode(), replies[0].bhs[2], replies[0].itt()),
            (0x22, response, 8),
            "function {function}"
        );
    }
    // ABORT TASK of a command not yet received counts its CmdSN.
    let mut abort = request(0x42, 0x81, 9, 101);
    abort.put_u32(20, 55);
    abort.put_u32(32, 100);
    assert_eq!(exchange(&mut target, &abort.encode())[0].bhs[2], 0);
    assert_eq!(
        exchange(&mut target, &command(0x80, 10, 101, 0, &[0]).encode())[0].u32_at(28),
        102
    );

    let snack = request(0x10, 0x80, 11, 0).encode();
    let replies = exchange(&mut target, &snack);
    assert_eq!(
        (replies[0].opcode(), replies[0].bhs[2], &replies[0].data[..]),
        (0x3f, 0x05, &snack[..])
    );

    let replies = exchange(&mut target, &request(0x06, 0x80, 12, 102).encode());
    assert_eq!((replies[0].opcode(), replies[0].bhs[2]), (0x26, 0));
    assert!(target.is_closed());
}

#[test]
fn discovery_and_send_targets() {
    let mut target = connection(true);
    let mut wire = login(
        0x87,
        &[
            ("InitiatorName", "iqn.2026-12.example:host"),
            ("SessionType", "Discovery"),
            ("MaxConnections", "4"),
        ],
    );
    let replies = exchange(&mut target, &wire);
    assert_eq!(
        value(&pairs(&replies[0].data), "MaxConnections"),
        Some("Irrelevant")
    );
    assert!(target.is_logged_in());

    let mut text = request(0x04, 0x80, 2, 100);
    text.data = keys(&[("SendTargets", "All")]);
    let replies = exchange(&mut target, &text.encode());
    assert_eq!(
        (
            replies[0].opcode(),
            replies[0].flags(),
            replies[0].u32_at(20)
        ),
        (0x24, 0x80, RESERVED_TAG)
    );
    let records = pairs(&replies[0].data);
    assert_eq!(value(&records, "TargetName"), Some(TARGET));
    assert_eq!(value(&records, "TargetAddress"), Some("127.0.0.1:3260,1"));

    wire = command(0x80, 3, 101, 0, &[0]).encode();
    let replies = exchange(&mut target, &wire);
    assert_eq!(
        (
            replies[0].opcode(),
            replies[0].bhs[2],
            replies[0].u32_at(28)
        ),
        (0x3f, 0x04, 101)
    );
}

#[test]
fn send_targets_on_a_normal_session() {
    let mut target = connection(true);
    normal_login(&mut target, &[]);
    for (itt, asked, found, rejected) in [
        (1, "", true, false),
        (2, TARGET, true, false),
        (3, "All", false, true),
        (4, "iqn.x", false, false),
    ] {
        let mut text = request(0x04, 0x80, itt, 99 + itt);
        text.data = keys(&[("SendTargets", asked)]);
        let records = pairs(&exchange(&mut target, &text.encode())[0].data);
        assert_eq!(value(&records, "TargetName").is_some(), found, "{asked}");
        assert_eq!(
            value(&records, "SendTargets") == Some("Reject"),
            rejected,
            "{asked}"
        );
    }
}
