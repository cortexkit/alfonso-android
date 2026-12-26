//! The tab "Artifacts" on the page of a Fonso: the files that the person and the Fonso have notes on, and what the Fonso has made.
//!
//! A Fonso is an AI partner that works on a person's computer. It writes reports, makes pictures and saves links, and all of those are
//! *artifacts*. The notes that a person has written on a document, with the answers of the Fonso, are a *review*. The computer has one
//! list of each, and [`Artifacts`] makes one page of the two.
//!
//! It keeps three promises:
//!
//! 1. **One thing stands there once.** An artifact with notes is its review, and a review whose question waits above the list has no row
//!    until that is answered.
//! 2. **An answer that is older than what stands there changes nothing.**
//! 3. **A new reply is one that the person hasn't seen on this phone.**
//!
//! It has no connection, clock, thread or file, and no sentence either.
//!
//! # How it's used
//!
//! There is one for the whole life of the app, because it knows what the person has seen. The caller gives each [`Event`] to
//! [`Artifacts::handle`], does the [`Order`]s, and shows [`Artifacts::page`]. It waits at most until [`Artifacts::wake_at`], and then sends
//! [`Event::Tick`].
//!
//! ```
//! use phone_artifacts::*;
//!
//! let mut artifacts = Artifacts::default();
//! let now = 1_000;
//! artifacts.handle(Event::Kept(None), now);
//! artifacts.handle(Event::Opened("agent_juniper".into()), now);
//! artifacts.handle(Event::Shown(true), now);
//! let standing = Standing::Here { session: 1, offers: Some(true) };
//! let at = Whereabouts::At { computer: "key-of-studio".into(), standing };
//! let orders = artifacts.handle(Event::Is(at), now);
//! let [Order::Ask { number: reviews, .. }, Order::Ask { number: made, .. }] = orders[..] else {
//!     panic!("it asks for both lists")
//! };
//!
//! let answer = br#"{"reviews": [], "nextCursor": null}"#;
//! artifacts.handle(Event::Answered(reviews, Came::Body(answer.to_vec())), now);
//! let answer = br#"{"items": [{"artifact_id": "art_00000001", "title": "Beds.png", "kind": "file",
//!     "mime": "image/png", "byte_count": 412000, "sealed": true, "created_at": 5}], "nextCursor": null}"#;
//! artifacts.handle(Event::Answered(made, Came::Body(answer.to_vec())), now);
//! let page = artifacts.page().expect("it's open");
//! assert_eq!((page.phase, page.count), (Phase::Read, 1));
//! assert_eq!(page.recent[0].kind, Kind::Picture);
//! assert_eq!(artifacts.wake_at(), Some(31_000));
//! ```
//!
//! # The rules in short
//!
//! - **Both lists are read at the same time,** when the person comes to them and 30 seconds after the last reading. Nothing is read, and
//!   nobody waits for an answer, while they look at something else.
//! - **The first page takes the place of the first page.** The older ones stay below it if its last row is one of those that are here.
//!   Otherwise there could be a hole between the two, and they go.
//! - **Nothing is shown before both lists have had their first end.** Then one that has failed holds up nothing.
//! - **A computer that doesn't have the lists for this phone has no tab,** until a new session says otherwise.
//! - **What was seen** is the newest answer that stood on the page of the notes, in the time of the computer. It's kept by the Fonso and
//!   the review, because the two move together.
//! - **An answer to an older review can stay unnoticed:** the computer orders the reviews by when they were begun, so only those on the
//!   first page are read again.
//!
//! # The way through the crate
//!
//! `events` is what goes in and out, and `page` the finished page with its rows. `machine` has the events and the questions, `list` one list
//! that is put together from its pages, `reply` what a computer says about an artifact, `kind` the kinds and short types, and `seen` what
//! the person has seen. `limits` has every number. How a review is read stands in `phone-notes`.

mod events;
mod kind;
mod limits;
mod list;
mod machine;
mod page;
mod reply;
mod seen;

pub use events::{Came, Event, Number, OnTheScreen, Order, Standing, Whereabouts};
pub use kind::{Kind, ShortType};
pub use limits::ROOM;
pub use machine::{ARTIFACTS, Artifacts, REVIEWS};
pub use page::{About, Opens, Page, Phase, Row, WithoutNotes};
/// What opens an artifact.
pub use phone_documents::Opening;
/// The types of the crates below that the rows and the events are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis, QuestionId};
/// What a review and its document are called.
pub use phone_notes::{Document, ReviewId};
