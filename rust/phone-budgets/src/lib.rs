//! What was really spent on all computers of a person, today and this month, and against which limit.
//!
//! On each computer a service called Spending Tracker counts what is charged for: keys, gateways, prepaid credit. The Trackers
//! tell each other their totals, so **the reply of one computer says what all of them have spent.** This crate asks all of them,
//! takes the one reply that is the newest, and makes finished rows of it. The page is only to look at: limits are changed on a
//! computer.
//!
//! Three mistakes would be bad: an amount that nobody has reported looks like $0, amounts of two computers are added up and count
//! something twice, and old numbers look like new ones.
//!
//! The crate has no connection, clock, thread or file, and no sentences either: what comes out are codes, moments, numbers and
//! names. There's one [`Budgets`] for the whole life of the app.
//!
//! ```
//! use phone_budgets::*;
//!
//! let studio = ComputerKey::from("the key of studio");
//! let mut budgets = Budgets::new();
//! let computer = Computer { key: studio.clone(), name: "studio".into(), machine: None, has_small_answers: false };
//! let _ = budgets.on(Event::Computers(vec![computer]), Now { steady: 0, real: 0 });
//!
//! // The page opens: every computer is asked and watched.
//! let output = budgets.on(Event::Front(true), Now { steady: 0, real: 0 });
//! let [Order::Ask { number, operation, .. }, Order::Watch { .. }] = &output.orders[..] else { panic!("two orders") };
//! assert_eq!(*operation, "spend.limits.status");
//!
//! let day = r#"{"priced_nanos": 9000000000, "held_nanos": 0, "estimated_nanos": 0, "limit_nanos": 10000000000, "reached": false}"#;
//! let answer = format!(r#"{{"time_zone": "UTC", "at_limit": "refuse", "synced_at_ms": 900, "status_revision": 1,
//!     "overall": {{"day": {day}, "month": {day}}}, "alfonso_default": {{}}, "alfonso": {{}}, "project": {{}}, "sign_in": {{}},
//!     "unresolved_unmatched_metered_calls": 0}}"#);
//! let _ = budgets.on(Event::Ended(*number, End::Answer(answer.into())), Now { steady: 50, real: 1_000 });
//!
//! let shown = budgets.page(1_000).shown.unwrap();
//! assert_eq!((shown.read_at, shown.synced_at), (1_000, Some(900)));
//! let overall = shown.rows.iter().find(|row| row.what == What::Overall).unwrap();
//! let today = overall.amounts.unwrap().today;
//! assert_eq!(today.spent, Some(9_000_000_000));
//! assert_eq!(today.bar, Some(Bar { filled: 900, tone: Tone::Amber }));
//! ```
//!
//! # The rules in short
//!
//! - **One reply is on the page, whole.** It's the one of the computer that was synced last. Of equals it's the one of a computer
//!   that still answers, and then of the one that was paired first. Its age stands beside it.
//! - **The only sum made here is that of the three parts of one amount:** charged, held and estimated. No reply says it as one
//!   number.
//! - **What nobody has reported is `None`.** A Fonso that the app knows and the Tracker doesn't mention has no amounts.
//! - **A limit is reached while the amount fills it.** The Tracker's own `reached` also says that something was refused or asked
//!   earlier in the same day or month, and stays when there is room again, so it isn't used for what stands there now.
//! - **A status that can't be read as a whole isn't shown at all,** so no spending vanishes unsaid. Only the rules for generated
//!   media, the keys without a known payer and the differences between computers are read one by one.
//! - **A check belongs to a Fonso, a project and a computer together.** When one of them changes, the old answer is gone at once.
//! - **A balance stands beside a limit only if both are of the same period.**
//! - **An id is never a name.** Whoever has no name has `None`.
//!
//! # When something is read
//!
//! Only while the page is in front. Then all computers are asked at once, and a watch is opened at each. After a notice its
//! computer is asked again, at most every 15 seconds, and every 60 seconds while its watch doesn't stand or its last answer
//! didn't come, also that about the limits reached or the check. The limits reached are read from the one computer whose reply counts, after each of its replies, from where the
//! last reading ended.
//!
//! # What the caller has to do
//!
//! 1. Say the paired computers and the names whenever they change, and which approvals wait: [`Event::Computers`] to
//!    [`Event::Cards`].
//! 2. Say when the page comes to the front and when not, when it's left, and when a computer has a new session.
//! 3. Carry out every [`Order`] and bring each question back once with [`Event::Ended`], also when nothing has come. A computer
//!    without a session is waited for as long as the order says.
//! 4. Say [`Event::Tick`] at [`Budgets::wake_at`].
//! 5. Make the shown page anew after each event, and at [`Shown::changes_at`].
//! 6. Keep rows and answers out of every log. [`Unexpected`] is made for it.
//!
//! # The way through the crate
//!
//! `wire` reads the answers. `budgets` holds everything and decides what is asked and which reply counts, `history` gathers the
//! limits reached, `lists` reads the names from the lists of two other services, `media` knows the rules for generated media, `names` has the names, and `view` makes the pages of `rows`.

mod budgets;
mod events;
mod history;
mod limits;
mod lists;
mod media;
mod names;
mod rows;
mod view;
mod wire;
mod words;

pub use budgets::Budgets;
pub use events::*;
pub use lists::*;
pub use rows::*;
pub use wire::Unexpected;

/// The types of the crate below that the rows are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis};

/// The service that every [`Order`] is for.
pub use phone_wire::services::ASTROCYTE;
