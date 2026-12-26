//! A person's notes on one document, from the first letter to the Fonso's answer.
//!
//! A Fonso, the AI partner that works on the person's computer, shows a plan. The person marks a passage on the phone,
//! writes "Two weeks, not three" beside it, and sends all their notes at once. The Fonso answers each one. [`Notes`]
//! decides everything about it: which review of the computer belongs to the document, what is a draft and what is sent,
//! what is repeated, and where each passage stands in the version that is shown now.
//!
//! **No word that somebody has typed is ever lost, nothing is sent twice, and nothing claims to be sent that isn't.** And a
//! note never hangs on a place that is only similar.
//!
//! It's a state machine without a connection, a clock, a thread or a file. There is one for each document, whichever way
//! it was opened. On the computer the notes of one document are a *review*, and what goes out at once is a *set*.
//!
//! # How it's used
//!
//! The caller begins with what was kept, calls [`Notes::handle`] with each [`Event`] and the time, does the [`Action`]s in
//! their order, and hands what [`Output::changed`] names to the screen. It waits for the next event at most until
//! [`Notes::wake_at`], and then sends [`Event::Tick`].
//!
//! ```
//! use phone_notes::*;
//!
//! let plan = "# Harbor\n\nWe ship in three weeks.\n";
//! let version = "f1".repeat(32);
//! let now = 0;
//! let document = Document::File { fonso: "agent_juniper".into(), path: "/plans/harbor.md".to_owned() };
//! let opening = Opening { document, written: None, reviews: Vec::new() };
//! let (mut notes, _) = Notes::begin(opening, now);
//! notes.handle(Event::Open { review: None }, now);
//! notes.handle(Event::Text(Text::new(&*version, plan)), now);
//!
//! // The person marks "three weeks" and writes beside it. Half a second later it's kept.
//! let id = DraftId::from("a random id");
//! let on = On::Passage(21..32);
//! let begin = Event::Begin { id: id.clone(), kind: Writes::Comment, on, version: version.as_str().into() };
//! notes.handle(begin, now);
//! let words = Field::Words(NoteKey::of(&id));
//! notes.handle(Event::Typed { field: words, edition: 0, text: "Two weeks, not three".to_owned() }, now);
//! assert_eq!(notes.page().bar.to_send.notes, 1);
//! assert_eq!(notes.wake_at(), Some(500));
//!
//! // "Send". The set is on the storage first.
//! let output = notes.handle(Event::Send("a random number".into()), now);
//! let [Action::Write(write)] = &output.actions[..] else {
//!     panic!("nothing leaves before it's written down");
//! };
//! assert_eq!(notes.page().bar.way, Some(Way::Sending));
//! notes.handle(Event::Stored(write.number), now);
//!
//! // Its computer is there. First it's asked for earlier notes, so that no second review begins beside another one.
//! let here = Event::Computer { computer: "key-of-studio".into(), standing: Standing::Here };
//! let output = notes.handle(here, now);
//! let [Action::Call(list)] = &output.actions[..] else {
//!     panic!("it asks");
//! };
//! assert_eq!(list.request.operation(), "review.list");
//! let none = CallEnd::Answered(br#"{"reviews": [], "nextCursor": null}"#.to_vec());
//! let output = notes.handle(Event::Ended(list.number, none), now);
//! let [Action::Write(write)] = &output.actions[..] else {
//!     panic!("the call is written down, too, and from now on it never changes");
//! };
//! let output = notes.handle(Event::Stored(write.number), now);
//! let [Action::Call(create)] = &output.actions[..] else {
//!     panic!("now it goes");
//! };
//! assert_eq!(create.request.operation(), "review.create");
//! assert!(create.request.is_change());
//! ```
//!
//! # The rules in short
//!
//! - **A set is on the storage before anything of it leaves,** and its call before the call leaves. From then on it's only
//!   ever repeated byte for byte. The computer knows its number for good, also after the Fonso has moved, so there is no
//!   last try.
//! - **Sets go strictly one after the other.** Drafts can be written meanwhile, and "Send" is always taken.
//! - **A set is taken or refused as a whole.** When it's refused, everything in it is a draft again, and the part that is
//!   wrong says so.
//! - **A doubt stays.** After a try whose end nobody knows, no "it didn't run" and no foreign refusal makes it unsent.
//! - **A set leaves the record only when the kept review shows it,** and that review is on the storage.
//! - **A passage is found by its quote and what stands around it,** in exactly one place or not at all. Only where this
//!   phone itself has marked it, in that very version, its own place counts.
//! - **A draft is looked for by what was marked,** never by what it was found as in between.
//! - **The review's order decides, not the order of arrival.**
//! - **There is one count of the notes,** and it has those that aren't in this version.
//!
//! # What the caller has to do
//!
//! 1. **At the start of the app** look at each record of [`Change::Written`] with [`Record::unsent`]. A document with
//!    something [on its way](Unsent::on_their_way) gets its machine at once, without a page. The others get one when they
//!    are opened. Never have two for the same [`Document`].
//! 2. **Say which computer runs the Fonso** ([`Event::Computer`]), at once and whenever it changes, for each new session, and
//!    while the Fonso moves. For an attachment it's the Fonso that has asked the question.
//! 3. **Opening:** [`Event::Open`], and [`Event::Text`] when the document is there and for each newer version that is shown.
//!    From an alert or a question with a review, first ask with [`FromReview::request`], take the document from
//!    [`FromReview::read`], begin or find its machine, and give it the [`FromReview`] with `Open`. Without a network,
//!    [`FromReview::kept`] does the same with the kept record.
//! 4. **Do the actions in their order.** Store each [`Write`] in the order given, one after the other. Send a
//!    [`Call`] once, with a deadline, byte for byte. One that [changes something](Request::is_change) goes among the other
//!    changes of its computer.
//! 5. **Say where the Fonso is** when [`Action::AskPlace`] wants it: ask `agent.where_many` from that moment on, and answer
//!    with one [`Event::Place`]. How the computer stands still comes as [`Event::Computer`]. For
//!    [`CannotOpen::Gone`] it's the same: only the computer that runs the Fonso can say it.
//! 6. **Give each typed letter** as [`Event::Typed`]. What is in a set can't be changed any more, so the sheet closes before
//!    "Send". A screen takes the words out of a [`Row`] only when it opens the sheet.
//! 7. **A question's answer with notes:** send [`Event::Verdict`] and wait for [`Action::HandOver`] or
//!    [`Action::VerdictStays`]. Put [`HandOver`](Action::HandOver)'s JSON into the answer as `reviewRound`, and say its end
//!    with [`Event::VerdictEnded`], also when it was never sent. A [`Way::Unsure`] after a start wants the same, once the
//!    question was read ([`Notes::unsure`]): it's still [`Open`](VerdictEnd::Open), or
//!    [`Over`](VerdictEnd::Over). The review decides then.
//! 8. **Say when nobody looks:** [`Event::Shown`] when the app goes to the back or something covers the page, and
//!    [`Event::Close`] at its end. Let go of the machine when [`Notes::is_over`] says yes.
//! 9. **Say [`Event::Saw`]** when the person has opened a note, and again when something new comes while it's open.
//! 10. **Make up the ids at random:** [`DraftId`] and [`SetNumber`] must never come twice.
//! 11. **An earlier version** ([`Page::versions`]) opens as a sheet of its own. [`Notes::sheet`] gives everything that it needs
//!     as one value for another thread: load what [`Sheet::copy`] names, have it checked by [`Sheet::check`], and draw
//!     [`Sheet::as_it_was`] or [`changes_since`]. When the version is the one that is shown, nothing is loaded. Keep the text
//!     in memory while the document is open. Without a text, the sheet shows [`Version::notes`] and the reason.
//! 12. **Keep the records apart:** what the person has written is no cache. The state of a review may be thrown away.
//!
//! The texts here are private: [`Event`] and [`Page`] show them in `Debug`, so neither belongs in a log. [`Action`] shows
//! them only in [`Action::HandOver`].
//!
//! # What a refusal of a set means
//!
//! | The computer says | Then |
//! |---|---|
//! | that the thing isn't there or that the Fonso has left, as `review_not_found`, `agent_move_released` or `agent_held_elsewhere` ([`OnAMove`](phone_wire::OnAMove)), at the first try | nothing yet. First it's asked where the Fonso is ([`Action::AskPlace`]). If it's on another computer, the same goes there. Only when the one that runs the Fonso has said "not found", and the Fonso hasn't moved since before that request, it's over. When that isn't known yet, the same goes once more at once |
//! | `agent_move_frozen`, `session_moving`, `provider_unavailable`, `fed_target_unavailable`, `store_busy`, `class: transient`, or anything while the Fonso moves | the same once more, after a pause that grows to five minutes, or at the next session |
//! | something about the content, as `too_large`, `note_not_found`, `invalid_state` | it's over, and the [`Problem`] stands at the part that it's about |
//! | anything else at the first try, also that the way there [carries no call so long](Refusal::too_long_for_the_way) | it's over |
//! | anything else after a try in doubt | the same once more: whoever says it may not know that the first try has arrived |
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `anchor` makes and finds passages. `review` is what a computer tells, `wire`
//! how it's asked, and `opening` the way in from a review, and `place` what happens when a
//! computer says that something isn't there. `written` is what the person has written, `held` a review as the
//! phone keeps it, and `saver` says when either is stored. `machine` has the events, `sets` the way of a set, `look`
//! everything that is read, and `show` builds the page. `versions` has the earlier versions of the document, and `lines` a
//! text as numbered rows and what has changed in it. `listed` reads the list of all reviews of a Fonso, for a page beside this one.
//! `limits` has every span.

