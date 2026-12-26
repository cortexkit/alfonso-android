//! What this phone may use on a computer: each service of the computer, its groups, and each single thing with "On", "Off" or why it
//! isn't there. Only to read: it's changed at a computer.
//!
//! Connected Devices, the service `callosum`, decides about it and answers for itself. The page asks it when it opens, and again
//! whenever its watch says that something has changed.
//!
//! The crate has no connection, clock, thread or file, and no sentences either. There's one [`Reach`] for the whole life of the app.
//!
//! ```
//! use phone_reach::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let session = Some(Session { number: 1, reads: true });
//! let mut reach = Reach::new();
//! let _ = reach.handle(Event::Computers(vec![Computer { key: studio.clone(), session }]));
//!
//! let orders = reach.handle(Event::Open(studio.clone()));
//! let [Order::Watch(_), Order::Ask { id, .. }] = orders[..] else { panic!("a watch and a question") };
//! let answer = br#"{"modules": [{"module": "notes", "display_name": "Notes", "state": "on", "view_only": true, "groups": [],
//!     "operations": [{"name": "search", "surface": "tool", "title": "Search notes", "state": "on", "requires": []}]}]}"#;
//! let _ = reach.handle(Event::Heard(id, Came::Answer(answer), 1_000));
//! let row = &reach.page().unwrap().services.unwrap()[0];
//! assert_eq!(row.stands, Some(Stands::ViewOnly));
//! assert_eq!(reach.service("notes").unwrap().things[0].is, Is::On);
//!
//! // Somebody has switched it off at a computer.
//! let orders = reach.handle(Event::Changed(studio));
//! let [Order::Ask { id, .. }] = orders[..] else { panic!("one question") };
//! let _ = reach.handle(Event::Heard(id, Came::Answer(br#"{"modules": []}"#), 2_000));
//! let page = reach.service("notes").unwrap();
//! assert_eq!((page.is_gone, page.title), (true, Some(Title::Words("Notes".into()))));
//! ```
//!
//! # The rules in short
//!
//! - **A notice only says that something has changed.** Everything on the pages comes from the answer to a question.
//! - **One reading at a time.** What changes during one leads to one more, however many notices there were.
//! - **The last answer stays** when a later one doesn't come, with the moment at which it came and the reason.
//! - **A word that this version doesn't know is never read as "On" or "Off".**
//! - **A visit begins empty.** The pages of a computer, its services and their groups are one visit and share its answer.
//!
//! # What the caller has to do
//!
//! 1. Send [`Event::Computers`] at the start and whenever a computer, its session or its offers change.
//! 2. Send [`Event::Open`] when the first page of a computer opens, also by a link from the sentence that something "isn't allowed from
//!    this phone", and [`Event::Close`] when its last one closes. Moving between them needs nothing.
//! 3. Do every [`Order`], and bring back exactly one [`Event::Heard`] for each question.
//! 4. Show [`Reach::page`], [`Reach::service`] or [`Reach::group`] after each event, when it differs from the last one.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `answer` reads an answer once and makes all rows of it, and `machine` decides when the
//! computer is asked.

mod answer;
mod events;
mod machine;
mod page;

pub use events::{AskId, Came, Computer, Event, Order, READ, Session, WATCH};
pub use machine::Reach;
pub use page::{
    Because, GroupPage, GroupRow, Is, Page, Reading, ServicePage, ServiceRow, Stands, Thing, Title,
    Trouble,
};

/// What a computer is, and a moment in Unix milliseconds.
pub use phone_merge::{ComputerKey, Millis};
