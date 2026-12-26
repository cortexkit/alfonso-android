//! Looking for one notice that isn't on the newest page, after a tap on its alert. Only its own computer is asked, page by page.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::lane::Pause;
use crate::limits::PAGES;
use crate::notices::AskId;
use crate::rows::NoticeKey;

#[derive(Clone, Debug)]
pub(crate) struct Search {
    pub key: NoticeKey,
    pub step: Step,
    pub pause: Pause,
    /// Every cursor that was followed.
    visited: BTreeSet<Arc<str>>,
    has_started_over: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum Step {
    /// The newest page has to come first, and it must be newer than the tap.
    Newest,
    /// The page behind this cursor is next, or on its way.
    Page {
        cursor: Arc<str>,
        asked: Option<AskId>,
    },
    /// It has led nowhere. Only a new page by itself can still bring the notice.
    Ended,
}

impl Search {
    pub fn new(key: NoticeKey) -> Self {
        Self {
            key,
            step: Step::Newest,
            pause: Pause::default(),
            visited: BTreeSet::new(),
            has_started_over: false,
        }
    }

    /// The notice isn't on this page. `false` when it was the last one, so it isn't there at all.
    pub fn goes_on(&mut self, next: Option<Arc<str>>) -> bool {
        let Some(cursor) = next else { return false };
        self.pause = Pause::default();
        let is_new = self.visited.insert(cursor.clone());
        // A cursor that comes again would lead around for ever.
        self.step = match is_new && self.visited.len() <= PAGES as usize {
            true => Step::Page {
                cursor,
                asked: None,
            },
            false => Step::Ended,
        };
        true
    }

    /// The computer doesn't know the cursor any more. Says whether the newest page has to be read for another start. There's only one.
    pub fn starts_over(&mut self) -> bool {
        self.visited.clear();
        self.step = match self.has_started_over {
            true => Step::Ended,
            false => Step::Newest,
        };
        !std::mem::replace(&mut self.has_started_over, true)
    }

    pub fn waits_for(&self, id: AskId) -> bool {
        matches!(self.step, Step::Page { asked: Some(asked), .. } if asked == id)
    }

    /// What was asked for has no answer. The same page is asked for again later.
    pub fn has_lost_its_question(&mut self) {
        if let Step::Page { asked, .. } = &mut self.step {
            *asked = None;
        }
    }
}
