//! The uses of one connection, put together from pages while new ones come at the top.
//!
//! A page is a stretch without a hole: the computer has nothing between its first and its last use that isn't in it. So two
//! stretches become one only when they overlap. As long as they don't, the page of the uses says at that place that there are more.

use std::collections::{BTreeMap, HashSet};

use crate::{
    audit::{Use, Uses},
    rows::{MoreState, UseId},
};

/// Everything that is known of a history. The newest stretch comes first.
#[derive(Debug, Default)]
pub(crate) struct History {
    stretches: Vec<Stretch>,
    pub some_unreadable: bool,
    /// The newest ones were read at least once.
    pub is_read: bool,
    /// The next reading of the newest ones takes the place of everything.
    begins_anew: bool,
}

#[derive(Debug)]
struct Stretch {
    /// Each with the number of the reading that it's from.
    uses: BTreeMap<UseId, (u64, Use)>,
    next: Next,
    /// The places from which the computer was asked to go on.
    asked: HashSet<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    /// The computer has no older ones.
    End,
    From(u64, MoreState),
}

/// An entry of the page: a use, or a place where more are.
pub(crate) enum Item<'a> {
    Use(&'a Use),
    More(Option<UseId>, MoreState),
}

impl History {
    /// The newest ones have come. `reading` is the number of the call.
    pub(crate) fn newest(&mut self, reading: u64, page: Uses) {
        if std::mem::take(&mut self.begins_anew) {
            self.stretches.clear();
            self.some_unreadable = false;
        }
        self.is_read = true;
        self.some_unreadable |= page.some_unreadable;
        let next = page
            .next
            .map_or(Next::End, |from| Next::From(from, MoreState::Waiting));
        let uses = page.uses.into_iter().map(|one| (one.id, (reading, one)));
        self.stretches.insert(
            0,
            Stretch {
                uses: uses.collect(),
                next,
                asked: HashSet::new(),
            },
        );
        self.join(0);
    }

    /// More after this use are wanted: from where the computer has to go on. `None` if there's no such place, or if it's being
    /// read.
    pub(crate) fn wants_more(&mut self, after: Option<UseId>) -> Option<u64> {
        let is_it = |stretch: &&mut Stretch| stretch.last() == after;
        let stretch = self.stretches.iter_mut().find(is_it)?;
        let Next::From(from, state @ (MoreState::Waiting | MoreState::CantRead)) =
            &mut stretch.next
        else {
            return None;
        };
        *state = MoreState::Reading;
        stretch.asked.insert(*from);
        Some(*from)
    }

    /// The ones from this place on have come.
    pub(crate) fn more(&mut self, from: u64, reading: u64, page: Uses) {
        let Some(at) = self.place(from) else {
            return;
        };
        self.some_unreadable |= page.some_unreadable;
        let stretch = &mut self.stretches[at];
        stretch.take(page.uses.into_iter().map(|one| (one.id, (reading, one))));
        stretch.next = match page.next {
            None => Next::End,
            Some(next) if stretch.asked.contains(&next) => Next::From(next, MoreState::Circles),
            Some(next) => Next::From(next, MoreState::Waiting),
        };
        self.join(at);
    }

    /// The ones from this place on couldn't be read.
    pub(crate) fn cant_read(&mut self, from: u64) {
        if let Some(at) = self.place(from) {
            self.stretches[at].next = Next::From(from, MoreState::CantRead);
        }
    }

    /// The person begins from the top once more, because the computer has led in a circle. What is there stays until the newest
    /// ones have come.
    pub(crate) fn begins_anew(&mut self) -> bool {
        let circles = |stretch: &Stretch| matches!(stretch.next, Next::From(_, MoreState::Circles));
        self.begins_anew |= self.stretches.iter().any(circles);
        self.begins_anew
    }

    fn place(&self, from: u64) -> Option<usize> {
        let is_it = |stretch: &Stretch| stretch.next == Next::From(from, MoreState::Reading);
        self.stretches.iter().position(is_it)
    }

    /// Joins this stretch with those below it, as far as nothing can be between them.
    fn join(&mut self, at: usize) {
        while at + 1 < self.stretches.len() {
            let (upper, lower) = (&self.stretches[at], &self.stretches[at + 1]);
            let is_end = upper.next == Next::End;
            // Without a use in it, a stretch says nothing about where it lies.
            let overlaps = match (upper.last(), lower.first()) {
                (Some(last), Some(first)) => last <= first,
                (_, None) => true,
                (None, Some(_)) => false,
            };
            if !is_end && !overlaps {
                return;
            }
            let lower = self.stretches.remove(at + 1);
            let upper = &mut self.stretches[at];
            // The one that reaches further down knows how it goes on. One without a use knows nothing.
            if !is_end && lower.last().is_some_and(|last| Some(last) <= upper.last()) {
                upper.next = lower.next;
                upper.asked = lower.asked;
            }
            upper.take(lower.uses);
        }
    }

    /// Everything, the newest first.
    pub(crate) fn items(&self) -> impl Iterator<Item = Item<'_>> {
        self.stretches.iter().flat_map(|stretch| {
            let uses = stretch.uses.values().rev().map(|(_, one)| Item::Use(one));
            let more = match stretch.next {
                Next::End => None,
                Next::From(_, state) => Some(Item::More(stretch.last(), state)),
            };
            uses.chain(more)
        })
    }

    /// The newest ones, without a hole between them.
    pub(crate) fn first(&self) -> impl Iterator<Item = &Use> {
        let first = self.stretches.first();
        first
            .into_iter()
            .flat_map(|stretch| stretch.uses.values().rev().map(|(_, one)| one))
    }

    pub(crate) fn find(&self, id: UseId) -> Option<&Use> {
        let mut all = self.stretches.iter();
        all.find_map(|stretch| stretch.uses.get(&id).map(|(_, one)| one))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.stretches.iter().all(|stretch| stretch.uses.is_empty())
    }

    /// There's nothing, and the computer has said so.
    pub(crate) fn is_nothing(&self) -> bool {
        let ends = |stretch: &Stretch| stretch.next == Next::End;
        self.is_read && self.is_empty() && !self.some_unreadable && self.stretches.iter().all(ends)
    }
}

impl Stretch {
    fn first(&self) -> Option<UseId> {
        self.uses.keys().next_back().copied()
    }

    fn last(&self) -> Option<UseId> {
        self.uses.keys().next().copied()
    }

    /// Of one use, the newest reading counts: how it ended is written down later than the use itself.
    fn take(&mut self, uses: impl IntoIterator<Item = (UseId, (u64, Use))>) {
        for (id, (reading, one)) in uses {
            let is_newer = (self.uses.get(&id)).is_none_or(|(before, _)| *before < reading);
            if is_newer {
                self.uses.insert(id, (reading, one));
            }
        }
    }
}
