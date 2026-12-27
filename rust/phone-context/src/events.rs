//! What goes in and what comes out.

use std::{fmt, sync::Arc};

pub use phone_link::{ComputerId, Millis};
use phone_merge::FonsoId;

/// A call or a watch of this crate. Numbers go up and are never used twice, so an answer to something that was given up is told
/// from the one that is waited for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Number(pub u64);

/// A session with a computer, by the number that the driver has given it.
pub type Session = u64;

/// The two clocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// A clock that never goes back. Whatever this crate waits for is counted on it.
    pub steady: Millis,
    /// The time of day, in milliseconds since 1970.
    pub real: i64,
}

/// Where a chat is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Address {
    /// The computer that has it.
    pub computer: ComputerId,
    /// The program that the session runs in.
    pub harness: Arc<str>,
    /// The session.
    pub session: Arc<str>,
}

/// Something that has happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The tab "Context" of this Fonso is in front now. Another one that was is left.
    Open {
        /// Whose.
        fonso: FonsoId,
        /// Where its chat is. `None` while nobody knows. Then nothing is asked, and what is held of it still shows.
        at: Option<Address>,
    },
    /// The person is near the last rows of this Fonso's steps, or has tapped "Try again" there. It leads to one page of older
    /// steps at most, and without it none is read.
    ///
    /// The screen says it while the last rows are near and there are [older ones](crate::Older::Exist), also when another batch
    /// has come and they are still near. One page can bring nothing that is new for the screen. Saying it too often does nothing.
    /// After a page that [failed](crate::Older::NotLoaded), it says it with the tap, or when the person comes near the end again.
    NearTheEnd(FonsoId),
    /// The person has pulled the tab of this Fonso down. Whatever Magic Context says of the chat is read once more, also when it has
    /// said that there is [nothing before the next message](crate::Fills::StartsWithNextMessage).
    Pulled(FonsoId),
    /// No tab "Context" is in front any more: the person has gone to another tab or page, something covers it, or the app is in
    /// the back. Nothing is asked for it from now on, and what is on its way is given up.
    Left,
    /// The panel of this Fonso's creature was opened. It leads to one reading of what fills the context, and to no more.
    PanelOpened {
        /// Whose.
        fonso: FonsoId,
        /// As in [`Open`](Self::Open).
        at: Option<Address>,
    },
    /// The panel was closed.
    PanelClosed,
    /// The chat of a Fonso is somewhere else: on another computer, in another program, or in another session. For one that isn't
    /// held it changes nothing.
    Moved {
        /// Whose.
        fonso: FonsoId,
        /// Where it is now.
        at: Option<Address>,
    },
    /// There is a session with a computer, or none any more. Whatever was open in the last one is over without a report.
    Session {
        /// The computer.
        computer: ComputerId,
        /// The session.
        session: Option<Session>,
        /// Both the Spending Tracker's word for snapshots and its operation are offered in this session.
        steps_summary: bool,
    },
    /// A call was answered.
    Answer {
        /// The call.
        number: Number,
        /// The body, or why there is none.
        result: Result<Vec<u8>, Failure>,
    },
    /// A call got no answer in the time that its order has named, and the driver has ended it.
    TooSlow(Number),
    /// A watch stands.
    WatchStands(Number),
    /// A watch has brought something.
    Notice {
        /// The watch.
        number: Number,
        /// The body.
        body: Vec<u8>,
    },
    /// A watch is over, or was refused.
    WatchEnded {
        /// The watch.
        number: Number,
        /// How it ended.
        result: Result<(), Failure>,
    },
    /// The screen has lost this Fonso's page and needs all of it.
    Lost(FonsoId),
    /// A computer isn't paired any more. What is held from it goes.
    Unpaired(ComputerId),
    /// The moment that [`Contexts::wake_at`](crate::Contexts::wake_at) has named has come.
    Tick,
}

/// Why something has brought no answer.
#[derive(Clone, PartialEq, Eq)]
pub enum Failure {
    /// The service or the computer has refused it.
    Refused {
        /// The code.
        code: String,
        /// What belongs to it, as JSON. One code can mean two things, and then the reason in here says which.
        detail: Option<Vec<u8>>,
    },
    /// The way there was lost, as when a service restarts. Nobody has said anything.
    WayLost,
}

/// Without the detail, which can hold names.
impl fmt::Debug for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused { code, .. } => write!(f, "Refused({code})"),
            Self::WayLost => f.write_str("WayLost"),
        }
    }
}

/// Something to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Send a question. All of them only read.
    Ask {
        /// For the report.
        number: Number,
        /// To which computer.
        computer: ComputerId,
        /// In which session. When that is over, the order is void.
        session: Session,
        /// What.
        call: Call,
        /// How long the service may take. The driver measures it, because only there it's known whether a long answer is
        /// arriving just then.
        patience: Millis,
    },
    /// Nobody waits for this answer any more. End the call, or it would keep one of the few places for calls.
    Forget(Number),
    /// Open a watch.
    Watch {
        /// For the reports.
        number: Number,
        /// At which computer.
        computer: ComputerId,
        /// In which session.
        session: Session,
        /// What.
        call: Call,
    },
    /// Close a watch.
    Close(Number),
}

/// What is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The service, by its name in [`phone_wire::services`].
    pub service: &'static str,
    /// The operation. What kind it is stands in [`phone_wire::operations`].
    pub operation: &'static str,
    /// Its parameters, as JSON.
    pub params: String,
}

/// What an event leads to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    /// What to do, in this order.
    pub orders: Vec<Order>,
    /// Lines for the record. They name operations and codes and never quote an answer.
    pub log: Vec<String>,
}
