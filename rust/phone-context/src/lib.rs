//! What fills the context of a chat, the summary under way, and what each step has kept of the prompt's cache.
//!
//! A chat costs money and has an end. The tab "Context" behind it shows why. **Every number here is one that a computer has
//! reported, or is made of such numbers. What wasn't reported isn't there, never 0, and an estimate says that it's one.**
//!
//! Two services know it: the Spending Tracker (`astrocyte`) the steps, and Magic Context (`magic-context`) the rest. A computer
//! can have only one of them.
//!
//! The crate has no connection, clock, thread or file, and no sentences: what comes out are codes, moments and numbers. Its caller
//! works like this:
//!
//! 1. Keep one [`Contexts`]. Tell it which computers have a [session](Event::Session), when the tab of a Fonso
//!    [comes to the front](Event::Open) and when it [leaves](Event::Left), and when the panel of a creature
//!    [opens](Event::PanelOpened).
//! 2. Do the [`Order`]s that each event leads to, and report what becomes of them.
//! 3. Send a [`Tick`](Event::Tick) at the moment that [`wake_at`](Contexts::wake_at) names.
//! 4. Whenever the screen has time, give it what [`take`](Contexts::take) and [`take_panel`](Contexts::take_panel) have.
//!
//! ```
//! use phone_context::{Address, ComputerId, Contexts, Event, Now, Order};
//!
//! let mut contexts = Contexts::new();
//! let now = Now { steady: 0, real: 1_700_000_000_000 };
//! let computer = ComputerId(1);
//! contexts.handle(now, Event::Session { computer, session: Some(7), steps_summary: false });
//! let at = Some(Address { computer, harness: "pi".into(), session: "s1".into() });
//! let out = contexts.handle(now, Event::Open { fonso: "ag_fay".into(), at });
//! // The watch goes first, so that no step is lost between it and the reading.
//! assert!(matches!(&out.orders[0], Order::Watch { call, .. } if call.operation == "usage.steps.subscribe"));
//! // The tab has left. Nothing goes on.
//! contexts.handle(now, Event::Left);
//! assert_eq!(contexts.wake_at(), None);
//! ```
//!
//! # The rules in short
//!
//! - **The steps come on two ways and are joined by their ids:** the older ones, the newest 200 of them first, and the live feed,
//!   which sends a step again whenever something about it has changed. The last word counts.
//! - **The way back to the first recorded step** goes in pages of 500, and only while the person scrolls: each page needs a
//!   [word from the screen](Event::NearTheEnd). Nothing is read in advance. [`Facts::older`] is what the foot of the list says.
//! - **Nothing is missing without the page saying so:** [`Facts::older`], [`Facts::whole_down_to`], [`Facts::undated`] and
//!   [`Facts::unreadable`]. When the feed doesn't have the phone's place any more, everything is read as at first. If that doesn't
//!   reach down to what was here, the steps from before go.
//! - **All steps that were read stay while the tab is in front.** Going back ends at a hundred thousand. When the tab is left, only
//!   the newest thousand stay, and then there are [older ones](Older::Exist) again.
//! - **Only the tab in front reads.** One that leaves ends its readings and watches, in whatever state it is. The panel gets
//!   exactly one reading.
//! - **What a computer doesn't offer isn't asked for again** until its next session. What Magic Context can't do for one chat is asked
//!   for again when the tab comes to the front anew. Everything else is tried again, less and less often.
//! - **A chat that Magic Context only starts with its next message** says so, and isn't asked about again by itself: only after a
//!   new step, a notice about the chat, a [pull](Event::Pulled), or when the tab comes to the front anew.
//! - **One new step is one change** of the list, however long that is.

mod contexts;
mod events;
mod follow;
mod held;
mod json;
mod managed;
mod rows;
mod turn;
mod wire;

pub use contexts::Contexts;
pub use events::{
    Address, Call, ComputerId, Event, Failure, Millis, Now, Number, Order, Output, Session,
};
pub use rows::{
    Bar, Batch, Breakdown, Cache, Cause, Dropped, Facts, Fate, Fills, NoSteps, Older, OtherModel,
    PanelFills, Part, PartRow, Progress, Rebuilt, RebuiltFor, Rows, Share, StepKey, StepRow,
    StepsStand, Stretch, Summary, SummaryStands, Tokens, Verdict, WindowFrom,
};

/// The types of the crate below that the rows and orders are made of.
pub use phone_merge::{Change, FonsoId, Keyed};
