//! One list, put together from the pages in which a computer gives it.
//!
//! The pages aren't pictures of one moment: between two of them something new can come on top, and something can be deleted
//! or move up because it has begun again. The rules here make sure that the list never has a hole that nobody sees.

use std::{collections::HashSet, hash::Hash, sync::Arc};

use phone_merge::Millis;

/// The place of one row in the list of a computer.
#[derive(Clone, Debug)]
pub(crate) struct Slot<K, T> {
    pub key: Key<K>,
    /// The moment by which the computer orders the list. A row whose moment is another one has moved.
    pub at: Option<Millis>,
    /// `None` for what isn't shown and still has a place.
    pub row: Option<T>,
}

/// What a row is known by.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key<K> {
    Row(K),
    /// A row that can't be read: a number made of its bytes, and which one it is in its answer among those with the same
    /// bytes. So it's counted once, also when it comes again.
    Unreadable(u64, usize),
}

#[derive(Clone, Debug)]
pub(crate) struct Joined<K, T> {
    pub slots: Vec<Slot<K, T>>,
    /// What to ask for the rows below the last one with. Only ever sent back; what it's made of means nothing.
    pub cursor: Option<Arc<str>>,
    /// The number of the request whose newest page was taken last. `None` if the next one is the first.
    pub read: Option<u64>,
    /// The next newest page replaces everything, because nobody can say how it joins what is here.
    pub anew: bool,
    /// The newest page of what this list is about has been here. Without that, the rows are a part of it at best.
    pub is_known: bool,
}

/// One page as it came.
pub(crate) struct Sent<K, T> {
    pub slots: Vec<Slot<K, T>>,
    pub cursor: Option<Arc<str>>,
}

impl<K: Clone + Eq + Hash, T> Joined<K, T> {
    pub(crate) fn new() -> Self {
        Self {
            slots: Vec::new(),
            cursor: None,
            read: None,
            anew: true,
            is_known: false,
        }
    }

    /// Forgets how the list goes on, and keeps the rows until the next newest page is here.
    pub(crate) fn begin_anew(&mut self) {
        self.cursor = None;
        self.anew = true;
    }

    /// Whether the newest page of this request is newer than what is here.
    pub(crate) fn wants(&self, request: u64) -> bool {
        self.read.is_none_or(|read| read < request)
    }

    /// Takes the newest page.
    ///
    /// When its last row is here already, at the same place, everything below that row follows without a hole, and stays.
    /// Whatever stood above it and isn't on the page is gone. In all other cases the page stands alone: it goes further down
    /// than this list or is all there is, or so much has happened that something between the two is missing.
    pub(crate) fn take_newest(&mut self, request: u64, sent: Sent<K, T>) {
        self.read = Some(request);
        let joint = (!self.anew && sent.cursor.is_some())
            .then(|| sent.slots.last())
            .flatten()
            .and_then(|last| {
                let same = |slot: &Slot<K, T>| slot.key == last.key && slot.at == last.at;
                self.slots.iter().position(same)
            })
            // The page's own way on is as good as the old one, and it's newer.
            .filter(|joint| joint + 1 < self.slots.len());
        self.anew = false;
        self.is_known = true;
        let mut slots = sent.slots;
        if let Some(joint) = joint {
            let above: HashSet<Key<K>> = slots.iter().map(|slot| slot.key.clone()).collect();
            let below = self.slots.drain(joint + 1..);
            // A row that has moved up is still at its old place here.
            slots.extend(below.filter(|slot| !above.contains(&slot.key)));
        } else {
            self.cursor = sent.cursor;
        }
        self.slots = slots;
    }

    /// Takes the page that was asked for with `cursor`. `false` if the list goes on somewhere else by now.
    pub(crate) fn take_older(&mut self, cursor: &str, sent: Sent<K, T>) -> bool {
        if self.cursor.as_deref() != Some(cursor) {
            return false;
        }
        let here: HashSet<Key<K>> = self.slots.iter().map(|slot| slot.key.clone()).collect();
        let new = sent.slots.into_iter();
        self.slots
            .extend(new.filter(|slot| !here.contains(&slot.key)));
        self.cursor = sent.cursor;
        true
    }

    pub(crate) fn unreadable(&self) -> impl Iterator<Item = (u64, usize)> {
        self.slots.iter().filter_map(|slot| match slot.key {
            Key::Unreadable(bytes, number) => Some((bytes, number)),
            Key::Row(_) => None,
        })
    }

    pub(crate) fn rows(&self) -> impl Iterator<Item = &T> {
        self.slots.iter().filter_map(|slot| slot.row.as_ref())
    }
}
