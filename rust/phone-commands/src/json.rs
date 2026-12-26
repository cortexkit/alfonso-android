//! Reading JSON member by member, so that one that can't be read costs only itself.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

/// The members of a JSON object.
#[derive(Deserialize)]
#[serde(transparent)]
pub(crate) struct Members(BTreeMap<String, Box<RawValue>>);

impl Members {
    pub fn of(raw: &str) -> Option<Self> {
        serde_json::from_str(raw).ok()
    }

    /// The body of an answer, out of its `{"result": ...}` if it stands in one.
    pub fn of_body(bytes: &[u8]) -> Option<Self> {
        let whole: Self = serde_json::from_slice(bytes).ok()?;
        match whole.raw("result") {
            Some(result) => Self::of(result.get()),
            None => Some(whole),
        }
    }

    /// A member with the bytes that it came with. A null is a member, too.
    pub fn raw(&self, name: &str) -> Option<&RawValue> {
        self.0.get(name).map(|raw| &**raw)
    }

    /// A member of this type. `None` when it isn't there or is something else.
    pub fn get<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_str(self.raw(name)?.get()).ok()
    }

    pub fn text(&self, name: &str) -> Option<String> {
        self.get(name)
    }

    /// A text with at least one letter.
    pub fn filled(&self, name: &str) -> Option<String> {
        self.text(name).filter(|text| !text.is_empty())
    }

    pub fn members(&self, name: &str) -> Option<Self> {
        Self::of(self.raw(name)?.get())
    }

    pub fn list(&self, name: &str) -> Option<Vec<Box<RawValue>>> {
        self.get(name)
    }

    pub fn is_there(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
}
