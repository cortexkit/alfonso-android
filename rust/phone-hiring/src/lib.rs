//! Hiring a Fonso, the AI partner that works on the person's computer. The person hires one, or a Fonso proposes one and the person
//! says yes or no.
//!
//! **One press never hires two Fonsos, and nobody can say yes to something that wasn't on the page.** Answers get lost, the app can
//! end at any moment, and a proposal can change while somebody reads it. Everything here is there for these two sentences.
//!
//! There's no connection, no clock, no thread, no storage and no sentence in this crate. It has five parts:
//!
//! - [`places`] makes the list of where a new Fonso can belong, out of what several computers have said.
//! - [`Hiring`] is a state machine for the form and for the hire that comes out of it. It takes an [`Event`] and says with
//!   [`Action`]s what to do.
//! - [`Standing`] says whether the key of a hire can be used again. That rule stands in `key` and nowhere else. Whoever sends the
//!   hires asks it, too.
//! - [`Proposal`] reads what a Fonso proposes, and makes the page of it. The question around it, and the way of its answer, belong to
//!   `phone-question`.
//! - [`Names::gather`] makes the names behind the ids out of what the app knows, for the form and for the page of a proposal.
//!   [`Proposal::lacks`] says what of them a computer has to be asked for, and [`Ask`] how.
//!
//! # How the form is used
//!
//! ```
//! use std::sync::Arc;
//! use phone_hiring::*;
//! use phone_views::{Asker, ComputerName, Face};
//!
//! let juniper = Asker { fonso: "agent_1".into(), name: Some("Juniper".into()), face: Face::default() };
//! let opening = Opening {
//!     id: [1; 32],
//!     computer: "key-of-studio".into(),
//!     computer_name: Arc::new(ComputerName { name: "studio".into(), mark: None }),
//!     place: Place {
//!         kind: PlaceKind::Project { id: "project-1".into(), head: juniper },
//!         name: "Harbour walk".into(),
//!         folders: vec!["/work/harbour".into()],
//!     },
//!     reports_to: None,
//!     taken_names: vec!["Juniper".into()],
//!     runners: vec![Runner { harness: "opencode2".into(), name: "OpenCode".into() }],
//!     creature: Creature { kind: "creature.wild".into(), version: 5, seed: [7; 32] },
//!     proposal: None,
//! };
//! let (mut hiring, output) = Hiring::open(opening);
//! // What it needs is read and drawn.
//! assert!(output.actions.contains(&Action::ReadPersonas));
//! assert_eq!(hiring.page().name.text.as_str(), "Juniper-2");
//!
//! let purpose = Event::Typed { field: Field::Purpose, number: 1, text: "The signs along the harbour.".into() };
//! hiring.handle(purpose);
//! let model = Model {
//!     provider: "anthropic".into(), model: "claude-opus-4-7".into(), name: "Opus 4.7".into(), note: None, only_by_hand: false,
//! };
//! hiring.handle(Event::Models {
//!     harness: "opencode2".into(),
//!     models: Some(vec![model]),
//!     why: None,
//! });
//! let fingerprint = hiring.page().creature.clone();
//! hiring.handle(Event::Picture { fingerprint, is_there: true });
//! assert_eq!(hiring.page().can, Ok(()));
//!
//! // One press, one hire. A second press of the same finger finds that one on its way.
//! let press = |hiring: &Hiring| Event::Hire { page: hiring.page().number };
//! let output = hiring.handle(press(&hiring));
//! let [Action::Hire(request)] = &output.actions[..] else { panic!("it hires") };
//! assert!(request.params.contains(&request.key));
//! assert!(hiring.handle(press(&hiring)).actions.is_empty());
//! ```
//!
//! The caller does the [`Action`]s in their order and brings their answers back. An answer about something that isn't chosen any more
//! does nothing. What Android keeps when it ends the app is [`Hiring::save`], and [`Hiring::restore`] opens the form again.
//!
//! # The rules in short
//!
//! - **The computer is chosen with the place,** and a hire never goes to another one.
//! - **A press names the page that was pressed.** If something of the form has changed by itself since, for example because the list of
//!   models has just come, nothing is sent.
//! - **The same form gives the same words, and the same words give the same key.** So a press after "Back" is the same hire as long as
//!   the key can be used, also when the app has crashed in between and the form has come back from before the first press. With anything
//!   changed it's another hire.
//! - **"Exists" is only said when the computer has named the Fonso.**
//! - **A proposal's member that this version doesn't know takes "Hire" away.**
//!
//! The person's own words, what the new Fonso is in charge of, are [`Words`]: they stand in no `Debug`.

mod answer;
mod form;
mod gather;
mod hire;
mod hiring;
mod json;
mod key;
mod limits;
mod names;
mod places;
mod proposal;
mod saved;
mod wire;
mod words;

pub use answer::{Heard, Reason, Step};
pub use form::{
    Action, Event, Field, FormPage, MadeOf, Model, ModelRow, NotYet, Opening, PersonaNow,
    PersonaPreview, PersonaRow, ReportsTo, Runner, RunnerRow, Saved, TextField,
};
pub use gather::{Ask, Lacks, Listed, ModelName, RUNNERS, read_model_names, read_purpose};
pub use hire::{Exists, HireFacts, HireNow, HirePage, HireRequest, Mark, Offers, Said, Stage};
pub use hiring::{Hiring, Output};
pub use key::Standing;
pub use limits::REPLY;
pub use names::{AtWork, Named, Names};
pub use places::{AlsoOn, Around, ComputerThere, Place, PlaceKind, PlaceRow, places};
pub use proposal::{
    CannotHire, Change, Delivery, Ended, NO, Part, PartKind, PersonaShown, Proposal, ProposalPage,
    Proposed, ToHire, ToRetire, Written, YES,
};
pub use wire::{
    Elsewhere, From, Inventory, Machine, Member, PersonaChoice, WorkspaceThere, read_elsewhere,
    read_inventory, read_personas,
};
pub use words::Words;

/// Why a model list is empty, from the computer's answer.
pub use phone_programs::ModelsWhy;

/// What the new Fonso looks like.
pub use phone_pictures::Creature;
