//! A TCP listener for the `iscsikit` target: one thread per connection, with bounded connections and idle time.

use std::collections::HashMap;
use std::io::{self, BufReader, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use iscsikit::pdu::BHS_LEN;
use iscsikit::target::{Connection, ConnectionEvent, TargetConfig};
use scsikit::device::Device;

/// Connections served at once; further ones are closed as soon as they are accepted.
pub const MAX_CONNECTIONS: usize = 64;
/// A connection that sends nothing for this long is closed.
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(600);
/// A reply that the peer has not taken in this time closes the connection.
pub const REPLY_TIMEOUT: Duration = Duration::from_secs(120);
/// How often a waiting connection looks at its deadlines and at whether its session was reinstated.
const POLL: Duration = Duration::from_secs(1);
/// One blocking write. A write that times out is not retried: the socket's state is then not defined everywhere.
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);
/// The whole Login Phase must finish in this time.
pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(30);

/// What the listener reports. `connection` numbers connections from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Opened {
        connection: u64,
        peer: SocketAddr,
    },
    Login {
        connection: u64,
        result: LoginResult,
    },
    Command {
        connection: u64,
        lun: [u8; 8],
        cdb: Vec<u8>,
        status: u8,
    },
    /// A PDU was rejected, or the connection is being dropped for what the peer sent.
    ProtocolError {
        connection: u64,
        message: String,
    },
    Closed {
        connection: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoginResult {
    Accepted {
        initiator_name: String,
        discovery: bool,
    },
    /// Status-Class and Status-Detail of the Login Response.
    Refused { class: u8, detail: u8 },
}

/// Initiator name and ISID: what identifies a session to be reinstated.
type SessionId = (String, [u8; 6]);

struct Shared<D, E> {
    config: TargetConfig,
    make_device: D,
    events: E,
    active: AtomicUsize,
    /// The owner of each session, and the flag that tells it to stop.
    sessions: Mutex<HashMap<SessionId, (u64, Arc<AtomicBool>)>>,
}

/// Holds a connection's slot and reports its end, also if the device panics.
struct Slot<D, E: Fn(Event)> {
    shared: Arc<Shared<D, E>>,
    connection: u64,
}

impl<D, E: Fn(Event)> Drop for Slot<D, E> {
    fn drop(&mut self) {
        let mut sessions = self
            .shared
            .sessions
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        sessions.retain(|_, (owner, _)| *owner != self.connection);
        drop(sessions);
        self.shared.active.fetch_sub(1, Ordering::SeqCst);
        (self.shared.events)(Event::Closed {
            connection: self.connection,
        });
    }
}

/// Serve the target on `listener` until accepting fails. Each connection gets its own device.
pub fn serve(
    listener: TcpListener,
    config: TargetConfig,
    make_device: impl Fn() -> Box<dyn Device> + Send + Sync + 'static,
    events: impl Fn(Event) + Send + Sync + 'static,
) -> io::Result<()> {
    let shared = Arc::new(Shared {
        config,
        make_device,
        events,
        active: AtomicUsize::new(0),
        sessions: Mutex::new(HashMap::new()),
    });
    let mut connection = 0;
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(stream) => stream,
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::ConnectionAborted
                        | ErrorKind::ConnectionReset
                        | ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(error) => return Err(error),
        };
        if shared.active.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
            continue;
        }
        let (Ok(peer), Ok(local)) = (stream.peer_addr(), stream.local_addr()) else {
            continue;
        };
        connection += 1;
        shared.active.fetch_add(1, Ordering::SeqCst);
        (shared.events)(Event::Opened { connection, peer });
        let slot = Slot {
            shared: Arc::clone(&shared),
            connection,
        };
        // If no thread can be had, the closure is dropped, which closes the stream and frees the slot.
        let _ = thread::Builder::new().spawn(move || {
            // An I/O error ends the connection, and Closed reports that.
            let _ = run(&slot, stream, local);
        });
    }
    Ok(())
}

