//! Reading JSON member by member, so that one broken member doesn't cost its neighbours.

use std::fmt;

use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::value::RawValue;

/// Why a whole answer, a notice or a row can't be read: it isn't JSON, or not of the shape it should have.
///
/// Its text names members and positions and never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unexpected(String);

impl Unexpected {
    pub(crate) fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }

    /// What is wrong, in one line.
    pub fn reason(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "nothing of a room: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// The largest whole number that every program which reads JSON writes and reads the same.
const LARGEST: u64 = 1 << 53;

/// What stands under one name in an object.
pub(crate) enum Member<'a> {
    /// Nothing, or `null`, which computers send for the same thing.
    Absent,
    /// The name is there more than once, and nobody can say which of them counts.
    Unclear,
    /// One value, still unread.
    Value(&'a RawValue),
}

/// An object's members, each still unread.
pub(crate) struct Members<'a>(Vec<(String, &'a RawValue)>);

impl<'a> Members<'a> {
    /// The whole answer. It may be bare or stand inside `{"result": ...}`.
    pub(crate) fn of_answer(body: &'a [u8]) -> Result<Self, Unexpected> {
        let raw: &RawValue = serde_json::from_slice(body).map_err(|error| {
            let (line, column) = (error.line(), error.column());
            Unexpected::new(format!("broken JSON (line {line}, column {column})"))
        })?;
        let not_an_object = || Unexpected::new("not an object");
        let members = Self::of(raw).ok_or_else(not_an_object)?;
        match members.get("result") {
            Member::Value(result) => Self::of(result).ok_or_else(not_an_object),
            _ => Ok(members),
        }
    }

    /// `None` if it isn't an object.
    pub(crate) fn of(raw: &'a RawValue) -> Option<Self> {
        serde_json::from_str(raw.get()).ok()
    }

    pub(crate) fn get(&self, name: &str) -> Member<'a> {
        let mut found = self.0.iter().filter(|(member, _)| member == name);
        match (found.next(), found.next()) {
            (Some(_), Some(_)) => Member::Unclear,
            (Some((_, raw)), None) if raw.get() != "null" => Member::Value(raw),
            _ => Member::Absent,
        }
    }

    /// A member that can be read as a `T`.
    fn read<T: Deserialize<'a>>(&self, name: &str) -> Option<T> {
        match self.get(name) {
            Member::Value(raw) => serde_json::from_str(raw.get()).ok(),
            _ => None,
        }
    }

    /// A text as it came, which may be empty.
    pub(crate) fn any_text(&self, name: &str) -> Option<String> {
        self.read(name)
    }

    /// A text with something in it, as it came.
    pub(crate) fn text(&self, name: &str) -> Option<String> {
        self.read::<String>(name)
            .filter(|text| !text.trim().is_empty())
    }

    /// A moment, in Unix milliseconds.
    pub(crate) fn moment(&self, name: &str) -> Option<i64> {
        self.read(name)
    }

    /// A number of an event or a count. One that no computer reaches by counting is as good as none: believed, it would
    /// make the room wait for events after it for ever.
    pub(crate) fn number(&self, name: &str) -> Option<u64> {
        self.read(name).filter(|number| *number <= LARGEST)
    }

    pub(crate) fn truth(&self, name: &str) -> Option<bool> {
        self.read(name)
    }

    /// Whether anything stands under the name, readable or not.
    pub(crate) fn has(&self, name: &str) -> bool {
        !matches!(self.get(name), Member::Absent)
    }

    pub(crate) fn is_true(&self, name: &str) -> bool {
        self.truth(name) == Some(true)
    }

    pub(crate) fn list(&self, name: &str) -> Option<Vec<&'a RawValue>> {
        self.read(name)
    }

    pub(crate) fn object(&self, name: &str) -> Option<Self> {
        match self.get(name) {
            Member::Value(raw) => Self::of(raw),
            _ => None,
        }
    }
}

impl<'de> Deserialize<'de> for Members<'de> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Each;

        impl<'de> Visitor<'de> for Each {
            type Value = Members<'de>;

            fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
                to.write_str("an object")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Members(members))
            }
        }

        from.deserialize_map(Each)
    }
}
