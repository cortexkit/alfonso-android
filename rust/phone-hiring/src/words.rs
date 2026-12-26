//! Texts that must not get into a log.

use std::fmt;
use std::sync::Arc;

/// What a person or a Fonso has written. [`Debug`](fmt::Debug) only says how long it is. A copy shares the text.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Words(Arc<str>);

impl Words {
    /// The words themselves.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<T: Into<Arc<str>>> From<T> for Words {
    fn from(words: T) -> Self {
        Self(words.into())
    }
}

impl fmt::Debug for Words {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Words({} bytes)", self.0.len())
    }
}
