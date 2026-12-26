//! What mustn't stand in a record.
//!
//! The library's cards are made for showing, and their `Debug` has the 12 digits of a device that wants to join. Whoever reads
//! them in a record of the app could let that device in without having seen it. So nothing of this crate shows them.

use std::fmt;

use zeroize::Zeroizing;

/// Something that is passed on and never written down: its `Debug` is empty.
#[derive(Clone, PartialEq, Eq)]
pub struct Private<T>(pub T);

impl<T> fmt::Debug for Private<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Private(…)")
    }
}

/// What stands in the field for the code. It's wiped from memory after the comparison.
pub struct Typed(pub(crate) Zeroizing<String>);

impl Typed {
    /// Takes the text as the person has typed or pasted it, whole.
    pub fn new(text: impl Into<String>) -> Self {
        Self(Zeroizing::new(text.into()))
    }
}

impl Clone for Typed {
    fn clone(&self) -> Self {
        Self::new(self.0.as_str())
    }
}

impl PartialEq for Typed {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl fmt::Debug for Typed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Typed(…)")
    }
}

/// The 12 digits of a device that is being removed, in three groups of four, to be shown and typed again.
///
/// There's none of a device that wants to join: the page only says that its code has to be typed from its own screen.
#[derive(Clone, PartialEq, Eq)]
pub struct Digits(pub(crate) String);

impl Digits {
    /// Any text, for the tests of those who only carry it.
    #[doc(hidden)]
    pub fn for_tests(text: impl Into<String>) -> Self {
        Self(text.into())
    }

    /// The digits as they're shown: `1234-5678-9012`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Digits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Digits(…)")
    }
}
