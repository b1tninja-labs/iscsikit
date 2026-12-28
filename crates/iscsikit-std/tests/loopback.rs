//! Login, one command and logout over 127.0.0.1.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use iscsikit::pdu::{Assembler, Pdu};
use iscsikit::target::TargetConfig;
use iscsikit::text;
use iscsikit_std::{Event, LoginResult, serve};
use scsikit::device::{Command, Device, Response};

struct Hello;

impl Device for Hello {
    fn execute(&mut self, _: &Command<'_>) -> Response {
        Response {
            data: b"hello".to_vec(),
            ..Response::default()
        }
    }
}

fn receive(stream: &mut TcpStream, assembler: &mut Assembler) -> Pdu {
    let mut byte = [0];
    loop {
        stream.read_exact(&mut byte).unwrap();
        if let Some(pdu) = assembler.next(&mut &byte[..]).unwrap() {
            return pdu;
        }
    }
}

#[test]
fn login_command_logout() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (sender, events) = mpsc::channel();
    let config = TargetConfig {
        target_name: "iqn.2026-12.example:disk".to_owned(),
        allow_no_auth: true,
    };
    thread::spawn(move || {
        serve(
            listener,
            config,
            || Box::new(Hello),
            move |event| drop(sender.send(event)),
        )
    });

    let mut stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut assembler = Assembler::new(8192);

    let mut login = Pdu::new(0x43, 0x87);
    text::push(&mut login.data, "InitiatorName", "iqn.2026-12.example:host");
    text::push(&mut login.data, "TargetName", "iqn.2026-12.example:disk");
    stream.write_all(&login.encode()).unwrap();
    let reply = receive(&mut stream, &mut assembler);
    assert_eq!(
        (reply.opcode(), reply.u16_at(36), reply.flags()),
        (0x23, 0, 0x87)
    );

    let mut command = Pdu::new(0x01, 0xc0);
    command.put_u32(16, 1);
    command.put_u32(20, 5);
    command.bhs[32] = 0x12;
    stream.write_all(&command.encode()).unwrap();
    assert_eq!(receive(&mut stream, &mut assembler).data, b"hello");
    let response = receive(&mut stream, &mut assembler);
    assert_eq!((response.opcode(), response.bhs[3]), (0x21, 0));

    let mut logout = Pdu::new(0x46, 0x80);
    logout.put_u32(16, 2);
    stream.write_all(&logout.encode()).unwrap();
    assert_eq!(receive(&mut stream, &mut assembler).opcode(), 0x26);
    assert_eq!(stream.read(&mut [0]).unwrap(), 0);
    drop(stream);

    let next = || events.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(matches!(next(), Event::Opened { connection: 1, .. }));
    assert!(matches!(
        next(),
        Event::Login {
            result: LoginResult::Accepted {
                discovery: false,
                ..
            },
            ..
        }
    ));
    assert!(matches!(next(), Event::Command { status: 0, cdb, .. } if cdb[0] == 0x12));
    assert_eq!(next(), Event::Closed { connection: 1 });
}

#[test]
fn a_new_login_ends_a_silent_old_session() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let config = TargetConfig {
        target_name: "iqn.2026-12.example:disk".to_owned(),
        allow_no_auth: true,
    };
    thread::spawn(move || serve(listener, config, || Box::new(Hello), drop));
    let login = || {
        let mut stream = TcpStream::connect(address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut pdu = Pdu::new(0x43, 0x87);
        text::push(&mut pdu.data, "InitiatorName", "iqn.2026-12.example:host");
        text::push(&mut pdu.data, "TargetName", "iqn.2026-12.example:disk");
        stream.write_all(&pdu.encode()).unwrap();
        assert_eq!(
            receive(&mut stream, &mut Assembler::new(8192)).u16_at(36),
            0
        );
        stream
    };
    let mut old = login();
    let _new = login();
    assert_eq!(old.read(&mut [0]).unwrap(), 0);
}
