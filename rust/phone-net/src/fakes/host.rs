//! A host somewhere in the web that something is sent to.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::Handle;
use tokio::sync::Notify;

use crate::computer::lock;

/// What the host does with the next request, once it has read all of it.
#[derive(Clone, Debug)]
pub enum HostSays {
    /// Answers, with these lines behind the first one. Each ends with `\r\n`.
    Answers(u16, &'static str, Vec<u8>),
    /// Never answers.
    Nothing,
    /// Closes the connection.
    HangsUp,
}

/// A request, as it has arrived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arrived {
    /// Its first line.
    pub first: String,
    /// The other lines in front of the body, by name in small letters.
    pub headers: Vec<(String, String)>,
    /// The body.
    pub body: Vec<u8>,
}

#[derive(Default)]
struct State {
    next: VecDeque<HostSays>,
    arrived: Vec<Arrived>,
}

/// A host that takes requests over plain HTTP, and answers each as the test has said. Without a word from the test it answers 200 and
/// `{}`.
pub struct FakeHost {
    address: SocketAddr,
    state: Arc<Mutex<State>>,
    changed: Arc<Notify>,
}

impl FakeHost {
    /// Starts it at a free port of this machine.
    ///
    /// # Panics
    ///
    /// If this machine has none.
    pub fn start(runtime: &Handle) -> Self {
        let _in_there = runtime.enter();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
        listener.set_nonblocking(true).expect("it can");
        let address = listener.local_addr().expect("it has one");
        let listener = TcpListener::from_std(listener).expect("the runtime takes it");
        let state = Arc::new(Mutex::new(State::default()));
        let changed = Arc::new(Notify::new());
        let (its, tells) = (state.clone(), changed.clone());
        runtime.spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(serve(stream, its.clone(), tells.clone()));
            }
        });
        Self {
            address,
            state,
            changed,
        }
    }

    /// Its address with this path, which begins with `/`.
    pub fn address(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }

    /// What it does with the next request. The others wait in their order.
    pub fn next(&self, says: HostSays) {
        lock(&self.state).next.push_back(says);
    }

    /// Everything that has arrived.
    pub fn arrived(&self) -> Vec<Arrived> {
        lock(&self.state).arrived.clone()
    }

    /// Waits until so many requests have arrived.
    pub async fn until(&self, count: usize) {
        loop {
            let changes = self.changed.notified();
            if lock(&self.state).arrived.len() >= count {
                return;
            }
            changes.await;
        }
    }
}

/// One request for each connection. Nothing comes back when the phone has gone in the middle of it.
async fn serve(mut stream: TcpStream, state: Arc<Mutex<State>>, changed: Arc<Notify>) {
    let Some(arrived) = read(&mut stream).await else {
        return;
    };
    let says = {
        let mut state = lock(&state);
        state.arrived.push(arrived);
        state.next.pop_front()
    };
    changed.notify_waiters();
    let (status, headers, body) = match says {
        Some(HostSays::Answers(status, headers, body)) => (status, headers, body),
        Some(HostSays::Nothing) => return std::future::pending().await,
        Some(HostSays::HangsUp) => return,
        None => (200, "", b"{}".to_vec()),
    };
    let length = body.len();
    let head = format!("HTTP/1.1 {status} So\r\nContent-Length: {length}\r\n{headers}\r\n");
    // The phone may stop listening in the middle of a long answer.
    let _ = stream.write_all(&[head.as_bytes(), &body].concat()).await;
    let _ = stream.shutdown().await;
}

async fn read(stream: &mut TcpStream) -> Option<Arrived> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        head.push(stream.read_u8().await.ok()?);
    }
    let head = String::from_utf8(head).ok()?;
    let mut lines = head.lines();
    let first = lines.next()?.to_owned();
    let headers: Vec<(String, String)> = lines
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| (name.to_lowercase(), value.to_owned()))
        .collect();
    let length = headers.iter().find(|(name, _)| name == "content-length");
    let mut body = vec![0; length.map_or(Some(0), |(_, length)| length.parse().ok())?];
    stream.read_exact(&mut body).await.ok()?;
    Some(Arrived {
        first,
        headers,
        body,
    })
}
