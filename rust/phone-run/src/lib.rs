//! How a consult or a campaign ran, as a picture from top to bottom.
//!
//! A consult asks several models the same thing; a campaign plans work and gives it to several workers. Both have many steps that
//! hang on each other. This crate takes what the computer says about them (`work.graph`, `work.graph_watch`) and gives a page:
//! cards, lines and grounds with their places. **The picture never says that something is done or runs if its computer hasn't
//! said so, it's the same picture as on the iPhone, and it doesn't jump under the finger.**
//!
//! It has no connection, clock or thread, and no sentences either: what comes out are codes, moments, numbers and the words of
//! whoever has started the run. Its caller works like this:
//!
//! 1. Keep one [`Run`] while its page is on the way back or in front. Nothing of it is stored.
//! 2. Whatever happens, call [`Run::handle`] with the [`Event`] and the time, on a thread that may take its time: a new answer is
//!    read and arranged there. Do the [`Order`]s in their order, and send [`Event::Tick`] when [`Run::wake_at`] has come.
//! 3. Take [`Run::page`] and give it to the screen if it's another one than before.
//! 4. On the screen, open at [`Picture::opens`]. When a new picture takes the place of another one, move the screen by
//!    [`Picture::moved_since`] in the same frame. Draw what [`Picture::seen`] names, and offer "What's running" while
//!    [`Picture::offers_whats_running`].
//!
//! ```
//! use phone_run::{Event, Opens, Order, Run, State};
//!
//! let mut run = Run::new("ct_1");
//! run.handle(Event::SessionUp, 0);
//! let orders = run.handle(Event::InFront(true), 10);
//! let [Order::Watch { number, operation: "work.graph_watch", .. }] = orders[..] else { panic!() };
//! let body = br#"{"frame":"snapshot","digest":"d1","body":{"id":"ct_1","kind":"consult","title":"Is it safe?",
//!     "state":"running","version":"v1","nodes":[
//!         {"id":"g","kind":"gather","label":"Gather","state":"done","parents":[]},
//!         {"id":"s","kind":"seat","label":"Seat 1","state":"running","parents":["g"]}]}}"#;
//! run.handle(Event::Notice { number, body: body.to_vec() }, 90);
//! let shown = run.page().shown.unwrap();
//! assert_eq!((shown.whole.done, shown.whole.steps), (1, 2));
//! assert_eq!(shown.picture.opens, Opens::Card { card: 1 });
//! assert_eq!(shown.picture.cards[1].state, State::Running);
//! ```
//!
//! # The rules in short
//!
//! - **What a state means is the computer's word.** A word that this version of the app doesn't know is
//!   [`Unknown`](State::Unknown). What a worker does now, times, model names and chats are read by the same rules as in the list of
//!   the work that a Fonso, the AI partner who has started the run, has given away ([`phone_details::Worker`]).
//! - **A watch brings the picture,** and only when it has changed. A large one is only named, and read by itself then: at once the
//!   first time, and afterwards with a pause that grows with the answer, so that the readings never take more than about 10 KB a
//!   second. A computer without the watch is asked every three seconds, with the same pause, until the run is over.
//! - **A picture that is there stays** when something goes wrong, and [`Stands`] says that it may be old.
//! - **The arrangement is the iPhone's.** `layout` has it, `grounds` the common grounds, and `places` the sizes, which are smaller
//!   here.
//! - **While a finger is on the picture a new one waits,** for two seconds at most.
//!
//! Titles, names and reasons are private texts. The `Debug` of a page and of most events shows them, so neither belongs in a log.

mod answer;
mod events;
mod grounds;
mod layout;
mod picture;
mod places;
mod rows;
mod run;
mod tiles;

pub use events::{Event, Number, Order, Over, Page, Shown, Stands};
pub use picture::{Ground, Line, Opens, Picture};
pub use places::{Point, Rect};
pub use rows::{Card, Detail, RunKind, State, StepKind, Whole, Why};
pub use run::Run;
pub use tiles::{Seen, Tiles};

/// The types of the crates below that a page is made of.
pub use phone_details::{ModelName, OwnWords, Transcript, WorkTime};
/// As above.
pub use phone_link::{Millis, Refusal, WatchEnd};

fn number(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}
