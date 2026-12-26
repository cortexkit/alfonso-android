//! What stays open under what: the one place that says which page only covers a chat, and which one leaves it.
//!
//! | Shown | The chat | The search in it | A step of its work |
//! |---|---|---|---|
//! | the chat | shown | under it, if the person has come from a hit. Otherwise they have closed it | closed |
//! | the search | under it | shown | closed |
//! | a step, opened from a row | under it | under the chat, after a hit | shown |
//! | a document, its notes, an earlier version of it | under it | stays as it was | under it, for a file that the call has returned |
//! | every other page, also a question that was opened from a row | left | closed | closed |
//!
//! - **What is covered stays where it is.** Showing its view again brings it back with the same number and without a new whole batch.
//! - **A covered chat keeps its watch,** is drawn four times a second at most, and its batches go on coming behind those of the page in
//!   front. So it never has to catch up.
//! - **A covered search asks for nothing.** A step under a document goes on, because the person comes back to its output.
//! - In the back of the app nothing of them has a watch or a call, and what is open stays.

use crate::kotlin::View;

/// What stays open under the page that is shown now. A page counts as staying under itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stays {
    pub chat: bool,
    pub search: bool,
    pub step: bool,
}

/// `at_a_hit` says that the person has gone from the search to a message of the chat and hasn't come back.
pub(super) fn stays_under(shown: &View, at_a_hit: bool) -> Stays {
    let (chat, search, step) = match shown {
        View::Chat => (true, at_a_hit, false),
        View::Search => (true, true, false),
        View::Step => (true, at_a_hit, true),
        View::Document | View::Notes | View::Version => (true, true, true),
        _ => (false, false, false),
    };
    Stays { chat, search, step }
}
