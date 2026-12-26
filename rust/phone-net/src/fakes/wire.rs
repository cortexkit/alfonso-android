//! A log to wait for, and a connection that can fall silent.

use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::watch;
use tokio::time::{Sleep, sleep};

use crate::computer::lock;

/// What has happened, in its order.
pub(super) struct Log<T> {
    lines: Mutex<Vec<T>>,
    grown: watch::Sender<usize>,
}

impl<T: Clone> Log<T> {
    pub fn new() -> Self {
        Self {
            lines: Mutex::default(),
            grown: watch::Sender::new(0),
        }
    }

    pub fn push(&self, line: T) {
        let mut lines = lock(&self.lines);
        lines.push(line);
        self.grown.send_replace(lines.len());
    }

    pub fn all(&self) -> Vec<T> {
        lock(&self.lines).clone()
    }

    /// Waits until the log is as it should be.
    pub async fn until(&self, is_so: impl Fn(&[T]) -> bool) {
        let mut grown = self.grown.subscribe();
        loop {
            grown.mark_unchanged();
            if is_so(&lock(&self.lines)) {
                return;
            }
            // The other end lives in `self`.
            let _ = grown.changed().await;
        }
    }
}

/// Makes a connection fall silent: nobody hears that it's gone, as after a walk out of the house.
#[derive(Clone, Default)]
pub(super) struct Cut(Arc<AtomicBool>);

impl Cut {
    pub fn cut(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    fn is_cut(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// How many bytes a computer can send in a second. 0 is as many as it likes.
#[derive(Clone, Default)]
pub(super) struct Pace(Arc<AtomicU64>);

impl Pace {
    pub fn is(&self, bytes: u64) {
        self.0.store(bytes, Ordering::Relaxed);
    }

    /// So many of these bytes may go now, and none after them for this time.
    fn next(&self, wanted: usize) -> (usize, Duration) {
        match usize::try_from(self.0.load(Ordering::Relaxed)) {
            Ok(0) | Err(_) => (wanted, Duration::ZERO),
            Ok(pace) => {
                let now = wanted.min(pace);
                (now, Duration::from_secs(1) * now as u32 / pace as u32)
            }
        }
    }
}

/// A connection that can be [cut](Cut) and has a [pace](Pace).
pub(super) struct Cuttable<S> {
    pub inner: S,
    pub cut: Cut,
    pub pace: Pace,
    /// The last bytes are still on their way.
    pub sending: Option<Pin<Box<Sleep>>>,
}

impl<S: AsyncRead + Unpin> AsyncRead for Cuttable<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let before = buffer.filled().len();
        let read = Pin::new(&mut self.inner).poll_read(cx, buffer);
        if self.cut.is_cut() {
            // What still arrives is lost. The next poll comes with the next arrival, so nothing spins.
            buffer.set_filled(before);
            return Poll::Pending;
        }
        read
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Cuttable<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.cut.is_cut() {
            return Poll::Ready(Ok(bytes.len()));
        }
        if let Some(sending) = &mut self.sending {
            ready!(sending.as_mut().poll(cx));
            self.sending = None;
        }
        let (now, takes) = self.pace.next(bytes.len());
        let written = ready!(Pin::new(&mut self.inner).poll_write(cx, &bytes[..now]))?;
        if !takes.is_zero() {
            self.sending = Some(Box::pin(sleep(takes)));
        }
        Poll::Ready(Ok(written))
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.cut.is_cut() {
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}
