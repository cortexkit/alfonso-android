//! One thing that is read from time to time: what is known of it, and when it's read again.

use phone_merge::Millis;

use crate::events::ReadId;
use crate::limits::{APART, READING};
use crate::page::Known;

/// Whether something has to be read again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Wish {
    #[default]
    No,
    /// Something may be different, or the last try has failed. A while after the last time will do.
    Soon,
    /// The person waits for it.
    Now,
}

#[derive(Debug)]
pub(crate) struct Slot<T> {
    pub value: Option<T>,
    /// When the value was read, by the time of day.
    pub read_at: Option<Millis>,
    /// The reading that is on its way, and how long it's waited for.
    flight: Option<(ReadId, Millis)>,
    /// When it was last asked for.
    pub asked_at: Option<Millis>,
    wish: Wish,
    pub has_failed: bool,
    pub is_not_offered: bool,
}

impl<T> Default for Slot<T> {
    fn default() -> Self {
        Self {
            value: None,
            read_at: None,
            flight: None,
            asked_at: None,
            wish: Wish::Now,
            has_failed: false,
            is_not_offered: false,
        }
    }
}

impl<T> Slot<T> {
    pub fn wants(&mut self, wish: Wish) {
        self.wish = self.wish.max(wish);
    }

    /// When it's to be read. `None` while it's on its way, and if nothing asks for it. With `poll` it's read at that moment also
    /// without a wish.
    pub fn due(&self, poll: Option<Millis>) -> Option<Millis> {
        if self.flight.is_some() || self.is_not_offered {
            return None;
        }
        let by_wish = match self.wish {
            Wish::No => None,
            Wish::Soon => Some(self.asked_at.map_or(0, |at| at + APART)),
            Wish::Now => Some(0),
        };
        by_wish.into_iter().chain(poll).min()
    }

    pub fn is_asked(&mut self, id: ReadId, now: Millis) {
        self.flight = Some((id, now + READING));
        self.asked_at = Some(now);
        self.wish = Wish::No;
    }

    /// When nobody waits for the answer any more.
    pub fn given_up_at(&self) -> Option<Millis> {
        self.flight.map(|(_, until)| until)
    }

    /// Lets go of the reading that is on its way. What it brings would be older than what is wanted now, or nobody looks.
    pub fn forget(&mut self) -> Option<ReadId> {
        let (id, _) = self.flight.take()?;
        self.wants(Wish::Now);
        Some(id)
    }

    /// Whether this reading was waited for. It isn't on its way any more then.
    pub fn takes(&mut self, id: ReadId) -> bool {
        self.flight.take_if(|(its, _)| *its == id).is_some()
    }

    pub fn fails(&mut self) {
        self.has_failed = true;
        self.wants(Wish::Soon);
    }

    pub fn is_read(&mut self, value: T, at: Millis) {
        self.value = Some(value);
        self.read_at = Some(at);
        self.has_failed = false;
    }

    /// There's a new session. The computer may offer other things than before.
    pub fn begins_anew(&mut self) {
        self.flight = None;
        self.is_not_offered = false;
        self.wants(Wish::Now);
    }

    pub fn known(&self) -> Known {
        if self.value.is_some() {
            Known::Yes
        } else if self.is_not_offered {
            Known::NotOffered
        } else if self.has_failed {
            Known::Failed
        } else {
            Known::NotYet
        }
    }
}
