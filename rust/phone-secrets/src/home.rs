//! Which vault the page reads and writes.
//!
//! Since the computers share their permissions, each vault has the whole list and takes every change, and the page takes one
//! and stays with it. Older vaults have one home between them, and a call to another one lands where nobody is looking. **So
//! it's never guessed:** when the computers contradict each other, nothing is read and nothing is changed.

use std::sync::Arc;

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::{
    rows::At,
    wire::{Unexpected, is_member, object, present},
};

/// Where the secrets are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The page lives from this vault.
    At {
        /// Its computer.
        computer: At,
        /// All computers have the secrets, and this is one of them.
        everywhere: bool,
    },
    /// The computers contradict each other. Each one with what it says.
    NoAgreement(Vec<Line>),
    /// Nobody knows it yet. Who is still being asked and who couldn't be asked stands on the page.
    NotFound,
    /// No paired computer keeps secrets.
    Nowhere,
}

/// What one computer says about where the secrets are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The computer.
    pub computer: At,
    /// What it says.
    pub says: Says,
}

/// What a computer says about where the secrets are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// It keeps them.
    Itself,
    /// All computers keep them.
    Everywhere,
    /// This paired one keeps them.
    Other(At),
    /// One keeps them that isn't paired with this phone.
    Unpaired,
    /// Another one keeps them, and it doesn't say which.
    Somebody,
    /// It can't tell.
    CantTell,
    /// It couldn't be asked.
    NoAnswer,
}

/// The answer of one computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Said {
    Everywhere,
    /// It keeps them. The name that it gives itself, if it knows one.
    Itself(Option<Arc<str>>),
    Other(Option<Arc<str>>),
    CantTell,
    NoAnswer,
}

/// Reads the answer to `secret.home`.
pub(crate) fn read(raw: &RawValue) -> Result<Said, Unexpected> {
    #[derive(Deserialize)]
    struct Wire {
        home: bool,
        home_member_id: Option<String>,
        #[serde(default, deserialize_with = "present")]
        mode: Option<serde_json::Value>,
    }
    let wire: Wire = object(raw, "where the secrets are")?;
    let id = match wire.home_member_id {
        Some(id) if !is_member(&id) => return Err(Unexpected("the id of a computer")),
        id => id.map(Into::into),
    };
    match (wire.mode, wire.home) {
        (None, true) => Ok(Said::Itself(id)),
        (None, false) => Ok(Said::Other(id)),
        (Some(mode), true) if mode == "fleet" => Ok(Said::Everywhere),
        // A way to keep secrets that came after this app. Taking it for one of the known ones could be wrong.
        _ => Err(Unexpected("another way to keep secrets")),
    }
}

/// One paired computer.
pub(crate) struct Side<'a> {
    pub at: &'a At,
    pub member: &'a str,
    /// Whether it has a vault for phones at all. `None` while its catalog isn't read.
    pub offers: Option<bool>,
    pub said: Option<&'a Said>,
    pub is_asking: bool,
    pub is_here: bool,
}

/// What comes out of all answers.
pub(crate) enum Found {
    /// This one of the computers.
    Vault {
        index: usize,
        everywhere: bool,
    },
    NoAgreement(Vec<Line>),
    NotKnown,
    Nowhere,
}

/// `now` is the vault that the page lives from, and `last` the one from before the app was started.
pub(crate) fn find(sides: &[Side<'_>], now: Option<usize>, last: Option<usize>) -> Found {
    let asked: Vec<usize> = (0..sides.len())
        .filter(|index| sides[*index].offers != Some(false))
        .collect();
    if asked.is_empty() {
        return Found::Nowhere;
    }
    let says = |index: usize| sides[index].said;
    let all: Vec<usize> = (asked.iter().copied())
        .filter(|index| says(*index) == Some(&Said::Everywhere))
        .collect();
    let homes: Vec<usize> = (asked.iter().copied())
        .filter(|index| match says(*index) {
            Some(Said::Itself(id)) => id.as_deref().is_none_or(|id| id == sides[*index].member),
            _ => false,
        })
        .collect();
    // Everybody who names another one: a vault that calls itself by another name, too.
    let named: Vec<Option<&str>> = (asked.iter())
        .filter(|index| !homes.contains(index))
        .filter_map(|index| match says(*index)? {
            Said::Itself(id) | Said::Other(id) => Some(id.as_deref()),
            _ => None,
        })
        .collect();
    let of_member = |id: &str| sides.iter().position(|side| side.member == id);
    // It may still turn out to be one of those that share.
    let is_open = |index: usize| {
        sides[index].offers != Some(false) && matches!(says(index), None | Some(Said::NoAnswer))
    };
    let has_silent = asked
        .iter()
        .any(|index| matches!(says(*index), None | Some(Said::NoAnswer | Said::CantTell)));
    let contradict = || Found::NoAgreement(lines(sides, &asked));

    if !all.is_empty() {
        let contradicts = |id: &Option<&str>| match id.map(of_member) {
            // It names nobody, so it doesn't contradict anybody.
            None => false,
            Some(None) => true,
            Some(Some(index)) => !all.contains(&index) && !is_open(index),
        };
        if !homes.is_empty() || named.iter().any(contradicts) {
            return contradict();
        }
        let vault = |index| Found::Vault {
            index,
            everywhere: true,
        };
        if let Some(index) = [now, last]
            .into_iter()
            .flatten()
            .find(|one| all.contains(one))
        {
            return vault(index);
        }
        // The one from last time is there and will answer in a moment.
        let is_coming = |index: usize| {
            sides[index].is_asking && sides[index].is_here && sides[index].said.is_none()
        };
        if now.is_none() && last.is_some_and(is_coming) {
            return Found::NotKnown;
        }
        return vault(all[0]);
    }
    match homes[..] {
        [index] => {
            let is_other = |id: &Option<&str>| *id != Some(sides[index].member);
            if named.iter().any(is_other) {
                return contradict();
            }
            Found::Vault {
                index,
                everywhere: false,
            }
        }
        [] if has_silent => match now.filter(|index| is_open(*index)) {
            // Its list stays on the page. Nobody has said that the secrets are somewhere else.
            Some(index) if named.iter().all(|id| *id == Some(sides[index].member)) => {
                Found::Vault {
                    index,
                    everywhere: false,
                }
            }
            _ => Found::NotKnown,
        },
        _ => contradict(),
    }
}

fn lines(sides: &[Side<'_>], asked: &[usize]) -> Vec<Line> {
    (asked.iter())
        .map(|index| {
            let side = &sides[*index];
            let other = |id: &Option<Arc<str>>| match id {
                None => Says::Somebody,
                Some(id) => (sides.iter())
                    .find(|other| *other.member == **id)
                    .map_or(Says::Unpaired, |other| Says::Other(other.at.clone())),
            };
            Line {
                computer: side.at.clone(),
                says: match side.said {
                    None | Some(Said::NoAnswer) => Says::NoAnswer,
                    Some(Said::CantTell) => Says::CantTell,
                    Some(Said::Everywhere) => Says::Everywhere,
                    Some(Said::Itself(id)) if id.as_deref().is_none_or(|id| id == side.member) => {
                        Says::Itself
                    }
                    Some(Said::Itself(id) | Said::Other(id)) => other(id),
                },
            }
        })
        .collect()
}
