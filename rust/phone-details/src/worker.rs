//! What a computer says of whoever does a piece of work.
//!
//! The work of a Fonso and the steps of a consult or a campaign name it with the same members. What those mean is decided here
//! and nowhere else, so that the same worker never stands in two ways on two pages.

use std::sync::Arc;

use phone_board::OwnWords;
use phone_merge::Millis;
use serde_json::value::RawValue;

use crate::{
    json::{Member, Members},
    model::ModelName,
    rows::{Doing, Transcript, WorkTime},
};

/// Whoever does a piece of work: what it does now, its times, its model, and where one can read along.
///
/// A member that can't be read costs only itself.
#[derive(Clone, Debug)]
pub struct Worker {
    /// The model that does it.
    pub model: Option<ModelName>,
    /// How much effort the model was told to make, in the computer's word.
    pub effort: Option<Arc<str>>,
    /// Its own transcript, if a session is named.
    pub transcript: Option<Transcript>,
    /// When it began.
    pub began: Option<Millis>,
    /// When it ended.
    pub ended: Option<Millis>,
    paused_at: Option<Millis>,
    paused_reason: Option<OwnWords>,
    paused_for: Millis,
    run: Run,
}

/// What the worker does now, where the computer has evidence of it.
#[derive(Clone, Debug)]
enum Run {
    /// The computer says nothing about it.
    NotSaid,
    Running,
    /// Open, and nothing of it is at work. What it waits for is one of the states of [`Doing`].
    Still(Doing, Option<Millis>),
    /// The computer says something, and it can't be read.
    Unreadable,
}

impl Worker {
    /// Reads it from the object that has its members. `None` if that is no object.
    pub fn of(object: &RawValue) -> Option<Self> {
        Some(Self::read(&Members::of(object)?))
    }

    pub(crate) fn read(from: &Members<'_>) -> Self {
        Self {
            model: from.text("model").map(|id| ModelName::of(&id)),
            effort: from.text("variant").map(Into::into),
            transcript: from
                .object("session")
                .and_then(|own| Transcript::read(&own)),
            began: from.number("startedAtMs"),
            ended: from.number("endedAtMs"),
            paused_at: from.number("pausedAtMs"),
            paused_reason: from.trimmed("pausedReason").map(Into::into),
            paused_for: from.number("pausedTotalMs").unwrap_or(0).max(0),
            run: Run::read(from),
        }
    }

    /// What it does now. `None` if the computer has no evidence of that; then only the word for the whole work says something.
    pub fn now(&self) -> Option<Doing> {
        match &self.run {
            Run::NotSaid => None,
            Run::Running => Some(Doing::Running),
            Run::Still(Doing::Paused { .. }, _) => Some(self.paused()),
            Run::Still(doing, _) => Some(doing.clone()),
            Run::Unreadable => Some(Doing::Unknown),
        }
    }

    /// The state of a work that is paused, with the reason.
    pub fn paused(&self) -> Doing {
        Doing::Paused {
            reason: self.paused_reason.clone(),
        }
    }

    /// The time that belongs to a state.
    pub fn time(&self, doing: &Doing) -> WorkTime {
        let in_state = |since: Option<Millis>| since.map_or(WorkTime::Unknown, WorkTime::InState);
        match doing {
            Doing::Running => self
                .began
                .map_or(WorkTime::Unknown, |since| WorkTime::Since {
                    since,
                    paused_for: self.paused_for,
                }),
            Doing::Ended(_) => (self.began.zip(self.ended))
                .and_then(|(began, ended)| {
                    let time = ended.checked_sub(began)?.checked_sub(self.paused_for)?;
                    // An end before the beginning is a mistake, and not a short work.
                    (time >= 0).then_some(WorkTime::Took { time, began, ended })
                })
                .unwrap_or(WorkTime::Unknown),
            Doing::Paused { .. } => in_state(self.paused_at.or(self.run.since())),
            Doing::WaitsForAnswer
            | Doing::WaitsForResearch
            | Doing::WaitsForMoney { .. }
            | Doing::Waiting => in_state(self.run.since()),
            Doing::Other(_) | Doing::Unknown => WorkTime::Unknown,
        }
    }
}

impl Run {
    fn read(from: &Members<'_>) -> Self {
        let run = match from.get("runState") {
            Member::Absent => return Self::NotSaid,
            Member::Unclear => return Self::Unreadable,
            Member::Value(raw) => match Members::of(raw) {
                Some(run) => run,
                None => return Self::Unreadable,
            },
        };
        let on = run.text("waitingOn");
        let doing = match (run.text("state").as_deref(), on.as_deref()) {
            (Some("running"), _) => return Self::Running,
            (Some("paused"), Some("spend_limit")) => Doing::WaitsForMoney {
                resets_at: (from.object("spendLimit"))
                    .and_then(|spent| spent.object("limit")?.number("resets_at_ms")),
            },
            // The reason stands beside this member.
            (Some("paused"), _) => Doing::Paused { reason: None },
            (Some("waiting"), Some("answer")) => Doing::WaitsForAnswer,
            (Some("waiting"), Some("research")) => Doing::WaitsForResearch,
            (Some("waiting"), _) => Doing::Waiting,
            (Some(word), _) => Doing::Other(word.into()),
            (None, _) => return Self::Unreadable,
        };
        Self::Still(doing, run.number("sinceMs"))
    }

    fn since(&self) -> Option<Millis> {
        match self {
            Self::Still(_, since) => *since,
            _ => None,
        }
    }
}

impl Transcript {
    pub(crate) fn read(from: &Members<'_>) -> Option<Self> {
        let runner: Arc<str> = from.text("runner")?.into();
        Some(Self {
            harness: from
                .text("harness")
                .map_or_else(|| runner.clone(), Into::into),
            runner,
            session: from.text("session")?.into(),
        })
    }
}
