//! What the core says, as bytes.

use std::fmt;
use std::ops::Deref;

use phone_alerts::Target;
use phone_documents::Stored;
use phone_flat::Memory;

use crate::generated::write;
use crate::phone::{AlertSays, Down};
use crate::pieces::To;

/// Finished bytes. They're wiped from memory when they are dropped, because some of them hold a key.
pub struct Bytes {
    buffer: Memory,
    /// They are written from the end to the beginning, so there's unused space in front of them.
    from: usize,
}

impl Bytes {
    pub(crate) fn finish(to: To<'_>) -> Self {
        let (buffer, from) = to.collapse_in();
        Self { buffer, from }
    }
}

impl Deref for Bytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.buffer[self.from..]
    }
}

/// Without the bytes.
impl fmt::Debug for Bytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Bytes({})", self.len())
    }
}

/// Writes where a file of a page of the web lies.
pub fn stored(stored: &Stored) -> Bytes {
    let mut to = To::new_in(Memory::with_room(AT_ONCE));
    let root = write::in_documents_stored(&mut to, stored);
    to.finish(root, None);
    Bytes::finish(to)
}

/// Writes what to do about something that Google has brought.
pub fn alert_says(says: &AlertSays) -> Bytes {
    let mut to = To::new_in(Memory::with_room(AT_ONCE));
    let root = write::alert_says(&mut to, says);
    to.finish(root, None);
    Bytes::finish(to)
}

/// Writes what a tapped alert opens.
pub fn target(target: &Target) -> Bytes {
    let mut to = To::new_in(Memory::with_room(AT_ONCE));
    let root = write::in_alerts_target(&mut to, target);
    to.finish(root, None);
    Bytes::finish(to)
}

/// The space that is taken at once. Nearly everything but a whole page fits into it.
const AT_ONCE: usize = 1_024;

/// Writes one thing for the app, whole.
pub fn down(down: &Down) -> Bytes {
    down_after(down, None)
}

/// The same, without the pieces of a feature's page that are the same as in the one before it.
pub(crate) fn down_after(down: &Down, last: Option<&Down>) -> Bytes {
    let mut to = To::new_in(Memory::with_room(AT_ONCE));
    let root = write::down(&mut to, down, last);
    to.finish(root, None);
    Bytes::finish(to)
}
