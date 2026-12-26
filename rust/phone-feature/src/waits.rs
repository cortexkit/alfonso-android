//! What waits for the person at a feature, as rows of the bell.

use phone_views::{ComputerKey, Millis};

/// One row. It stands above everything else in the bell and counts there.
#[derive(Clone, Debug)]
pub struct Waits<O> {
    /// What it is, in a word of the feature. The screens have the sentence for it.
    pub code: &'static str,
    /// The computer that it's about. It needn't be paired any more; then the row has no name of a computer.
    pub computer: ComputerKey,
    /// Since when it waits, as the time of day. **Code, computer and moment together name the row,** so no two may have the same.
    pub since: Millis,
    /// A tap opens the feature's page with this.
    pub opens: O,
}
