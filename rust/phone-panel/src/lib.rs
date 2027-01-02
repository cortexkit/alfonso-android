//! The model of a Fonso: which one it runs with, which ones it can run, and choosing another one.
//!
//! A Fonso is an AI partner on a person's computer. Beside the message field sits a button with its creature, and a tap on it opens
//! a small panel. The panel says the model and leads to the list of the others. This crate has the rules of that line and that list.
//! The other rows of the panel aren't here.
//!
//! **Three promises:**
//!
//! 1. **The panel is there at once,** with what was known last. The last details of 32 Fonsos and the last eight lists stay in memory
//!    for as long as the app lives.
//! 2. **The line never says a model that the computer hasn't said.** The check and the filled chips in the list go to the new choice
//!    when it's sent. When the change has failed they go back.
//! 3. **A change whose answer was lost never goes out a second time by itself.** It's read what the Fonso runs with, and the page says
//!    what comes of that.
//!
//! The crate has no connection, clock, thread or storage. There's one [`Panel`] for the whole life of the app. It takes an
//! [`Event`] with the time and gives [`Order`]s; what the screen shows is its [`Page`].
//!
//! ```
//! use phone_panel::*;
//!
//! let mut panel = Panel::new();
//! let (moss, studio) = (FonsoId::from("agent_moss"), ComputerKey::from("the key of studio"));
//! let there = Stands { computer: Some(studio), session: Some(1), details: Offered::Yes, models: Offered::Yes, costs: Offered::No, retry: Offered::No };
//! panel.handle(Event::Opens(moss.clone()), 0);
//! let orders = panel.handle(Event::Stands(moss, there), 0);
//! let [Order::ReadDetails { id, .. }] = orders[..] else { panic!("{orders:?}") };
//! // Nobody has said anything yet, so the line only keeps its room.
//! assert_eq!(panel.page().unwrap().line, Line::NotKnown);
//!
//! let answer = br#"{"result": {"runnerModule": "broca", "runnerHeadModel": {"provider": "openai", "model": "gpt-6"}}}"#;
//! let orders = panel.handle(Event::Read(id, Some(answer.to_vec())), 100);
//! let Line::Chosen(shown) = panel.page().unwrap().line else { panic!("a model that can be changed") };
//! assert_eq!(&*shown.name, "openai/gpt-6");
//! // Now it's known by whom the Fonso is run, and so which list to ask for.
//! let [Order::ReadModels { ref module, .. }] = orders[..] else { panic!("{orders:?}") };
//! assert_eq!(&**module, "broca");
//! ```
//!
//! # When it's read
//!
//! | When | What |
//! |---|---|
//! | the panel opens | the details, and the list if it's known by whom the Fonso is run |
//! | the details name another program than before | the list of that one |
//! | a change has ended, or the computer has a new session | the details |
//! | the Fonso's row in the list of Fonsos is another one | the details, ten seconds after the last time at the earliest, and only in front |
//! | the details couldn't be read | the details, after 5 s, and doubled up to 60 s |
//! | the list is open, and the program hasn't said yet which models it has | the list, every ten seconds |
//! | the list couldn't be read | the list, with "Try again" or with a new session |
//! | the person has started an imported chat again, and the computer has answered or its answer was lost | the details, also without an open panel, until they or the row say what came of it |
//! | no panel is open, for everything else | nothing |
//!
//! # A chat that was imported and didn't start
//!
//! A chat of another program can be imported, and then its program can't use the chat's model here. The list of such a Fonso starts the chat
//! again with the chosen model ([`Order::Retry`]) and never [changes](Order::Change) it, because there's nothing running that could take
//! another one. The same model counts there, too: it can work by now. **A choice is for the chat that had stopped when the list was
//! opened.** When that chat was replaced or has started by then, the list has closed, and nothing leaves. Until it's known what came of a choice, there's no
//! second one, and [`Panel::under_way`] names the Fonso.
//!
//! # What the caller has to do
//!
//! 1. Do each [`Order`] once, and give back exactly one end for each reading that wasn't forgotten, and for each change.
//! 2. Tell with [`Event::Stands`] where the Fonsos are that [`Panel::follows`] names, before the event that has made it name them is
//!    followed by another one, and each time that it changes.
//!    Send [`Event::Import`] right behind it, and also whenever only the import has changed.
//! 3. Send [`Event::Tick`] at [`Panel::wake_at`].
//! 4. Ask for the names of [`Panel::unnamed`], and tell them with [`Event::Names`].
//!
//! # The way through the crate
//!
//! `events` and `page` are what goes in and out. `details` and `models` read what the services say, and `answers` what they say to a
//! change. `choice` has the rule what a tap takes, `rows` makes the list, and `search` finds in it. `held` is what stays of a Fonso,
//! `panel` joins them.

mod answers;
mod choice;
mod choosing;
mod details;
mod events;
mod held;
mod json;
mod limits;
mod models;
mod page;
mod panel;
mod reading;
mod rows;
mod search;

pub use answers::NotChanged;
pub use choice::{Choice, change_model, details_of, retry_import, set_model};
pub use details::{Details, read_details};
pub use events::{
    AskId, ChangeFacts, ChangeId, CostRead, End, Event, Name, NextModel, Offered, OnPanel, Order,
    StandIn, Stands,
};
pub use json::Unexpected;
pub use models::{Empty, Listed, Models, ModelsWhy, read_models};
pub use page::{
    Apart, Below, ChangeButton, ChangeLine, ChangeLineKind, ChangeRow, ChangeSheet, DecisionId,
    EffortChip, Line, List, ListIs, Page, Provider, Row, Shown, Speed, SpeedChip, StandsIn,
};
pub use panel::Panel;

/// The types of the crates below that the events are made of.
pub use phone_merge::{ComputerKey, FonsoId, Millis};
pub use phone_wire::{ImportIs, ImportedRow};
