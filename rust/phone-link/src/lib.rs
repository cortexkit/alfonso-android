//! Decides what is watched, read and connected, so that everything the screens need is up to date with as little
//! traffic as possible.
//!
//! The app shows Fonsos from several computers, over bad networks, through sleep, and while Android stops it now and
//! then. **The screens say what has to be up to date. They never say what to read.** The [`Keeper`] works out the rest
//! by one set of rules for everything: whether something is watched or read, when it's tried again, and whether a
//! computer counts as silent.
//!
//! It has no connection, clock, thread or file, and knows nothing about the contents. Its caller owns those.
//!
//! # How it's used
//!
//! The caller has one loop. Whatever happens, it calls [`Keeper::handle`] with the [`Event`] and the time, does the
//! [`Action`]s in their order, and waits for the next event, at most until [`Keeper::wake_at`]. Then it sends
//! [`Event::Tick`].
//!
//! ```
//! use phone_link::{Action, ComputerId, Event, Keeper};
//!
//! let mut keeper = Keeper::new(7);
//! assert_eq!(keeper.handle(Event::SignedIn(true), 0), []);
//! assert_eq!(keeper.handle(Event::Paired(vec![ComputerId(1)]), 0).len(), 1);
//! let actions = keeper.handle(Event::Front, 5);
//! // The connection to the account's service comes first, because the way to a computer can lead through it.
//! let [Action::Account(true), Action::Connect(ComputerId(1), link)] = actions[..] else {
//!     panic!("it connects");
//! };
//! // As soon as there is a session, everything is watched.
//! let actions = keeper.handle(Event::SessionUp(link), 400);
//! assert!(matches!(actions[0], Action::OpenWatch { .. }));
//! // The first reading has begun, too. If nothing at all comes for ten seconds, it wants to have the link checked.
//! assert_eq!(keeper.wake_at(), Some(10_400));
//! ```
//!
//! - The caller adds what the keeper doesn't know: the parameters of a call, and the cursor when a watch is opened.
//! - It puts the content of a notice or an answer where it belongs, and tells the keeper that it came. An answer to a
//!   reading that the keeper has forgotten, and a notice of a watch that it has closed, are thrown away.
//! - It measures the patience that each `Read` and `ReadNextPage` names, because the keeper can't know whether a long
//!   answer is arriving just then. When it's used up, it says [`Event::TooSlow`]. Every reading ends with an event.
//! - When a notice names exactly what the caller holds already, it says [`Event::NothingNew`] instead of
//!   [`Event::Notice`], and nothing is read.
//! - When there is nothing to ask for yet, it answers a `Read` with [`Event::NothingToRead`].
//! - When Android has stopped the app for a while, everything that waits is handled first and the `Tick` last.
//!
//! # The rules in short
//!
//! - A thing is watched, and read only when a notice asks for it. While a watch is open nothing is asked for again and
//!   again. While it rests, the thing is read every half minute instead.
//! - A reading pays only for what was owed when it began.
//! - A reading that takes long isn't silence. After ten seconds without anything from the computer its link is checked,
//!   and as long as the checks are answered the computer isn't silent. It counts as answering when one of its services
//!   has said something in the session.
//! - A watch that ends at once is tried again after a wait that grows up to a minute. The return of the person, a new
//!   network and a new session end the wait.
//! - The links and the connection to the account's service are open while the app is in front and half a minute longer.
//!   A link needs the account: that connection is opened before the first one and closed after the last one.
//! - In the back, a link can also be made for something that waits. Over it nothing is watched, and the only readings are the two
//!   that say where the Fonsos are, once in a session, when the caller needs them for that.
//! - What is only of use for alerts is read while the phone may show them and the app is in front, and never otherwise.
//! - With everything watched and nothing happening there is no action and nothing to wake up for.
//!
//! # The way through the crate
//!
//! `things` has the table of what can be kept up to date. `watching` and `reads` are the two halves of one thing, put
//! together in `kept`. `patience` is the time that a computer gets for an answer, also for the open chats, which don't
//! ask through the keeper. `computer` has the queue of readings and decides whether a computer is silent. `keeper` has the
//! front, the back and the network.

mod computer;
mod events;
mod keeper;
mod kept;
mod patience;
mod reads;
mod things;
mod turn;
mod watching;
mod words;

pub use events::{
    Action, Away, ComputerId, Event, LinkId, Millis, Older, ReadingId, Standing, WatchId,
};
pub use keeper::Keeper;
pub use patience::Patience;
pub use things::{FonsoNumber, Rank, RoomNumber, Thing, Wanted};
pub use words::{Refusal, RefusalDetail, WatchEnd};