fn run<D, E>(slot: &Slot<D, E>, stream: TcpStream, local: SocketAddr) -> io::Result<()>
where
    D: Fn() -> Box<dyn Device>,
    E: Fn(Event),
{
    let (shared, connection) = (&slot.shared, slot.connection);
    stream.set_read_timeout(Some(POLL))?;
    stream.set_write_timeout(Some(WRITE_TIMEOUT))?;
    stream.set_nodelay(true)?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::with_capacity(16 * 1024, stream);
    let mut target = Connection::new(shared.config.clone(), local.to_string());
    let mut device = (shared.make_device)();
    let superseded = Arc::new(AtomicBool::new(false));
    let login_deadline = Instant::now() + LOGIN_TIMEOUT;
    let mut heard = Instant::now();
    // One header's length at a time completes at most one PDU.
    let mut chunk = [0; BHS_LEN];
    while !target.is_closed() {
        let expired = if target.is_logged_in() {
            heard.elapsed() >= IDLE_TIMEOUT
        } else {
            Instant::now() >= login_deadline
        };
        if expired || superseded.load(Ordering::SeqCst) {
            return Ok(());
        }
        let length = match reader.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(length) => length,
            Err(error) if waiting(&error) => continue,
            Err(error) => return Err(error),
        };
        heard = Instant::now();
        let mut input = &chunk[..length];
        loop {
            let reply = target.receive(input, device.as_mut());
            for event in target.events() {
                (shared.events)(match event.clone() {
                    ConnectionEvent::LoginAccepted {
                        initiator_name,
                        isid,
                        discovery,
                    } => {
                        if !discovery {
                            let id = (initiator_name.clone(), isid);
                            reinstate(shared, id, connection, &superseded);
                        }
                        Event::Login {
                            connection,
                            result: LoginResult::Accepted {
                                initiator_name,
                                discovery,
                            },
                        }
                    }
                    ConnectionEvent::LoginRefused { class, detail } => Event::Login {
                        connection,
                        result: LoginResult::Refused { class, detail },
                    },
                    ConnectionEvent::Command { lun, cdb, status } => Event::Command {
                        connection,
                        lun,
                        cdb,
                        status,
                    },
                    ConnectionEvent::Rejected { reason } => Event::ProtocolError {
                        connection,
                        message: format!("rejected a PDU, reason {reason:#04x}"),
                    },
                });
            }
            match reply {
                Ok(reply) => send(&mut writer, &reply, &superseded)?,
                Err(error) => {
                    (shared.events)(Event::ProtocolError {
                        connection,
                        message: error.to_string(),
                    });
                    return Ok(());
                }
            }
            if !target.has_ready() || superseded.load(Ordering::SeqCst) {
                break;
            }
            input = &[];
        }
    }
    // Send FIN, then take what the peer still sends, so that the last response is not lost to a reset.
    writer.shutdown(Shutdown::Write)?;
    let drained = Instant::now() + Duration::from_secs(2);
    while Instant::now() < drained {
        match reader.read(&mut chunk) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) if waiting(&error) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// A read that ran into its timeout, not a failure.
fn waiting(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
    )
}

/// Write a reply within [`REPLY_TIMEOUT`].
fn send(writer: &mut TcpStream, bytes: &[u8], superseded: &AtomicBool) -> io::Result<()> {
    let deadline = Instant::now() + REPLY_TIMEOUT;
    for part in bytes.chunks(64 * 1024) {
        if Instant::now() >= deadline || superseded.load(Ordering::SeqCst) {
            return Err(ErrorKind::TimedOut.into());
        }
        writer.write_all(part)?;
    }
    Ok(())
}

/// A new login with the initiator name and ISID of a live session ends that session (RFC 7143 6.3.5).
fn reinstate<D, E>(
    shared: &Shared<D, E>,
    id: SessionId,
    connection: u64,
    superseded: &Arc<AtomicBool>,
) {
    let old = shared
        .sessions
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(id, (connection, Arc::clone(superseded)));
    if let Some((_, old)) = old {
        old.store(true, Ordering::SeqCst);
    }
}
