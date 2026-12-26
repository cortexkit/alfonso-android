//! What a Fonso is made of: its tools, flows and skills, the services that it may use, and what it may read on its computer.
//!
//! A person decides here what their Fonso can do. Three mistakes would be bad: something changes that the person hasn't seen and
//! saved, something is turned on while nobody is looking, and the page says that something is saved that isn't. So **the whole
//! page is a draft until "Save", "Save" sends each change by itself, and each part says what became of it.**
//!
//! The crate has no connection, clock, thread or storage, and no sentences either: what comes out are codes, numbers, names and
//! the words of the computer. There's one [`Makeup`] for each Fonso whose Setup or page is open.
//!
//! ```
//! use phone_makeup::*;
//!
//! let fonso = Fonso { id: "agent_1".into(), computer: "studio".into(), project: InProject::None, chat: None };
//! let mut makeup = Makeup::new(fonso, None);
//! // The page opens, and the computer is asked.
//! let orders = makeup.handle(Event::Opens(Tab::Flows), 1_000);
//! let Some(Order::Read(read)) = orders.into_iter().find(|order| matches!(order, Order::Read(_))) else {
//!     panic!("a reading");
//! };
//! assert_eq!(read.operation, "agent.configuration");
//! let answer = br#"{"result": {"revision": 3, "persona": {"id": "swe"}, "capabilities": [], "flows": [{"package": "tidy",
//!     "title": "Tidy", "checked": false, "locked": false, "state": "served", "can_turn_on": true, "can_turn_off": false}]}}"#;
//! makeup.handle(Event::Heard(read.id, Came::Answer(answer)), 2_000);
//! makeup.updates();
//!
//! // A tap changes the draft and nothing else. Its row and the line at the bottom are other ones now.
//! let orders = makeup.handle(Event::Tap(Tap::Flow { package: "tidy".into(), on: true }), 3_000);
//! assert!(orders.is_empty());
//! let updates = makeup.updates();
//! let [Update::Rows(rows), Update::Bar(bar)] = &updates[..] else { panic!("{updates:?}") };
//! assert_eq!((rows.len(), bar.changes, bar.can_save), (1, 1, true));
//!
//! let orders = makeup.handle(Event::Save { key: 5 }, 4_000);
//! let [Order::Do(step, call)] = &orders[..] else { panic!("{orders:?}") };
//! assert_eq!((call.service, call.operation, call.asks_the_person), ("prefrontal", "agent.configure", false));
//! assert!(call.params.contains(r#""expectedRevision":3"#));
//! let orders = makeup.handle(Event::Ended(*step, End::Answered(br#"{"result":{"revision":4}}"#)), 5_000);
//! // It's read once more, and only then the page says "Saved".
//! assert!(matches!(orders[..], [Order::Read(_)]));
//! ```
//!
//! # The rules in short
//!
//! - **The draft holds only what differs** from what the computer has. Taking a change back takes it out. So the number at the
//!   bottom is the number of rows that differ.
//! - **Each fresh reading is compared with the draft.** What is so by now falls out without a word. What isn't possible any more
//!   falls out and is named. A choice is only good for what it was made from: changes to skills need the same list of skills, one
//!   to a plugin the same row, and one to an ability the same reach.
//! - **One step at a time.** The next one begins when the one before has ended. It ends for good after a doubt, after a refusal of
//!   something with a skill in it, and when nobody looks any more.
//! - **Nothing is sent a second time by itself.** After a doubt the page reads. What is there by then falls out of the draft, and the
//!   rest stays marked. The same changes that the person saves again go under the same key, and then the computer does them once.
//! - **A repeat that is refused doesn't always end the doubt.** "Busy" says nothing about the first send. The request keeps its key
//!   until an answer is about the request itself.
//! - **"Saved" comes after a reading,** and only when nothing is left to be saved.
//! - **A flow that the persona doesn't list goes alone,** because the computer sets it up first. Its row can say that it's on before
//!   that is through. So it only counts as saved when the computer has said so to its very request.
//! - **An ability in doubt only counts as saved when its choices are those that were sent.** That it's on says nothing, because it can
//!   have been on before, or be on with the choice of somebody else.
//! - **A plugin that is turned off leaves the draft as it goes.** Its list says whether it's off. If it isn't, and the computer
//!   doesn't still work on it, it's marked again.
//! - **Turning a plugin on can count on all computers.** Before the first step the computer is asked what that would be, and the person
//!   signs all of it on one [sheet](SignSheet). Until they have answered it, no change goes out, and closing it leaves everything as it
//!   was. A plugin that can't be read for certain, or isn't answered for, stays marked and never goes in another way.
//! - **The signed permissions go to Approvals first, and then each to its plugin.** If nobody knows whether Approvals has them, none of
//!   the plugins goes, and their list decides.
//! - **Two refusals of a signed plugin have a way on.** One that has changed since is prepared anew after the other steps, and needs a
//!   new yes. When the service hasn't heard of this phone's key yet, the same bytes go again up to three times within ten seconds,
//!   because the refusal says that nothing has happened.
//!
//! # What the caller has to do
//!
//! 1. Do each [`Order`], and bring back exactly one [`Event::Heard`] for each [`Order::Read`] and one [`Event::Ended`] for each
//!    [`Order::Do`], also when nothing has come.
//! 2. Send a [`Do`] byte for byte and once, after the others of its lane, and give it five minutes if the computer asks the person.
//!    Its [`End`] comes back as it came: nobody but this crate reads the answer. Keep the [`Makeup`] until then, also when the page
//!    is closed.
//! 3. Take [`Makeup::updates`] after each event.
//! 4. Say when the app leaves the front and when the page closes. Android's own check and the sheet "Verify it's you" count as being
//!    in front, because they belong to the save.
//! 5. Give [`Makeup::to_keep`] to Android's saved state, and give it back to [`Makeup::new`]. A Fonso on another computer gets a new
//!    [`Makeup`].
//! 6. Send [`Event::Again`] every 30 seconds while the page is in front, and [`Event::SetupRests`] when Setup has rested in front for
//!    300 ms. When its reading has failed, send that once more after a while.
//! 7. Say with [`Event::Belongs`] when the project or the chat becomes known or is another one.
//! 8. Send [`Event::Names`] before the first save. Show [`SignSheet`], and offer "Allow" only while this phone may sign for the computer:
//!    the yes goes in with [`Event::Signs`]. Do each [`Order::Sign`], and close Android's check at [`Order::EndSign`]. When a computer
//!    surely doesn't offer a reading, it has ended with a refusal of the code `unknown_method`.
//! 9. Keep the params, the rows and [`Makeup::to_keep`] out of every log: they can hold names of calendars and people.
//!
//! # The way through the crate
//!
//! `facts` has what a computer says, with the rules about a single row. `reading`, `draft` and `save` know nothing of each other:
//! `reading` turns answers into facts and decides when each is asked for, `draft` compares wishes with facts, and `save` is a list
//! of steps that also reads what the services answer to each. `sharing` has the way from "Save" to the signature, for plugins. `makeup` joins them, and `page` makes the rows and finds out which
//! of them have changed on the screen. `json` reads an object member by member.

mod draft;
mod events;
mod facts;
mod json;
mod makeup;
mod page;
mod preview;
mod reading;
mod save;
mod sharing;

pub use draft::{Clash, Missing};
pub use events::{
    Came, Chat, Event, Fonso, InProject, Millis, Order, Place, Read, Signs, Tab, Tap,
};
pub use facts::*;
pub use makeup::Makeup;
pub use page::*;
pub use preview::{Preview, PreviewError, PreviewTab};
pub use reading::{AskId, Trouble, What};
pub use save::{Do, End, StepId};
pub use sharing::{SheetNames, SignSheet};

/// What the sheet is made of, and the key that signs.
pub use phone_permissions::{
    ComputerName, NotSigned, QuestionId, Sheet, SheetState, SignEnd, SigningId, phone_signed,
};
