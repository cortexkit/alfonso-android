//! What stays open under what: the one place that says which page only covers a chat, and which one leaves it.
//!
//! | Shown | The chat on one page | The chat on a desk | Its search | A step of its work |
//! |---|---|---|---|---|
//! | the chat | shown | beside its board | under the chat after a hit, otherwise closed | closed |
//! | the search | covered | covered, no board | shown | closed |
//! | a step, opened from a row | covered | covered with its board | under the chat after a hit | shown |
//! | a document, its notes, an earlier version | covered | covered, no board | stays as it was | under the document |
//! | the bell, filter or details of the chat's Fonso | left | covered with its board | under the chat after a hit on a desk | closed |
//! | every other page, including details of another Fonso | left | left | closed | closed |
//!
//! A work transcript has no board. The bell, filter and details leave it in either layout.
//!
//! - **What is covered stays where it is.** Showing its view again brings it back with the same number and without a new whole batch.
//! - **A covered chat keeps its watch,** is drawn four times a second at most, and its batches go on coming behind those of the page in
//!   front. So it never has to catch up.
//! - **A covered search asks for nothing.** A step under a document goes on, because the person comes back to its output.
//! - In the back of the app nothing of them has a watch or a call, and what is open stays.

use phone_views::FonsoId;

use crate::kotlin::{Layout, View};

/// What stays open under the page that is shown now. A page counts as staying under itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stays {
    pub chat: bool,
    pub search: bool,
    pub step: bool,
}

/// `at_a_hit` says that the person has gone from the search to a message of the chat and hasn't come back.
pub(super) fn stays_under(
    shown: &View,
    layout: Layout,
    fonso: Option<&FonsoId>,
    at_a_hit: bool,
) -> Stays {
    let (chat, search, step) = match shown {
        View::Chat => (true, at_a_hit, false),
        View::Search => (true, true, false),
        View::Step => (true, at_a_hit, true),
        View::Document | View::Notes | View::Version => (true, true, true),
        _ if board_beside_chat(shown, layout, fonso).is_some() => (true, at_a_hit, false),
        _ => (false, false, false),
    };
    Stays { chat, search, step }
}

/// A board shares the desk with its chat, even under a sheet that leaves the two pages in place.
pub(super) fn board_beside_chat<'a>(
    shown: &View,
    layout: Layout,
    fonso: Option<&'a FonsoId>,
) -> Option<&'a FonsoId> {
    fonso.filter(|fonso| {
        layout.is_desk()
            && match shown {
                View::Chat | View::Bell | View::Filter | View::Step => true,
                View::Details(details) => details == *fonso,
                _ => false,
            }
    })
}
