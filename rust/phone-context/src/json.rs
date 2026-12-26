//! Reading JSON member by member, so that one broken member doesn't cost its neighbours.

use std::{borrow::Cow, fmt};

use serde::{
    Deserialize, Deserializer,
    de::{Error, MapAccess, Visitor},
};
use serde_json::value::RawValue;

/// Why a whole answer can't be read: it isn't JSON, or not of the shape that was asked for.
///
/// Its text names members and positions and never quotes the answer, so it can go to a log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unexpected(String);

impl Unexpected {
    pub(crate) fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }

    pub(crate) fn missing(name: &str) -> Self {
        Self(format!("`{name}` is missing or of another kind"))
    }
}

impl fmt::Display for Unexpected {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(&self.0)
    }
}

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
pub(crate) struct Members<'a>(Vec<(Name<'a>, &'a RawValue)>);

impl<'a> Members<'a> {
    /// The whole answer. It may be bare or stand inside `{"result": ...}`.
    pub(crate) fn of_answer(body: &'a [u8]) -> Result<Self, Unexpected> {
        let members: Self = serde_json::from_slice(body).map_err(|error| {
            let (line, column) = (error.line(), error.column());
            Unexpected::new(format!("no JSON object (line {line}, column {column})"))
        })?;
        match members.get("result") {
            Member::Value(result) => {
                Self::of(result).ok_or_else(|| Unexpected::new("the result isn't an object"))
            }
            _ => Ok(members),
        }
    }

    /// `None` if it isn't an object.
    pub(crate) fn of(raw: &'a RawValue) -> Option<Self> {
        serde_json::from_str(raw.get()).ok()
    }

    pub(crate) fn get(&self, name: &str) -> Member<'a> {
        let mut found = self.0.iter().filter(|(member, _)| member.0 == name);
        match (found.next(), found.next()) {
            (Some(_), Some(_)) => Member::Unclear,
            (Some((_, raw)), None) if raw.get() != "null" => Member::Value(raw),
            _ => Member::Absent,
        }
    }

    /// A member that can be read as a `T`.
    pub(crate) fn read<T: Deserialize<'a>>(&self, name: &str) -> Option<T> {
        match self.get(name) {
            Member::Value(raw) => serde_json::from_str(raw.get()).ok(),
            _ => None,
        }
    }

    /// A text with something in it, as it came.
    pub(crate) fn text(&self, name: &str) -> Option<Cow<'a, str>> {
        let Name(text) = self.read(name)?;
        (!text.trim().is_empty()).then_some(text)
    }

    /// A count. A negative or broken one isn't a count, so it's as if it hadn't been reported.
    pub(crate) fn count(&self, name: &str) -> Option<u64> {
        self.read(name)
    }

    /// A number that isn't whole. It's read exactly, which the JSON library leaves out for speed: it can be off by the last digit.
    pub(crate) fn fraction(&self, name: &str) -> Option<f64> {
        match self.get(name) {
            Member::Value(raw) => raw.get().parse().ok(),
            _ => None,
        }
    }

    /// A moment in milliseconds since 1970.
    pub(crate) fn moment(&self, name: &str) -> Option<i64> {
        self.read(name)
    }

    pub(crate) fn is_true(&self, name: &str) -> bool {
        self.read(name) == Some(true)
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
                // A step has about this many.
                let mut members = Vec::with_capacity(24);
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(Members(members))
            }
        }

        from.deserialize_map(Each)
    }
}

/// A text that is only copied when it has escapes. A thousand steps have twenty thousand names of members.
pub(crate) struct Name<'a>(pub Cow<'a, str>);

impl<'de> Deserialize<'de> for Name<'de> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Text;

        impl<'de> Visitor<'de> for Text {
            type Value = Name<'de>;

            fn expecting(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
                to.write_str("a text")
            }

            fn visit_borrowed_str<E: Error>(self, text: &'de str) -> Result<Self::Value, E> {
                Ok(Name(Cow::Borrowed(text)))
            }

            fn visit_str<E: Error>(self, text: &str) -> Result<Self::Value, E> {
                Ok(Name(Cow::Owned(text.to_owned())))
            }
        }

        from.deserialize_str(Text)
    }
}
