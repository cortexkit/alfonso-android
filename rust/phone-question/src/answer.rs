//! An answer, and whether a recorded one is the same.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value, json};

/// What a person answers.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    /// To a plain question: the label of an option, or their own words.
    Words(String),
    /// To a Fonso that proposes to hire or to retire one.
    Proposal {
        /// Yes or no.
        yes: bool,
        /// What the person says about a no.
        reply: Option<String>,
    },
    /// To a form: one answer for each question that this version knows, by the question's id. The computer gives the others
    /// their recommended answer.
    Form(BTreeMap<String, Given>),
}

/// The answer to one question of a form.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Given {
    /// One option, by its id.
    Option(String),
    /// A text.
    Text(String),
    /// A number.
    Number(f64),
    /// The person's own words in the place of an option.
    Own(String),
    /// Several options by their ids, in the order of the question, and the person's own words beside them.
    Several {
        /// The options.
        options: Vec<String>,
        /// The own words.
        own: Option<String>,
    },
}

impl Answer {
    pub(crate) fn json(&self) -> Value {
        match self {
            Self::Words(words) => words.as_str().into(),
            Self::Proposal { yes, .. } => word(*yes).into(),
            Self::Form(answers) => {
                let answers = answers.iter().map(|(id, given)| (id.clone(), given.json()));
                Value::Object(answers.collect::<Map<_, _>>())
            }
        }
    }
}

impl Given {
    fn json(&self) -> Value {
        match self {
            Self::Option(text) | Self::Text(text) => text.as_str().into(),
            Self::Number(number) => as_json(*number),
            Self::Own(words) => own(words),
            Self::Several {
                options,
                own: words,
            } => {
                let options = options.iter().map(|id| Value::from(id.as_str()));
                options.chain(words.as_deref().map(own)).collect()
            }
        }
    }

    /// Whether a computer has recorded just this. It writes 15 as 15.0.
    pub(crate) fn is(&self, recorded: &Value) -> bool {
        match self {
            Self::Number(number) => recorded.as_f64() == Some(*number),
            _ => self.json() == *recorded,
        }
    }
}

/// The word for a yes or a no to a proposal, which is the label of its option, too.
pub(crate) fn word(yes: bool) -> &'static str {
    match yes {
        true => phone_hiring::YES,
        false => phone_hiring::NO,
    }
}

/// Up to this number an `f64` holds every whole number exactly, so writing it as an `i64` changes nothing.
const EXACT: f64 = 9_007_199_254_740_992.0;

/// A question for a whole number takes no 15.0 in some readers, so a whole number is written as one.
fn as_json(number: f64) -> Value {
    if number.fract() == 0.0 && number.abs() <= EXACT {
        // It's whole and small enough, so nothing is cut off.
        #[allow(clippy::cast_possible_truncation)]
        let whole = number as i64;
        return whole.into();
    }
    Number::from_f64(number).map_or(Value::Null, Value::Number)
}

fn own(words: &str) -> Value {
    json!({ "own": words })
}

/// The person's own words in a recorded answer, if that's what it is.
pub(crate) fn own_words(value: &Value) -> Option<&str> {
    let fields = value.as_object().filter(|fields| fields.len() == 1)?;
    fields.get("own")?.as_str()
}
