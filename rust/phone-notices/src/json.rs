//! Reading JSON member by member, so that one broken member doesn't cost its neighbours.

use std::fmt;
use std::sync::Arc;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

use crate::limits;

/// Why a whole answer can't be read.
///
/// Its text names members and positions and never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unexpected(&'static str);

impl Unexpected {
    pub(crate) fn new(reason: &'static str) -> Self {
        Self(reason)
    }
}

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "not an answer about notices: {}", self.0)
    }
}

impl std::error::Error for Unexpected {}

/// An object's members, each still unread.
pub(crate) struct Members<'a>(Vec<(String, &'a RawValue)>);

impl<'a> Members<'a> {
    /// The whole answer. It may be bare or stand inside `{"result": ...}`.
    pub(crate) fn of_answer(body: &'a [u8]) -> Result<Self, Unexpected> {
        if body.len() > limits::ANSWER {
            return Err(Unexpected::new("too long"));
        }
        let raw: &RawValue =
            serde_json::from_slice(body).map_err(|_| Unexpected::new("broken JSON"))?;
        let members = Self::of(raw).ok_or(Unexpected::new("not an object"))?;
        match members.object("result") {
            Some(result) => Ok(result),
            None => Ok(members),
        }
    }

    /// `None` if it isn't an object.
    pub(crate) fn of(raw: &'a RawValue) -> Option<Self> {
        serde_json::from_str(raw.get()).ok()
    }

    /// What stands under this name. `None` when there's nothing, or `null`, or two things of which nobody can say which one counts.
    pub(crate) fn get(&self, name: &str) -> Option<&'a RawValue> {
        let mut found = self.0.iter().filter(|(member, _)| member == name);
        match (found.next(), found.next()) {
            (Some((_, raw)), None) if raw.get() != "null" => Some(raw),
            _ => None,
        }
    }

    fn read<T: Deserialize<'a>>(&self, name: &str) -> Option<T> {
        serde_json::from_str(self.get(name)?.get()).ok()
    }

    /// A text as it came, also an empty one.
    pub(crate) fn text(&self, name: &str) -> Option<String> {
        self.read(name)
    }

    /// Something that is only compared and sent back. It's never changed: one that is too long is none.
    pub(crate) fn id(&self, name: &str) -> Option<Arc<str>> {
        let id = self.text(name)?;
        (!id.trim().is_empty() && id.len() <= limits::ID).then(|| id.into())
    }

    pub(crate) fn number(&self, name: &str) -> Option<i64> {
        self.read(name)
    }

    pub(crate) fn list(&self, name: &str) -> Option<Vec<&'a RawValue>> {
        self.read(name)
    }

    pub(crate) fn object(&self, name: &str) -> Option<Self> {
        Self::of(self.get(name)?)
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
