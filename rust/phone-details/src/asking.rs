//! What is asked, and what a computer is known to take.

use std::sync::Arc;

use phone_merge::FonsoId;
use serde_json::{Map, Value};

use crate::rows::{WorkKey, WorkKind};

/// How many rows of each list one answer brings.
pub(crate) const PAGE: u8 = 20;

/// The code of a computer for a question that it can't make sense of: a cursor that it doesn't know any more, or a member
/// that it doesn't know yet.
pub(crate) const NOT_UNDERSTOOD: &str = "invalid_request";

/// One of the three lists that this crate asks for, page by page. The fourth one, the commands, has no older pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    /// The work that the Fonso has given to others.
    Work,
    /// The closed questions.
    Asks,
    /// What has happened on the board.
    Timeline,
}

/// The number of a request. It goes back in with what has become of the request, and later ones have higher numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestId(pub(crate) u64);

/// A request to the computer that the Fonso is on. All that is asked is reading, so it can be sent again and again.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use = "until it's answered, refused or given up, it counts as being on its way"]
pub struct Request {
    /// Its number.
    pub id: RequestId,
    /// The operation.
    pub operation: &'static str,
    /// Its parameters, as JSON.
    pub params: String,
}

/// What a computer has shown to take, so that it isn't asked in vain each time.
///
/// The caller keeps one for each computer and hands it in with each call. It begins with a new one whenever the computer's
/// session is a new one, because the computer can have been updated in between.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Habits {
    pub(crate) omit: Omit,
}

/// Whether a computer leaves the whole requests out of its lists. They are nine tenths of an answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Omit {
    #[default]
    Untried,
    Takes,
    Refuses,
}

/// What comes after a refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// This is to be asked instead, at once and without a word to the person.
    Ask(Request),
    /// Nothing: nobody waits for that answer any more, or one that is on its way already will do.
    Nothing,
    /// It couldn't be read, and asking again now wouldn't help.
    NotRead,
}

/// A request that is on its way.
#[derive(Clone, Debug)]
pub(crate) struct Asked {
    pub number: u64,
    pub what: What,
}

#[derive(Clone, Debug)]
pub(crate) enum What {
    Pages(Pages),
    /// One work, with its whole request.
    One(WorkKey),
}

/// A question for a page of each list. The answer always has all three.
#[derive(Clone, Debug)]
pub(crate) struct Pages {
    /// The kind of work it's about, or `None` for all.
    pub kind: Option<WorkKind>,
    /// The list of which older rows are wanted. The others answer with their newest page.
    pub older: Option<(Tab, Arc<str>)>,
    /// The whole requests are to stay away.
    pub omit: bool,
    /// The same question was refused when it asked for that.
    pub refused_with_omit: bool,
}

impl Pages {
    pub(crate) fn is_newest_of(&self, tab: Tab) -> bool {
        self.older.as_ref().is_none_or(|(older, _)| *older != tab)
    }

    pub(crate) fn params(&self, fonso: &FonsoId, limit: u8) -> String {
        let mut params = Map::new();
        params.insert("agentId".into(), fonso.as_str().into());
        params.insert("limit".into(), limit.into());
        if let Some(kind) = &self.kind {
            params.insert("kinds".into(), vec![kind.word()].into());
        }
        if let Some((tab, cursor)) = &self.older {
            let name = match tab {
                Tab::Work => "workCursor",
                Tab::Asks => "asksCursor",
                Tab::Timeline => "timelineCursor",
            };
            params.insert(name.into(), (&**cursor).into());
        }
        if self.omit {
            params.insert("omit".into(), vec!["prompt"].into());
        }
        Value::Object(params).to_string()
    }
}
