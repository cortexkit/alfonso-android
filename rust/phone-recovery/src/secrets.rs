//! The two secrets that cross the border of this crate. Both wipe themselves, and neither can be printed.

use std::fmt;

use cortexkit_recovery_file::{PrfOutput, RecoveryKey, encode_words};
use zeroize::Zeroizing;

/// What a passkey has given for its input: the first result of WebAuthn's `prf`. Together with the locked file it gives the
/// recovery key.
///
/// It can't be copied. The bytes from which it's made are wiped with it, and any other copy is the caller's to wipe.
pub struct LockingValue(Zeroizing<Vec<u8>>);

impl LockingValue {
    /// Takes the bytes as Android gives them, whatever their number is. Whether they can lock a file is decided here.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// The value for the library. `None` if it's none at all: another length, or only zeros. Some passkeys answer that way
    /// when they can't lock anything.
    pub(crate) fn output(&self) -> Option<PrfOutput> {
        let output = PrfOutput::new(self.0.as_slice().try_into().ok()?);
        is_usable(&output).then_some(output)
    }
}

// TODO: this becomes a call of the library's own `PrfOutput::is_usable()`, which its published version has.
fn is_usable(output: &PrfOutput) -> bool {
    // Every byte is looked at, so the time that this takes says nothing about the value.
    output.expose().iter().fold(0, |seen, byte| seen | byte) != 0
}

/// Nothing of it, not even its length.
impl fmt::Debug for LockingValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LockingValue(..)")
    }
}

/// The 24 recovery words, in their order. Whoever has them can open the vault's backup.
///
/// They wipe themselves with their last holder. So the screen takes them from the page, draws them and lets go of the page.
pub struct Words(Vec<Zeroizing<String>>);

impl Words {
    pub(crate) fn of(key: &RecoveryKey) -> Self {
        let text = encode_words(key);
        let words = text.expose().split(' ');
        Self(words.map(|word| Zeroizing::new(word.to_owned())).collect())
    }

    /// Any words, for the tests of those who only carry them.
    #[doc(hidden)]
    pub fn for_tests(words: &[&str]) -> Self {
        let words = words.iter().map(|word| Zeroizing::new((*word).to_owned()));
        Self(words.collect())
    }

    /// The words as a list of 24. The first one has the number 1 on the screen.
    pub fn list(&self) -> impl ExactSizeIterator<Item = &str> {
        self.0.iter().map(|word| word.as_str())
    }
}

/// None of the words.
impl fmt::Debug for Words {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Words(..)")
    }
}
