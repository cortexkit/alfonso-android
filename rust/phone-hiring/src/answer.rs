//! What has come of one send of a hire.

use phone_merge::FonsoId;
use serde_json::Value;

use crate::json::{body, there};

/// How a send has ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The Fonso is hired, and its first chat runs.
    Started {
        /// The Fonso.
        fonso: Option<FonsoId>,
    },
    /// The computer has stopped in the middle, and goes on from there when it gets the same request once more.
    Failed {
        /// The step that didn't work. `None` for one that this version doesn't know.
        step: Option<Step>,
        /// Why.
        why: Reason,
        /// The Fonso, if it's there already.
        fonso: Option<FonsoId>,
    },
    /// The computer has decided that it doesn't hire.
    Refused {
        /// Why.
        why: Reason,
        /// A Fonso that this request has made all the same.
        fonso: Option<FonsoId>,
    },
    /// An error came in the place of an answer.
    Error {
        /// Which one.
        why: Reason,
    },
    /// The hire was stopped on the computer, and nothing carries on with it.
    Abandoned {
        /// Why.
        why: Reason,
        /// The Fonso, if it's there already.
        fonso: Option<FonsoId>,
    },
    /// The computer couldn't pass it on, so surely nothing has happened.
    DidNotRun,
    /// There was no answer. The hire may have been made, and may still be going on.
    NoAnswer,
    /// There was an answer, and this version can't read it.
    Unreadable {
        /// The Fonso, if that much can be read.
        fonso: Option<FonsoId>,
    },
}

/// The computer's word for a reason. The screens have a sentence for each known one, and a general one for the others.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reason {
    /// The code.
    pub code: Option<String>,
    /// With `identity_refused`: another Fonso of this workspace has the name. Nothing else of the computer's detail is known by
    /// heart, and it isn't shown.
    pub name_taken: bool,
}

/// The four steps of a hire, as the page lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    /// Make the Fonso.
    Make,
    /// Give it its persona and what it's in charge of.
    Persona,
    /// Start its first chat.
    Start,
    /// Tell it who hired it and who it reports to.
    Tell,
}

/// The codes with which a computer says that it couldn't pass the call on at the moment.
const NOT_PASSED_ON: [&str; 4] = [
    "provider_unavailable",
    "module_warming",
    "module_reloading",
    "target_unavailable",
];

/// The computer has passed the call on, and there was no answer in time.
const NO_ANSWER: &str = "module_timeout";

impl Heard {
    /// Reads the body of an answer to `agent.hire`.
    pub fn read(bytes: &[u8]) -> Self {
        let Some(body) = body(bytes) else {
            return Self::Unreadable { fonso: None };
        };
        let error = body.get("error").unwrap_or(&body);
        let why = Reason::of(&body);
        let fonso = (body.get("agent_id").and_then(Value::as_str))
            .filter(|id| !id.trim().is_empty())
            .map(FonsoId::from);
        match body.get("state").and_then(Value::as_str) {
            Some("started") => Self::Started { fonso },
            Some("failed") => Self::Failed {
                step: body.get("step").and_then(Value::as_str).and_then(Step::of),
                why,
                fonso,
            },
            Some("refused") => Self::Refused { why, fonso },
            Some("abandoned") => Self::Abandoned { why, fonso },
            // Some services write an error like an answer.
            None if fonso.is_none() && body.get("state").is_none() => {
                match error.get("code").and_then(Value::as_str) {
                    Some(code) => Self::error(code, there(error, "detail")),
                    None => Self::Unreadable { fonso },
                }
            }
            _ => Self::Unreadable { fonso },
        }
    }

    /// An error that came in the place of an answer, with its code.
    pub fn refused(code: &str, detail: Option<&[u8]>) -> Self {
        let detail: Option<Value> = detail.and_then(|detail| serde_json::from_slice(detail).ok());
        Self::error(code, detail.as_ref())
    }

    fn error(code: &str, detail: Option<&Value>) -> Self {
        match code {
            NO_ANSWER => Self::NoAnswer,
            code if NOT_PASSED_ON.contains(&code) => Self::DidNotRun,
            code => Self::Error {
                why: Reason {
                    code: Some(code.to_owned()),
                    name_taken: is_name_taken(detail),
                },
            },
        }
    }

    /// The Fonso that the computer has named.
    pub fn fonso(&self) -> Option<&FonsoId> {
        match self {
            Self::Started { fonso }
            | Self::Failed { fonso, .. }
            | Self::Refused { fonso, .. }
            | Self::Abandoned { fonso, .. }
            | Self::Unreadable { fonso } => fonso.as_ref(),
            Self::Error { .. } | Self::DidNotRun | Self::NoAnswer => None,
        }
    }

    /// The reason that the computer has given.
    pub fn why(&self) -> Option<&Reason> {
        match self {
            Self::Failed { why, .. }
            | Self::Refused { why, .. }
            | Self::Error { why }
            | Self::Abandoned { why, .. } => Some(why),
            Self::Started { .. } | Self::DidNotRun | Self::NoAnswer | Self::Unreadable { .. } => {
                None
            }
        }
    }
}

impl Reason {
    fn of(from: &Value) -> Self {
        Self {
            code: from.get("code").and_then(Value::as_str).map(Into::into),
            name_taken: is_name_taken(from.get("detail")),
        }
    }

    /// A code alone.
    pub fn code(code: &str) -> Self {
        Self {
            code: Some(code.to_owned()),
            name_taken: false,
        }
    }

    pub(crate) fn is(&self, code: &str) -> bool {
        self.code.as_deref() == Some(code)
    }
}

fn is_name_taken(detail: Option<&Value>) -> bool {
    detail.and_then(Value::as_str) == Some("name_taken")
}

impl Step {
    /// The computer has six steps, and the page puts two of them together twice.
    fn of(letter: &str) -> Option<Self> {
        match letter {
            "a" | "b" => Some(Self::Make),
            "c" => Some(Self::Persona),
            "d" => Some(Self::Start),
            "e" | "f" => Some(Self::Tell),
            _ => None,
        }
    }
}
