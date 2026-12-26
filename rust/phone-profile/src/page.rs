//! What the page and the list "What you know" show: values, always whole. The sentences are the screen's.

use std::sync::Arc;

use phone_merge::ComputerKey;

use crate::{
    events::SaveId,
    fields::{Problem, ReplyLength, Scope, Technical, What},
};

/// The page "Personalization".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The lines. `None` until a computer has said them, now or before the last end of the app: an empty profile looks different.
    pub lines: Option<Lines>,
    /// Why nothing can be changed now, if so. For what the person knows, each place says it by itself.
    pub locked: Option<Locked>,
    /// The save that is under way. Its line is marked.
    pub saving: Option<SaveId>,
    /// How the last save has ended. It stays until the next one, so that its sheet can see it.
    pub saved: Option<Saved>,
    /// These computers are there and were asked, and none has said the profile. So the lines can be old, or missing. Empty as soon as any
    /// computer says it: there's one profile for all of them.
    pub not_read: Vec<ComputerKey>,
}

/// The lines of the profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    /// The full name.
    pub name: Line<Arc<str>>,
    /// What Fonsos call the person.
    pub called: Line<Arc<str>>,
    /// The pronouns.
    pub pronouns: Line<Arc<str>>,
    /// How technical the person is.
    pub technical: Line<Technical>,
    /// How long replies are.
    pub reply_length: Line<ReplyLength>,
    /// The zone's name, such as `Europe/Berlin`.
    pub time_zone: Line<Arc<str>>,
    /// In how many workspaces and projects the person has written something.
    pub known_in: usize,
}

/// One line of the profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line<T> {
    /// What stands there.
    pub value: Value<T>,
    /// The person has just saved this, and no computer has said it yet. "Saving…"
    pub is_saving: bool,
}

/// What stands on a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value<T> {
    /// "Not set"
    NotSet,
    /// This.
    Is {
        /// What stands there.
        value: T,
    },
    /// Something that this version of the app doesn't know. It's set, so "Not set" would be wrong.
    NotKnown,
}

/// Why something can't be changed now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locked {
    /// "You can change these when a paired computer answers."
    NoComputer,
    /// None of the computers that have this workspace or project is there. Another one would refuse the change.
    NoneOfItsComputers,
    /// Something is being saved.
    Saving,
}

/// How a save has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    /// The tap.
    pub id: SaveId,
    /// The line.
    pub what: What,
    /// What became of it.
    pub end: SavedEnd,
}

/// What became of a save.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedEnd {
    /// A computer has it. If the line says something else, another device has changed it since.
    Done,
    /// It wasn't saved, and the person can change the text.
    Problem(Problem),
    /// "Choose a known time zone."
    UnknownTimeZone,
    /// "This workspace or project is no longer available."
    PlaceGone,
    /// It wasn't saved. "This change couldn't be saved."
    NotSaved,
    /// Nobody knows whether it was saved: the answer was lost, and the profile that was read afterwards doesn't have it. "This change
    /// couldn't be confirmed."
    NotConfirmed,
}

/// The list "What you know".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    /// The workspaces, then the projects, each by name. Each stands there once, whichever computers have it.
    pub places: Vec<Place>,
    /// A computer is being asked for its workspaces and projects, so there may be more in a moment.
    pub is_reading: bool,
    /// These computers are there, and couldn't be asked for their workspaces and projects. **So some can be missing,** and the list mustn't
    /// look complete.
    pub not_read: Vec<ComputerKey>,
    /// These don't answer, and haven't said theirs since the app was started. Some can be missing for that, too.
    pub away: Vec<ComputerKey>,
}

/// A workspace or a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Which one.
    pub scope: Scope,
    /// Its name. `None` if no computer has said it: then something was written about it, and nobody here has it.
    pub name: Option<Arc<str>>,
    /// What the person knows there.
    pub text: Line<Arc<str>>,
    /// Why it can't be changed now, if so.
    pub locked: Option<Locked>,
}
