//! Reading what was kept of a chat, away from the loop.

use std::fmt;

use alfonso_chat::list::shared::Held;

use crate::events::{Address, PageId};

/// Which kept chat is to be read.
///
/// The bytes are up to half a megabyte of JSON, which takes a while on a slow phone. So that's done on the thread that has read
/// them, and the loop goes on meanwhile.
#[derive(Clone, Debug)]
pub struct Recipe {
    /// Whose page.
    pub page: PageId,
    /// Which chat.
    pub at: Address,
}

impl Recipe {
    /// Reads the bytes. None when another version of the rules has written them: then the chat is read from its computer.
    ///
    /// It makes no difference which computer has said them. When another one has the chat by now, it numbers the entries anew, and
    /// the shared rules change over from the one list to the other in one step.
    pub fn read(&self, bytes: &[u8]) -> Option<Ready> {
        Held::from_kept(bytes).map(Ready)
    }
}

/// A chat as it was kept.
pub struct Ready(pub(crate) Held);

impl fmt::Debug for Ready {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Nothing of the chat itself, because this can end up in a record.
        f.write_str("Ready")
    }
}