mod anchor;
mod events;
mod held;
mod limits;
mod lines;
mod listed;
mod look;
mod machine;
mod opening;
mod page;
mod place;
mod review;
mod saver;
mod sets;
mod show;
mod spoken;
mod turn;
mod versions;
mod wire;
mod written;

pub use anchor::{CannotQuote, Found, Passage, Place, Text, find_all};
pub use events::{
    Action, Call, CallEnd, CallId, Change, Document, Draft, DraftId, Event, Field, Marks, NotBegun,
    NoteKey, On, Opening, PlaceId, Record, Refusal, Request, ReviewId, RunsOn, SetNumber, Standing,
    VerdictEnd, Write, WriteId, Writes,
};
pub use lines::{Changes, LineRow, LineRows, RowIs, RowWindow, Stopped, changes_since};
pub use listed::{ListedReview, ReviewList, Reviewed};
pub use machine::{Notes, Output};
pub use opening::{CannotOpen, FromReview};
pub use page::{
    AnswerRow, Bar, Before, Changed, Count, Earlier, Kept, LastCopy, Mark, NotSent, OwnMark, Page,
    Problem, Row, Spot, Stands, Takes, TooLong, Way, WayOut, WithAnAnswer,
};
pub use place::SameSince;
pub use review::{Author, Copy, Kind, State};
pub use spoken::Said;
pub use versions::{AsItWas, CannotShow, Sheet, Version, VersionNote, Where};
pub use written::Unsent;

/// The types of the crate below that the events and the page are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis, QuestionId};
