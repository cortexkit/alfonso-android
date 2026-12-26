//! What every Fonso knows about the person: the full name, what Fonsos call them, pronouns, how technical they are, how long replies
//! are, the time zone, and what they know in each workspace or project.
//!
//! There is **one profile for all computers.** Each computer has a copy, and they tell each other of changes. So it's read from whichever
//! computer answers, and a change goes to one of them. **No line ever shows a value that no computer has said,** except the one that
//! is being saved, and that one is marked.
//!
//! The crate has no connection, clock, thread or file, and no sentences either. There's one [`Profile`] for the whole life of the app,
//! not only for its page: [`Profile::technical`] decides what the app itself shows.
//!
//! ```
//! use phone_profile::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let session = Session { number: 1, reads: true, saves: true, lists: true };
//! let mut profile = Profile::new(None);
//! let _ = profile.handle(Event::Computers(vec![Computer { key: studio, session: Some(session) }]));
//!
//! let orders = profile.handle(Event::Look);
//! let [Order::Ask { id, .. }] = orders[..] else { panic!("one question") };
//! let answer = br#"{"token": "u1:a", "unchanged": false, "user": {"computer_savviness": 3}, "expertise": []}"#;
//! let orders = profile.handle(Event::Heard(id, Came::Answer(answer)));
//! assert!(matches!(orders[..], [Order::Keep(Some(_))]));
//! assert_eq!(profile.technical(), Some(Technical::Hacker));
//!
//! let orders = profile.handle(Event::Save(SaveId(7), Change::Name("Mira Example".into())));
//! let [Order::Save(call)] = &orders[..] else { panic!("it goes out") };
//! assert_eq!(call.params, r#"{"field":"name","request_key":"0000000000000007","value":"Mira Example"}"#);
//! let name = profile.page().lines.unwrap().name;
//! assert_eq!((name.value, name.is_saving), (Value::Is { value: "Mira Example".into() }, true));
//!
//! // The computer answers with the whole profile.
//! let answer = br#"{"token": "u1:b", "unchanged": false, "user": {"name": "Mira Example"}, "expertise": []}"#;
//! let _ = profile.handle(Event::Ended(SaveId(7), End::Answer(answer)));
//! assert_eq!(profile.page().saved.unwrap().end, SavedEnd::Done);
//! // Another device has cleared the level meanwhile.
//! assert_eq!(profile.technical(), None);
//! ```
//!
//! # The rules in short
//!
//! - **One computer after the other is asked until one answers,** and the one that answered last comes first. The others may hear of a
//!   change a little later, and what was just saved would seem to jump back.
//! - **A change leaves once,** with one key for one tap on "Save", and only one is under way at a time.
//! - **After a lost answer the same computer is read again,** without a token. If it has the value, it's saved. If not,
//!   nobody can say whether it was, because another device can have changed the same line since: [`SavedEnd::NotConfirmed`].
//! - **A reading that began before a save doesn't count,** because its answer could be without the change.
//! - **What couldn't be read is said, and asked for again.** [`Page::not_read`] and [`Known::not_read`] name the computers that are there
//!   and have brought nothing, until an answer comes.
//! - **A line about a workspace or a project goes to a computer that has it.** Another one would refuse it. So each computer is asked for
//!   its own, and one that several have stands there once, by its id.
//!
//! # What the caller has to do
//!
//! 1. Make the [`Profile`] with the bytes that were kept, and send [`Event::Computers`] at the start and whenever a computer, its session
//!    or its offers change. **Not before the paired computers are known:** an empty list means that none is paired, and the profile
//!    is forgotten.
//! 2. Send [`Event::Look`] at the start, when the app comes to the front and when the page is opened.
//! 3. Do every [`Order`], and bring back exactly one [`Event::Heard`] or [`Event::Ended`] for each question and save. A save is a tap of
//!    `phone-changes`, whose end comes back with the computer's answer, unread.
//! 4. Show [`Profile::page`], [`Profile::known`] and what depends on [`Profile::technical`] after each event, when they differ.
//! 5. Ask [`What::problem`] for each letter that is typed.
//! 6. When [`Profile::wants_again`] says yes, send [`Event::Again`] after a pause, for as long as somebody looks at the page.
//! 7. Keep all of it out of every log. The `Debug` of [`Change`], [`Call`], [`Came`] and [`End`] has none of the person's words, and
//!    that of the pages has.
//!
//! # The way through the crate
//!
//! `fields` has the lines of the profile and what may stand there. `events` and `page` are what goes in and out, `read` reads the answers
//! and what was kept, and `machine` decides whom to ask, where a change goes and what became of it.

mod events;
mod fields;
mod machine;
mod page;
mod read;

pub use events::{AskId, Call, Came, Computer, End, Event, Order, Question, SaveId, Session};
pub use fields::{Change, Problem, ReplyLength, Scope, ScopeKind, Technical, What};
pub use machine::Profile;
pub use page::{Known, Line, Lines, Locked, Page, Place, Saved, SavedEnd, Value};

/// What a computer is.
pub use phone_merge::ComputerKey;
