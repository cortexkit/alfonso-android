//! The Android store holds the vault line with the original command number in the JSON.

use std::fmt;

use crate::{Card, ComputerId};

/// The line of a yes in the store.
#[derive(Clone, PartialEq, Eq)]
pub struct VaultLine {
    /// The card. There's only one line for each.
    pub card: Card,
    /// The computer whose vault it is.
    pub vault: ComputerId,
    /// Everything else, as JSON. It holds a signature, so it has to be sealed. When the store can't open the seal of a line
    /// any more, this is empty.
    pub content: String,
}

/// Without the content, which holds a signature.
impl fmt::Debug for VaultLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "VaultLine({:?}, vault of {:?}, {} bytes)",
            self.card,
            self.vault,
            self.content.len()
        )
    }
}
