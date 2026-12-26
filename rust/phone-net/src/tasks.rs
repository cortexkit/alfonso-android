//! The tasks of the driver, and what happens when one of them dies.

use std::any::Any;
use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::pin::Pin;

use futures_util::FutureExt as _;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::JoinHandle;

/// Starts tasks and sees to it that none of them dies unheard.
///
/// Tokio catches the panic of a task and goes on. Here that would be a computer that never reports anything again, which
/// looks like a silent network. So the first task that dies ends the whole driver, and the app starts anew.
#[derive(Clone)]
pub(crate) struct Tasks(UnboundedSender<String>);

/// Says why the driver can't go on.
pub(crate) struct Failure(UnboundedReceiver<String>);

impl Tasks {
    pub fn new() -> (Self, Failure) {
        let (tell, hear) = unbounded_channel();
        (Self(tell), Failure(hear))
    }

    /// Starts a task on the driver's thread.
    ///
    /// All of them are one type for Tokio. It would otherwise bring its code for a task once more for each kind of work.
    pub fn spawn(&self, work: impl Future<Output = ()> + Send + 'static) -> JoinHandle<()> {
        self.spawn_boxed(Box::pin(work))
    }

    fn spawn_boxed(&self, work: Pin<Box<dyn Future<Output = ()> + Send>>) -> JoinHandle<()> {
        let tasks = self.clone();
        tokio::spawn(async move {
            if let Err(panic) = AssertUnwindSafe(work).catch_unwind().await {
                tasks.fail(words_of(panic.as_ref()));
            }
        })
    }

    /// The driver can't go on. Its thread ends, and the work loop hears it.
    pub fn fail(&self, why: String) {
        let _ = self.0.send(why);
    }
}

impl Failure {
    /// Waits until something has failed.
    pub async fn happens(&mut self) -> String {
        match self.0.recv().await {
            Some(why) => why,
            // Nobody is left who could fail.
            None => std::future::pending().await,
        }
    }
}

/// What a panic has said.
pub(crate) fn words_of(panic: &(dyn Any + Send)) -> String {
    let text = panic.downcast_ref::<&str>().map(|text| (*text).to_owned());
    text.or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic without words".to_owned())
}
