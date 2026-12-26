//! Starts and stops: from the tap until it's certain what has become of it, also over an end of the app.

use std::sync::Arc;

use phone_views::{ComputerKey, FonsoId, Millis, Now};
use serde::{Deserialize, Serialize};

use crate::events::TapId;
use crate::limits::{LEAVES, LIVES};
use crate::page::{StartState, StopRefusal};

/// What a tap was for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// To the computer with this id.
    Start { to: Arc<str> },
    /// Of the move with this name.
    Stop { cut: Arc<str> },
}

/// How far a tap is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    /// Its end will come.
    Underway(TapId),
    /// Its end was lost, also with an end of the app. What the computer has written down decides.
    InDoubt,
    /// It has come to nothing. **Its key is free only after a refusal:** in the other cases the next tap for the same thing takes it again.
    Failed(Failed),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Failed {
    /// Surely nothing has happened: it never left, or the computer doesn't know of it although it can't arrive any more.
    NeverArrived,
    NotStored {
        is_full: bool,
    },
    StartRefused(crate::page::Refusal),
    StopRefused(StopRefusal),
}

/// A tap of the person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tapped {
    pub computer: ComputerKey,
    pub what: What,
    /// By this the computer knows a repeated request again, and the phone knows its move.
    pub key: String,
    pub stands: Stands,
    /// The time of day of the tap, which counts after a new start of the app.
    pub at: Millis,
    /// On the steady clock: nothing can come of it any more that hasn't by then.
    pub over_at: Millis,
    /// In which opening of the page it was tapped. `None` for one from before the start of the app.
    pub opening: Option<u64>,
}

impl Tapped {
    pub fn new(
        computer: ComputerKey,
        what: What,
        key: String,
        id: TapId,
        opening: u64,
        now: Now,
    ) -> Self {
        Self {
            computer,
            what,
            key,
            stands: Stands::Underway(id),
            at: now.real,
            over_at: now.steady.saturating_add(LEAVES + LIVES),
            opening: Some(opening),
        }
    }

    /// Nobody knows yet what has become of it.
    pub fn is_open(&self) -> bool {
        matches!(self.stands, Stands::Underway(_) | Stands::InDoubt)
    }

    /// The key for another try of the same, if the computer would take that for the first one.
    pub fn key_for(&self, computer: &ComputerKey, what: &What) -> Option<&str> {
        let is_free = matches!(
            self.stands,
            Stands::Failed(Failed::StartRefused(_) | Failed::StopRefused(_))
        );
        let is_same = self.computer == *computer && self.what == *what;
        (is_same && !is_free).then_some(&self.key)
    }

    pub fn start_state(&self) -> StartState {
        match &self.stands {
            Stands::Underway(_) => StartState::Underway,
            Stands::InDoubt => StartState::InDoubt,
            Stands::Failed(Failed::NotStored { is_full }) => {
                StartState::NotStored { is_full: *is_full }
            }
            Stands::Failed(Failed::StartRefused(why)) => StartState::Refused(why.clone()),
            Stands::Failed(Failed::NeverArrived | Failed::StopRefused(_)) => StartState::DidntStart,
        }
    }

    pub fn why_not_stopped(&self) -> Option<StopRefusal> {
        match &self.stands {
            Stands::Underway(_) | Stands::InDoubt => None,
            Stands::Failed(Failed::StopRefused(why)) => Some(*why),
            Stands::Failed(_) => Some(StopRefusal::Failed),
        }
    }
}

// What is kept

/// One line for one tap without an end.
#[derive(Serialize, Deserialize)]
struct Line {
    fonso: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<Arc<str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cut: Option<Arc<str>>,
    key: String,
    at: Millis,
}

/// Those that have no end yet, as they are kept about one computer. `None` when there are none.
pub(crate) fn kept<'a>(taps: impl Iterator<Item = (&'a FonsoId, &'a Tapped)>) -> Option<Vec<u8>> {
    let lines = taps.filter(|(_, tapped)| tapped.is_open());
    let lines = lines.map(|(fonso, tapped)| {
        let (to, cut) = match &tapped.what {
            What::Start { to } => (Some(to.clone()), None),
            What::Stop { cut } => (None, Some(cut.clone())),
        };
        Line {
            fonso: fonso.to_string(),
            to,
            cut,
            key: tapped.key.clone(),
            at: tapped.at,
        }
    });
    let lines: Vec<Line> = lines.collect();
    if lines.is_empty() {
        return None;
    }
    // Texts and numbers always have a form in JSON.
    serde_json::to_vec(&lines).ok()
}

/// The same after a new start of the app. Nobody hears any more how they end, so all of them are in doubt.
pub(crate) fn restored(bytes: &[u8], computer: &ComputerKey, now: Now) -> Vec<(FonsoId, Tapped)> {
    let lines: Vec<Line> = serde_json::from_slice(bytes).unwrap_or_default();
    let taps = lines.into_iter().filter_map(|line| {
        let what = match (line.to, line.cut) {
            (Some(to), None) => What::Start { to },
            (None, Some(cut)) => What::Stop { cut },
            _ => return None,
        };
        // When the clock was set back meanwhile, the whole time counts once more.
        let passed = now.real.saturating_sub(line.at).max(0);
        let left = (LEAVES + LIVES).saturating_sub(passed).max(0);
        let tapped = Tapped {
            computer: computer.clone(),
            what,
            key: line.key,
            stands: Stands::InDoubt,
            at: line.at,
            over_at: now.steady.saturating_add(left),
            opening: None,
        };
        Some((FonsoId::from(line.fonso), tapped))
    });
    taps.collect()
}
