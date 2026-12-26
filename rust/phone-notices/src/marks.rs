//! What the person has done with the notices of one computer, laid over what that computer says.
//!
//! A sender can bring a notice back under the same id: it's unread once more, with a newer [`updated_at`](crate::Row::updated_at), also
//! after the person has put it away. So a mark that the computer has heard counts only for the version that was there then. One that it
//! hasn't heard counts for every version, because the computer will do it to the newest one. And as soon as the notice comes in a list that was
//! asked for after the computer had heard it, that list is right by itself.

use std::collections::BTreeMap;

use phone_views::Millis;

/// What was done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Mark {
    Read,
    PutAway,
}

#[derive(Clone, Copy, Debug)]
struct Since {
    is_heard: bool,
    /// The newest version that it counts for. `None` until one was seen. When the computer has heard it before that, every version that comes
    /// is one that it knows of, and nothing has to be laid over it.
    up_to: Option<Millis>,
    /// The notice has come in a list that knows of it.
    is_over: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Marks(BTreeMap<(i64, Mark), Since>);

impl Marks {
    /// These are all of them now, each with whether the computer has heard it. The same one can be there twice, when it was done again to a
    /// newer version. Says whether the computer has heard something new.
    pub fn are(&mut self, all: impl Iterator<Item = (i64, Mark, bool)>) -> bool {
        let before = std::mem::take(&mut self.0);
        let mut has_news = false;
        for (id, mark, is_heard) in all {
            let known = before.get(&(id, mark));
            let its = self.0.entry((id, mark)).or_insert(Since {
                is_heard: true,
                up_to: known.and_then(|known| known.up_to),
                is_over: known.is_some_and(|known| known.is_over),
            });
            its.is_heard &= is_heard;
            its.is_over &= is_heard;
            has_news |= is_heard && known.is_some_and(|known| !known.is_heard);
        }
        has_news
    }

    /// This notice stands in a list that was asked for after everything that the computer has heard by now. The others may still lie on an
    /// older page as they were before.
    pub fn is_known(&mut self, id: i64) {
        for mark in [Mark::Read, Mark::PutAway] {
            if let Some(its) = self.0.get_mut(&(id, mark)) {
                its.is_over |= its.is_heard;
            }
        }
    }

    /// The computer has this version of a notice.
    pub fn sees(&mut self, id: i64, updated_at: Millis) {
        for mark in [Mark::Read, Mark::PutAway] {
            if let Some(its) = self.0.get_mut(&(id, mark))
                && !its.is_heard
            {
                its.up_to = its.up_to.max(Some(updated_at));
            }
        }
    }

    fn counts(&self, id: i64, mark: Mark, updated_at: Millis) -> bool {
        let its = self.0.get(&(id, mark));
        its.is_some_and(|its| match its.is_heard {
            true => !its.is_over && its.up_to.is_some_and(|up_to| updated_at <= up_to),
            false => true,
        })
    }

    /// Whether the person has put this version away.
    pub fn hide(&self, id: i64, updated_at: Millis) -> bool {
        self.counts(id, Mark::PutAway, updated_at)
    }

    /// Whether they have read this version.
    pub fn have_read(&self, id: i64, updated_at: Millis) -> bool {
        self.counts(id, Mark::Read, updated_at)
    }
}
