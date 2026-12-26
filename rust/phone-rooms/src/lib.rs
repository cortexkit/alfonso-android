//! The meaning of rooms.
//!
//! A Fonso is an AI partner on a person's computer. In a room, Fonsos and people write to each other. The person looks at
//! it on the phone to see whether something there is meant for them, reads it and says a word. This crate turns what the
//! computers send into finished rows, for the list of rooms and for one room, and says what has to be asked for next.
//!
//! It has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, numbers, names
//! and the words of the posts. Three things matter most: a post is never missing in silence, it's never there twice, and
//! nothing on the page moves by itself while somebody reads.
//!
//! # One room
//!
//! Every event of a room has a number. A computer gives events only forward, from a number on, and watches a room from a
//! number on. [`Room`] holds what has come, by its number, and knows what is missing. Its caller works like this:
//!
//! 1. [`Room::open`] with what was kept on the disk and what the list says.
//! 2. After that, and after each call below: open the watch that [`Room::watch`] gives, instead of the one before, and send
//!    the question that [`Room::next_read`] gives. Then draw [`Room::page`], once for everything that has come together.
//! 3. Bring back what comes: [`Room::answer`], [`Room::too_large`], [`Room::failed`], [`Room::notice`],
//!    [`Room::watch_ended`]. Each names its [`Ticket`], so a late answer lands nowhere. After an error let some time pass.
//! 4. Say what the person does: [`Room::older`] when they come close to a gap, [`Room::go_to`] when they tap a post that is
//!    answered, and [`Room::read_to`] when the newest row has been on the screen for a while.
//!    When no watch can be opened for a while, [`Room::catch_up`] makes the next question bring what it would have brought.
//! 5. Say what happens around it: [`Room::list_says`] before a watch is opened anew, and [`Room::taken_over`] when another
//!    computer serves the room.
//! 6. Keep [`Room::to_file`] when the room is closed or the app goes to the background.
//! 7. Whoever changes the room takes [`Room::as_a_whole`], and [`Room::look_again`] when the end of a change isn't known.
//!
//! ```
//! use phone_rooms::{InList, Room, RowKey, Shown};
//!
//! let list = InList { head: 7, unread: Some(1) };
//! let mut room = Room::open(1, "rm_1".into(), "key_of_the_computer".into(), None, list);
//! let watch = room.watch().expect("a watch");
//! assert_eq!(watch.params, r#"{"roomId":"rm_1","sinceSeq":7,"limit":50}"#);
//! let read = room.next_read().expect("a question");
//! assert_eq!(read.params, r#"{"roomId":"rm_1","sinceSeq":0,"limit":7}"#);
//!
//! let answer = br#"{"events":[{"seq":7,"kind":"post","createdAt":1000,"author":{"kind":"member","harness":"h",
//!     "sessionId":"s"},"body":{"text":"Done."}}],"servedSeq":7,"canPost":true,"snapshot":{"headSeq":7,"members":[
//!     {"identity":{"harness":"h","sessionId":"s"},"displayName":"Bo"}],"room":{"title":"Release"}}}"#;
//! assert!(room.answer(read.ticket, answer)?);
//!
//! let page = room.page(|_| None);
//! assert_eq!(page.rows[0].key, RowKey::New);
//! let Shown::Post(post) = &page.rows[1].what else { panic!("a post") };
//! assert_eq!((post.author.name.as_deref(), post.words.as_str()), (Some("Bo"), "Done."));
//! // Nothing is left to ask, and an answer counts once.
//! assert_eq!(room.next_read(), None);
//! assert!(!room.answer(read.ticket, answer)?);
//! # Ok::<(), phone_rooms::Unexpected>(())
//! ```
//!
//! # The list
//!
//! [`RoomFacts::read`] reads a computer's row of a room, for `phone-merge` to carry along, and [`Making::read`] a room that
//! is being made. [`RoomList::new`] makes the rows out of them. [`Reads`] remembers how far the person has read, gives the
//! call that tells the computer, and corrects the numbers of the list until the computer has heard it. Its caller
//!
//! 1. gives it what [`Room::read_to`] says, and sends the call that [`Reads::seen`] makes of it, some time;
//! 2. brings back what the computer says to that: [`Reads::answered`], [`Reads::refused`], and [`Reads::is_gone`] when it
//!    isn't paired any more;
//! 3. shows each room with [`Reads::numbers`], and names the row's `headSeq` there: once the room goes further than it did
//!    when it was read, the computer's own numbers count again;
//! 4. gives each new row to [`Reads::tell_again`]. A computer that lagged behind has noted less than was read, and hears it
//!    once more when it has come far enough or another one serves the room.
//!
//! # The rules in short
//!
//! - **A number counts as known only when a computer has surely said what stands there.** Whatever is unknown between two
//!   known numbers is a row of its own, "Earlier posts". A number without an event inside an answer has none for ever.
//! - **What was decided when an event came stays.** A post that began a group keeps its head, and a line its beginning, also
//!   when what comes above it later would go together with it.
//! - **The same number with another id is another room's log.** Then what is held goes, and the room begins anew at its newest
//!   page. The same id means that a computer only lags behind, and everything stays.
//! - **An event of a kind that this version doesn't know has no row, and its number counts.** One that can't be read has a row
//!   that says so.
//! - **An agreement belongs to its post** and waits for it if it isn't here.
//! - **An id is never a name.**
//!
//! Rows are private texts, and their `Debug` shows them, so they don't belong in a log. [`Unexpected`] does.

mod answer;
mod event;
mod facts;
mod json;
mod kept;
mod list;
mod mentions;
mod open;
mod page;
mod reads;
mod room;
mod roster;
mod rows;
mod spans;
mod text;
mod written;

pub use facts::{Fault, HubTrouble, Making, MakingState, RoomFacts, RoomKind, RoomState};
pub use json::Unexpected;
pub use list::{Count, ListedRoom, RoomList};
pub use mentions::{Addresses, Mentionable};
pub use open::{OpenRoom, PendingChange, RoomMember, RoomPending, Rsvp};
pub use reads::{MarkRead, Reads};
pub use room::{Ask, InList, ReadTo, Room, Ticket, Way};
pub use rows::{
    Agreement, Answered, Answers, Author, Channel, FormAnswer, Happened, Names, Page, PostRow,
    Quote, Row, RowKey, Shown, Who, WrittenIn,
};
pub use text::Words;

/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis, QuestionId, RoomId};
