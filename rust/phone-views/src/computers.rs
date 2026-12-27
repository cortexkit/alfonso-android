//! What the rows say about the computers.

use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};

use crate::{
    bell::BellPart,
    facts::MoveTo,
    input::{PairedComputer, Reach},
};

/// How many characters of a computer's key the short mark has, unless more are needed to tell two apart.
const MARK: usize = 4;

/// What the person calls a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputerName {
    /// Its name.
    pub name: Arc<str>,
    /// A few characters that are always the same for this computer. Only there when another paired computer has the same
    /// name.
    pub mark: Option<Arc<str>>,
}

/// The names of the paired computers, in their order.
pub(crate) fn names(paired: &[PairedComputer]) -> Vec<Arc<ComputerName>> {
    let all = paired.iter().map(|one| (one.key.clone(), one.name.clone()));
    names_among(&all.collect::<Vec<_>>())
}

/// The names of these computers, paired or not, with a mark where two have the same one.
pub fn names_among(all: &[(ComputerKey, String)]) -> Vec<Arc<ComputerName>> {
    let name = |(key, name): &(ComputerKey, String)| {
        let same = |(other, its): &&(ComputerKey, String)| other != key && its == name;
        let others = all
            .iter()
            .filter(same)
            .map(|(other, _)| other.as_str())
            .collect::<Vec<_>>();
        Arc::new(ComputerName {
            name: name.as_str().into(),
            mark: (!others.is_empty()).then(|| mark(key.as_str(), &others)),
        })
    };
    all.iter().map(name).collect()
}

/// The first characters of a key, as many as tell it from all others.
pub(crate) fn mark(key: &str, others: &[&str]) -> Arc<str> {
    let start = |key: &str, length: usize| key.chars().take(length).collect::<String>();
    let mut length = MARK;
    while length < key.len()
        && (others.iter()).any(|other| start(other, length) == start(key, length))
    {
        length += 1;
    }
    start(key, length).into()
}

/// The paired computers as the rows need them.
pub(crate) struct Computers<'a>(pub Vec<OneComputer<'a>>);

pub(crate) struct OneComputer<'a> {
    pub key: &'a ComputerKey,
    /// What the place service calls it.
    pub place_id: Option<&'a str>,
    pub name: Arc<ComputerName>,
    pub reach: Reach,
    /// It has said what runs there, now or before the app was started.
    pub fleet_is_read: bool,
    /// It has said it since the app was started.
    pub fleet_is_new: bool,
    /// How many notices to the person it calls unread, by the list of its Fonsos that is held.
    pub unread_notices: u64,
    /// The lists for the bell that couldn't be read when it last sent them.
    pub unreadable: Vec<BellPart>,
    /// The bell never lists it as silent or unreadable, see [`Saved::quiet`](crate::Saved::quiet).
    pub is_quiet: bool,
    /// It has said what waits there, in both lists.
    pub needs_are_read: bool,
}

impl OneComputer<'_> {
    /// Nobody waits for its word about what waits there: it can't give it, and the person doesn't want to hear of that.
    pub(crate) fn is_let_be(&self) -> bool {
        let is_away = matches!(
            self.reach,
            Reach::Silent { .. }
                | Reach::Refused { .. }
                | Reach::NotPaired { .. }
                | Reach::TooOld { .. }
        );
        self.is_quiet && (is_away || !self.unreadable.is_empty())
    }
}

impl Computers<'_> {
    pub(crate) fn find(&self, key: &ComputerKey) -> Option<&OneComputer<'_>> {
        self.0.iter().find(|computer| computer.key == key)
    }

    /// Whether there is anything to tell apart.
    pub(crate) fn are_several(&self) -> bool {
        self.0.len() > 1
    }

    /// The name of the computer that a Fonso moves to. That of a paired one is the name the person knows it by.
    pub(crate) fn target(&self, to: &MoveTo) -> Option<Arc<ComputerName>> {
        match to {
            MoveTo::ItsTeller(key) => self.find(key).map(|computer| computer.name.clone()),
            MoveTo::Another { box_id, name } => {
                let mut paired =
                    (self.0.iter()).filter(|computer| computer.place_id == Some(box_id.as_str()));
                match (paired.next(), paired.next()) {
                    (Some(only), None) => Some(only.name.clone()),
                    _ => (name.clone()).map(|name| Arc::new(ComputerName { name, mark: None })),
                }
            }
        }
    }
}

/// The last answer of a computer that can't be talked to, for the merge. It only looks whether there is a moment.
///
/// One that is being updated has none, because it's there and is back in a moment. An update is no reason to take the
/// questions it lists for out of date, or to let another computer serve its rooms.
pub(crate) fn silent_since(reach: Reach) -> Option<Millis> {
    match reach {
        Reach::Answering | Reach::Updating => None,
        Reach::Connecting { last_answer }
        | Reach::Silent { last_answer, .. }
        | Reach::Refused { last_answer }
        | Reach::NotPaired { last_answer }
        | Reach::TooOld { last_answer, .. } => Some(last_answer.unwrap_or_default()),
    }
}
