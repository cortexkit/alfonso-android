//! Reading JSON member by member, so that one broken member doesn't cost its neighbours.

use std::{fmt, sync::Arc};

use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::value::RawValue;

/// An object's members, each still unread.
pub(crate) struct Members<'a>(Vec<(String, &'a RawValue)>);

/// What stands under one name.
pub(crate) enum Member<T> {
    /// The name isn't there, or there with `null`.
    Absent,
    Is(T),
    /// It's there with something else than expected, or more than once.
    Broken,
}

impl<T> Member<T> {
    /// What it is. A broken one is as if it weren't there, which is right only for what is shown and decides nothing.
    pub(crate) fn if_readable(self) -> Option<T> {
        match self {
            Self::Is(value) => Some(value),
            Self::Absent | Self::Broken => None,
        }
    }

    /// `None` if it's broken.
    pub(crate) fn unless_broken(self) -> Option<Option<T>> {
        match self {
            Self::Is(value) => Some(Some(value)),
            Self::Absent => Some(None),
            Self::Broken => None,
        }
    }
}

/// The answer as it came, bare or inside `{"result": ...}`.
pub(crate) fn raw_of_answer(body: &[u8]) -> Option<&RawValue> {
    let whole: &RawValue = serde_json::from_slice(body).ok()?;
    let members = Members::of(whole)?;
    Some(members.raw("result").unwrap_or(whole))
}

impl<'a> Members<'a> {
    /// The whole answer, bare or inside `{"result": ...}`.
    pub(crate) fn of_answer(body: &'a [u8]) -> Option<Self> {
        let members = Self::of(serde_json::from_slice(body).ok()?)?;
        match members.raw("result") {
            Some(result) => Self::of(result),
            None => Some(members),
        }
    }

    /// `None` if it isn't an object.
    pub(crate) fn of(raw: &'a RawValue) -> Option<Self> {
        serde_json::from_str(raw.get()).ok()
    }

    /// The first value with this name, unread.
    fn raw(&self, name: &str) -> Option<&'a RawValue> {
        let found = self.0.iter().find(|(member, _)| member == name);
        found.map(|(_, raw)| *raw)
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.raw(name).is_some()
    }

    pub(crate) fn get<T: Deserialize<'a>>(&self, name: &str) -> Member<T> {
        let mut found = self.0.iter().filter(|(member, _)| member == name);
        match (found.next(), found.next()) {
            (None, _) => Member::Absent,
            (Some(_), Some(_)) => Member::Broken,
            (Some((_, raw)), None) if raw.get() == "null" => Member::Absent,
            (Some((_, raw)), None) => {
                serde_json::from_str(raw.get()).map_or(Member::Broken, Member::Is)
            }
        }
    }

    pub(crate) fn read<T: Deserialize<'a>>(&self, name: &str) -> Option<T> {
        self.get(name).if_readable()
    }

    pub(crate) fn text(&self, name: &str) -> Option<Arc<str>> {
        self.read::<String>(name).map(Into::into)
    }

    pub(crate) fn texts(&self, name: &str) -> Option<Vec<Arc<str>>> {
        let texts: Vec<String> = self.read(name)?;
        Some(texts.into_iter().map(Into::into).collect())
    }

    /// A text for the person that isn't blank.
    pub(crate) fn words(&self, name: &str) -> Option<Arc<str>> {
        let words: String = self.read(name)?;
        let words = words.trim();
        (!words.is_empty()).then(|| words.into())
    }

    pub(crate) fn list(&self, name: &str) -> Option<Vec<&'a RawValue>> {
        self.read(name)
    }

    pub(crate) fn object(&self, name: &str) -> Option<Self> {
        Self::of(self.raw(name)?)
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
