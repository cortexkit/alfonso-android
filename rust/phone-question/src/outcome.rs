//! How a question stands, for whoever only names it, such as a row of a chat: from the same record as the page, without anything that only
//! the page shows.

use phone_merge::{FonsoId, Millis};
use serde_json::Value;

use crate::record::{Ending, ending, in_answer, list, recipient, text};

/// How a question stands, by an answer of `ask.get`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Whether it has ended, and how.
    pub stands: OutcomeStands,
    /// The Fonso that has the question in the person's place, or had it when it ended.
    pub recipient: Option<OutcomeRecipient>,
    /// The recorded answer: the label of an option, words, or the answers of a form as one text.
    pub answer: Option<String>,
    /// The labels of its options.
    pub options: Vec<String>,
    /// It's a form.
    pub is_form: bool,
}

/// Whether a question has ended, and how. Each end has its moment, which is 0 when it can't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutcomeStands {
    /// Somebody still has to answer it.
    Open,
    /// It was answered.
    Answered {
        /// When.
        at: Millis,
        /// The Fonso that asked has the answer.
        is_delivered: bool,
    },
    /// The person has dismissed it.
    Dismissed {
        /// When.
        at: Millis,
        /// What they said about it.
        note: Option<String>,
    },
    /// It was withdrawn before anybody answered.
    Canceled {
        /// When.
        at: Millis,
        /// The service's word for the reason.
        why: Option<String>,
    },
    /// Its time ran out, and the Fonso went on.
    WentAhead {
        /// When.
        at: Millis,
        /// With what, if the question had said it.
        with: Option<String>,
    },
}

/// A Fonso that a question went to. Either part is missing when it can't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutcomeRecipient {
    /// Its id.
    pub fonso: Option<FonsoId>,
    /// Its name, as it was when it was asked.
    pub name: Option<String>,
}

/// The answer isn't the record of the question that was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotARecord;

impl Outcome {
    /// Reads the answer to the `ask.get` of this question. `Ok(None)` when the computer doesn't keep it any more.
    pub fn read(body: &[u8], question: &str) -> Result<Option<Self>, NotARecord> {
        let Some(raw) = in_answer(body).map_err(|()| NotARecord)? else {
            return Ok(None);
        };
        let whole: Value = serde_json::from_str(raw.get()).map_err(|_| NotARecord)?;
        if text(&whole, "requestID").as_deref() != Some(question) {
            return Err(NotARecord);
        }
        let mut answer = text(&whole, "answer");
        let stands = match ending(&whole) {
            None => OutcomeStands::Open,
            Some(Ending::Answered { at, is_delivered }) => {
                OutcomeStands::Answered { at, is_delivered }
            }
            Some(Ending::Dismissed { at }) => OutcomeStands::Dismissed {
                at,
                // The service writes the note of a dismissal where an answer would stand.
                note: answer.take(),
            },
            Some(Ending::Canceled { at, why }) => OutcomeStands::Canceled { at, why },
            Some(Ending::WentAhead { at }) => OutcomeStands::WentAhead {
                at,
                with: text(&whole, "defaultDecision"),
            },
        };
        let options = list(&whole, "options").iter();
        Ok(Some(Self {
            answer: answer.filter(|_| matches!(stands, OutcomeStands::Answered { .. })),
            stands,
            recipient: recipient(&whole).map(|its| OutcomeRecipient {
                fonso: its.fonso,
                name: its.name.map(|name| name.to_string()),
            }),
            options: options.filter_map(|its| text(its, "label")).collect(),
            is_form: whole.get("answerKind").and_then(Value::as_str) == Some("form"),
        }))
    }
}
