//! Why a recording couldn't be turned into text, and what the person can do about it.

use serde::{Deserialize, Serialize};

use crate::wire::Refusal;

/// Why a recording couldn't be turned into text. The recording is still there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    /// What the page says.
    pub why: Why,
    /// The computer's code for it, for the details. Never its sentence.
    pub code: Option<String>,
}

/// See [`Failure`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The engine has heard no words.
    NothingSaid,
    /// A spending limit is reached.
    SpendingLimit {
        /// The approval that would lift it, if there is one.
        card: Option<String>,
    },
    /// CortexKit, which makes the list of models that the computers use, doesn't trust it any more.
    ModelListWithdrawn,
    /// It can't be checked just now whether the list of models is still good.
    ModelListUnchecked,
    /// There is no list of models just now.
    ModelListMissing,
    /// A setting keeps speech on the person's own devices, and the computer has no engine of its own.
    StaysOnDevices,
    /// The computer has said that it doesn't give the word list, so nobody knows where the speech may go.
    WordListRefused,
    /// No engine can be used.
    NoEngine,
    /// There are engines, and none of them takes this recording.
    NoEngineForThis,
    /// The computer isn't there, or it doesn't answer.
    NotAnswering,
    /// The computer isn't paired any more, and nobody can ask it what became of the recording.
    NotPaired,
    /// The computer doesn't offer this to this phone.
    NotOffered,
    /// It's still being turned into text, and it takes long.
    TakesLong,
    /// The recording is larger than what the engine takes.
    TooLarge,
    /// The recording has arrived with other bytes, again and again.
    Damaged,
    /// The file is gone. Nothing can be done about it.
    FileGone,
    /// Somebody has ended the job.
    Ended,
    /// The computer has answered something that this version can't read.
    Unreadable,
    /// Something else. The code says what.
    Refused,
}

/// What stands beside "Discard".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offers {
    /// "Try again".
    pub try_again: bool,
    /// The way to this approval.
    pub card: Option<String>,
}

impl Failure {
    /// What the person can do, beside throwing the recording away.
    pub fn offers(&self) -> Offers {
        Offers {
            try_again: self.why != Why::FileGone,
            card: match &self.why {
                Why::SpendingLimit { card } => card.clone(),
                _ => None,
            },
        }
    }

    pub(crate) fn of(refusal: &Refusal) -> Self {
        let reason = refusal.reason.as_deref();
        let why = match (&refusal.code[..], reason) {
            ("spend_limit_reached", _) => Why::SpendingLimit {
                card: refusal.card.clone(),
            },
            ("engine_unavailable", Some("catalog_withdrawn")) => Why::ModelListWithdrawn,
            ("engine_unavailable", Some("catalog_unchecked")) => Why::ModelListUnchecked,
            ("engine_unavailable", Some("catalog_unavailable")) => Why::ModelListMissing,
            ("engine_empty_result", _) => Why::NothingSaid,
            ("privacy_local_only", _) => Why::StaysOnDevices,
            ("no_route", Some("missing_capability")) => Why::NoEngineForThis,
            ("no_route", _) => Why::NoEngine,
            ("input_too_large", _) => Why::TooLarge,
            (code, _) if is_not_offered(code) => Why::NotOffered,
            _ => Why::Refused,
        };
        // When one service refuses because another one has refused it, the other one's code is nearer to the reason.
        let code = refusal.routing_code.as_ref().unwrap_or(&refusal.code);
        Self {
            why,
            code: Some(code.clone()),
        }
    }
}

impl From<Why> for Failure {
    fn from(why: Why) -> Self {
        Self { why, code: None }
    }
}

/// The computer or its settings don't let this phone call this.
pub(crate) fn is_not_offered(code: &str) -> bool {
    matches!(
        code,
        "unknown_module"
            | "target_unavailable"
            | "unauthorized"
            | "forbidden"
            | "consumer_not_owned"
            | "unknown_consumer"
    )
}
