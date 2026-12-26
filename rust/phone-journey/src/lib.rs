//! Moving a Fonso to another of the person's computers, with its chats, its memory and its settings.
//!
//! A Fonso is an AI partner that lives on one computer. This crate decides about everything in the tab "Setup" that belongs to such a move:
//! the row and its sheet with the computers, the start, the card with the steps, "Stop the move", and how it ends. The computers do the
//! work. The one that the Fonso leaves asks the person whether it's them, before it starts or stops anything.
//!
//! **Three promises:**
//!
//! 1. **One tap starts at most one move, and none starts without a tap.** Each tap leaves this crate once. After a lost answer nothing goes
//!    out again: the list of moves at the computer says by the key of the request what has become of it. As long as the first request could
//!    still arrive, there's no second one, and after that the next tap for the same computer has the same key.
//! 2. **The page never says where the Fonso is, or that the move can still be stopped, unless the computers say so now.** From the moment
//!    at which the other computer could have taken the Fonso, only the place of the Fonso decides about that. When that isn't certain, or
//!    when the computer that it leaves doesn't answer, there's no mark on the present step, no button and no sentence in its place.
//! 3. **Before the person taps, they have seen what it costs them:** that the other computer isn't connected, that this phone can't reach
//!    the Fonso there, or that something waits there. The tap names what was on the screen by a [`Stamp`], and does nothing when that has
//!    changed.
//!
//! The crate has no connection, clock, thread, storage or sentence. There's one [`Journey`] for the whole life of the app. It takes an
//! [`Event`] with the time and gives [`Order`]s; what the screen shows is its [`Page`].
//!
//! ```
//! use phone_journey::*;
//! use phone_views::{Now, Reach, WhereNow};
//!
//! let now = |steady| Now { steady, real: 1_800_000_000_000 + steady };
//! let computer = |name: &str, member: &str| Computer {
//!     key: name.into(),
//!     name: std::sync::Arc::new(phone_views::ComputerName { name: name.into(), mark: None }),
//!     member: Some(member.into()), reach: Reach::Answering, session: Some(1), moves: Some(true), stops: true,
//! };
//! let mut journey = Journey::new();
//! let computers = vec![computer("studio", "aa"), computer("home-pc", "bb")];
//! journey.handle(Event::Computers(computers), now(0));
//! journey.handle(Event::Kept("studio".into(), None), now(0));
//!
//! // Juniper lives on studio. The person opens the page and the sheet, and the list is read.
//! let at_home = WhereNow { on: Some("aa".into()), moves: None };
//! let juniper = Fonso { on: Some("studio".into()), now: at_home, changes_harness: false };
//! journey.handle(Event::Open("juniper".into()), now(0));
//! journey.handle(Event::Fonso(Some(juniper)), now(0));
//! journey.handle(Event::Shown(true), now(0));
//! assert_eq!(journey.page().unwrap().row, Some(Row { can_open: true }));
//! let orders = journey.handle(Event::OpenSheet, now(10));
//! let [Order::Ask { id, .. }] = &orders[..] else { panic!("the computers are asked for") };
//! let answer = br#"{"targets": [{"box": "aa", "name": "studio", "can_take": true, "reasons": []},
//!     {"box": "bb", "name": "home-pc", "can_take": true, "reasons": []}]}"#;
//! journey.handle(Event::Read(*id, Came::Answer(answer.to_vec())), now(20));
//!
//! // home-pc is chosen, and nothing speaks against it. The tap goes out once, behind the line that keeps its key.
//! let picked = journey.page().unwrap().sheet.unwrap().picked.unwrap();
//! assert_eq!((&*picked.member, picked.can_start), ("bb", true));
//! let tap = Event::Start { stamp: picked.stamp, key: "a key that nobody has used".into() };
//! let orders = journey.handle(tap.clone(), now(30));
//! assert!(matches!(&orders[..], [Order::Keep(..), Order::Tap { call, .. }] if call.operation == "agent.move"));
//! assert_eq!(journey.handle(tap, now(31)), []);
//! ```
//!
//! # When something is read
//!
//! | When | What |
//! |---|---|
//! | the sheet opens, "Try again", or the chosen computer isn't there any more | the computers that can take the Fonso |
//! | a move is followed, and the person sees the page | its state, every two seconds |
//! | the Fonso is being handed over | the same at the computer that gets it, to see whether that one is stuck |
//! | a computer says that the Fonso moves, there's a new session with its computer, or a start was refused because it moves already | the list of moves, once |
//! | the answer to a start was lost | the list of moves, at once, every 15 seconds, and once when the request can't arrive any more |
//! | nobody sees the page | nothing |
//!
//! # The rules in short
//!
//! - **What the computer that the Fonso leaves says about the move counts.** If this phone isn't paired with it, the card has only its title.
//!   The one that gets the Fonso is believed in one thing: that it's stuck with it.
//! - **The end of a move is shown** when the person has seen it running since they opened the page. An older one is no news.
//! - **A start or a stop without an end is kept** beyond the end of the app, with its key, its target and its time.
//! - **While one move runs, no other one can be chosen,** also not the one to another harness.
//!
//! # What the caller has to do
//!
//! 1. Give the computers and the Fonso of the page whenever they are different, before anything else that has happened.
//! 2. Do each [`Order`] once and in their order, and bring exactly one end for each question and each tap. No tap leaves when the
//!    [`Order::Keep`] in front of it couldn't be done.
//! 3. Send [`Event::Tick`] at [`Journey::wake_at`].
//! 4. Compare [`Journey::page`] after each event, and show it if it's another one.
//! 5. Keep pages, orders and events out of every log: they hold names and keys.
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `read` understands the answers of the computers. `taps` are the starts and stops until
//! their end is certain, `follow` is the move with its card, and `machine` joins them. `limits` says how often and how long.

mod events;
mod follow;
mod limits;
mod machine;
mod page;
mod read;
mod taps;

pub use events::{
    ABORT, AskId, Call, Came, Computer, End, Event, Fonso, MOVE, MOVES, Order, STATUS, Stamp,
    TARGETS, TapId,
};
pub use limits::{LEAVES, LIVES, ROOM};
pub use machine::Journey;
pub use page::*;
