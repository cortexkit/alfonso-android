//! Texts that nobody may find later: they're wiped from memory when they're dropped, and `Debug` doesn't show them.

use std::fmt;

use serde::Serialize;
use zeroize::Zeroizing;

/// A text that must not appear in a log, and is wiped when it's dropped.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(Zeroizing<String>);

impl Secret {
    /// Takes the text over. The caller should hold no other copy of it.
    pub fn new(text: impl Into<String>) -> Self {
        Self(Zeroizing::new(text.into()))
    }

    /// The text itself, for the one place that needs it.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret")
    }
}

/// The person's email address. The page shows it, but it doesn't belong into a log either.
#[derive(Clone, PartialEq, Eq)]
pub struct Address(Secret);

impl Address {
    /// The address as it was typed, without the spaces around it.
    pub fn new(typed: &str) -> Self {
        Self(Secret::new(typed.trim()))
    }

    /// The address itself.
    pub fn as_str(&self) -> &str {
        self.0.expose()
    }
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Address")
    }
}

/// 32 bytes of the phone's random source, for the proof that a sign-in at GitHub was begun by this phone.
#[derive(Clone, PartialEq, Eq)]
pub struct RandomBytes(Zeroizing<[u8; 32]>);

impl RandomBytes {
    /// They have to be good and new each time.
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    pub(crate) fn expose(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for RandomBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RandomBytes")
    }
}

/// Writes JSON that contains secrets.
///
/// A buffer that grows leaves copies of its content behind that nobody wipes. So the length is counted first.
pub(crate) fn secret_json(value: &impl Serialize) -> Zeroizing<Vec<u8>> {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 += bytes.len();
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    let mut json = Zeroizing::new(Vec::new());
    // Neither can fail: nothing here writes to a file, and every map has texts as keys.
    if serde_json::to_writer(&mut count, value).is_ok() {
        json.reserve_exact(count.0);
        let _ = serde_json::to_writer(&mut *json, value);
    }
    json
}

/// The same as a text, for the body of a request.
pub(crate) fn secret_body(value: &impl Serialize) -> Secret {
    let mut json = secret_json(value);
    // JSON is always UTF-8. The bytes are moved and not copied.
    Secret::new(String::from_utf8(std::mem::take(&mut *json)).unwrap_or_default())
}
