//! What the profile consists of, and what may stand in it.

use std::{fmt, sync::Arc};

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};

/// A workspace or a project, in which the person knows something. Two computers that have the same one call it by the same id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Scope {
    /// Which of the two it is.
    pub kind: ScopeKind,
    /// Its id.
    pub id: Arc<str>,
}

/// What somebody knows something in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ScopeKind {
    /// A workspace. It counts in all of its projects that have no line of their own.
    Workspace,
    /// A project.
    Project,
}

/// How technical the person is. This also decides what the app itself shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Technical {
    /// "Everyday"
    Everyday,
    /// "Computer-savvy"
    ComputerSavvy,
    /// "Hacker"
    Hacker,
}

/// How long the replies of Fonsos are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ReplyLength {
    /// "Concise"
    Concise,
    /// "Balanced"
    Balanced,
    /// "Detailed"
    Detailed,
}

/// One line of the profile.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum What {
    /// The full name.
    Name,
    /// What Fonsos call the person.
    Called,
    /// The pronouns.
    Pronouns,
    /// How technical the person is.
    Technical,
    /// How long replies are.
    ReplyLength,
    /// The time zone.
    TimeZone,
    /// What the person knows in this workspace or project.
    Knows(Scope),
}

/// What the person wants a line to be.
#[derive(Clone, PartialEq, Eq)]
pub enum Change {
    /// The full name. An empty text clears it, like each of the texts here.
    Name(String),
    /// What Fonsos call the person.
    Called(String),
    /// The pronouns.
    Pronouns(String),
    /// How technical the person is.
    Technical(Technical),
    /// How long replies are.
    ReplyLength(ReplyLength),
    /// A zone's name as Android has it, such as `Europe/Berlin`. `None` clears it, which no screen offers today.
    TimeZone(Option<String>),
    /// What the person knows in a workspace or a project.
    Knows(Scope, String),
}

/// What is wrong with a text, before anybody has seen it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// "Use at most 64 characters.", with the number that holds for this line.
    TooLong {
        /// The number.
        most: usize,
    },
    /// "Use one line."
    NotOneLine,
}

impl What {
    /// How many characters may stand there. `None` for what is chosen and not written.
    pub fn limit(&self) -> Option<usize> {
        match self {
            Self::Name | Self::Called => Some(64),
            Self::Pronouns => Some(32),
            Self::Knows(_) => Some(300),
            Self::Technical | Self::ReplyLength | Self::TimeZone => None,
        }
    }

    /// What is wrong with this text, for each letter that the person types. The computers count Unicode's characters, without the
    /// blanks around the text, and so does this.
    pub fn problem(&self, text: &str) -> Option<Problem> {
        let text = text.trim();
        let limit = self.limit()?;
        if text.contains(is_line_break) {
            return Some(Problem::NotOneLine);
        }
        (text.chars().nth(limit).is_some()).then_some(Problem::TooLong { most: limit })
    }

    fn word(&self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Called => "address_as",
            Self::Pronouns => "pronouns",
            Self::Technical => "computer_savviness",
            Self::ReplyLength => "verbosity",
            Self::TimeZone => "time_zone",
            Self::Knows(_) => "expertise",
        }
    }
}

fn is_line_break(sign: char) -> bool {
    matches!(sign, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

impl Change {
    /// The line that it's about.
    pub fn what(&self) -> What {
        match self {
            Self::Name(_) => What::Name,
            Self::Called(_) => What::Called,
            Self::Pronouns(_) => What::Pronouns,
            Self::Technical(_) => What::Technical,
            Self::ReplyLength(_) => What::ReplyLength,
            Self::TimeZone(_) => What::TimeZone,
            Self::Knows(scope, _) => What::Knows(scope.clone()),
        }
    }

    /// What is wrong with it, if it's a text.
    pub(crate) fn problem(&self) -> Option<Problem> {
        match self {
            Self::Name(text) | Self::Called(text) | Self::Pronouns(text) | Self::Knows(_, text) => {
                self.what().problem(text)
            }
            Self::Technical(_) | Self::ReplyLength(_) | Self::TimeZone(_) => None,
        }
    }

    /// The text as the computers will hold it. `None` if it clears the line, or if it isn't a text.
    pub(crate) fn text(&self) -> Option<&str> {
        let text = match self {
            Self::Name(text) | Self::Called(text) | Self::Pronouns(text) | Self::Knows(_, text) => {
                text
            }
            Self::TimeZone(zone) => zone.as_ref()?,
            Self::Technical(_) | Self::ReplyLength(_) => return None,
        };
        Some(text.trim()).filter(|text| !text.is_empty())
    }

    /// The parameters of `user.set`. A repeated request with the same key changes nothing a second time.
    pub(crate) fn params(&self, request_key: &str) -> String {
        let what = self.what();
        let value = match self {
            Self::Technical(level) => json!(level.number()),
            Self::ReplyLength(length) => json!(length.word()),
            _ => json!(self.text()),
        };
        let mut params = json!({
            "field": what.word(), "request_key": request_key, "value": value,
        });
        if let What::Knows(Scope { kind, id }) = &what {
            params["scope"] = json!({ "id": &**id, "kind": kind.word() });
        }
        params.to_string()
    }
}

/// Without the words: they are private.
impl fmt::Debug for Change {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Change({})", self.what().word())
    }
}

impl ScopeKind {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Project => "project",
        }
    }
}

impl Technical {
    fn number(self) -> u8 {
        match self {
            Self::Everyday => 1,
            Self::ComputerSavvy => 2,
            Self::Hacker => 3,
        }
    }

    pub(crate) fn of(value: &Json) -> Option<Self> {
        let all = [Self::Everyday, Self::ComputerSavvy, Self::Hacker];
        let number = value.as_u64()?;
        all.into_iter().find(|it| u64::from(it.number()) == number)
    }
}

impl ReplyLength {
    fn word(self) -> &'static str {
        match self {
            Self::Concise => "concise",
            Self::Balanced => "balanced",
            Self::Detailed => "detailed",
        }
    }

    pub(crate) fn of(value: &Json) -> Option<Self> {
        let all = [Self::Concise, Self::Balanced, Self::Detailed];
        let word = value.as_str()?;
        all.into_iter().find(|it| it.word() == word)
    }
}
