//! Words of a person, which must not get into a log.

use std::fmt;

/// Something that the person has written. [`Debug`](fmt::Debug) only says how long it is.
#[derive(Clone, PartialEq, Eq)]
pub struct Words(String);

impl Words {
    /// The words themselves.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether the computer holds the same words. It cuts off the blanks around them.
    pub(crate) fn is(&self, theirs: &str) -> bool {
        self.0.trim() == theirs.trim()
    }
}

impl<T: Into<String>> From<T> for Words {
    fn from(words: T) -> Self {
        Self(words.into())
    }
}

impl fmt::Debug for Words {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Words({} bytes)", self.0.len())
    }
}
