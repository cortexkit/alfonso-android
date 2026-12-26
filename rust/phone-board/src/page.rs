//! From a held board to its page at one moment: whatever time and the knowledge of the phone decide.

use std::{cmp::Reverse, collections::HashSet, sync::Arc};

use phone_merge::{FonsoId, Millis, QuestionId};

use crate::{
    read::{Board, HeldItem, HeldLane, State, Waiting, count, running},
    rows::{Bead, Item, Lane, LaterLane, Meta, Page, Parked},
    wait::Phone,
};

/// A lane rests when nothing is announced in it for longer than this.
const DAY: Millis = 24 * 60 * 60 * 1_000;

impl Board {
    /// The page at the moment `now`, in Unix milliseconds. `name` gives the phone's name for a Fonso, if it has one,
    /// and `parked` says whether the person has put a question off. A question that no list of questions has counts as not
    /// put off: nobody knows, and then it's better to show it too often than never.
    ///
    /// It's cheap: nothing is read again, and no text is copied. It has to be made anew at [`Page::changes_at`], when a
    /// name has changed, when a question was put off or taken back, and when the phone's clock was set.
    pub fn page(
        &self,
        now: Millis,
        name: impl Fn(&FonsoId) -> Option<Arc<str>>,
        parked: impl Fn(&QuestionId) -> Option<Parked>,
    ) -> Page {
        let phone = Phone {
            name: &name,
            parked: &parked,
        };
        let mut changes = Vec::new();
        let mut current = Vec::with_capacity(self.lanes.len());
        let mut later = Vec::new();
        for held in &self.lanes {
            let times = || held.items.iter().filter_map(|item| item.due);
            let overdue = count(times().filter(|due| now > *due).count());
            // Exactly at its time an item is due and not yet overdue.
            changes.extend(times().filter_map(|due| due.checked_add(1)));
            if let Some(next) = held.rests_until(phone) {
                let back_at = next.saturating_sub(DAY);
                changes.push(back_at);
                if now < back_at {
                    // Whoever has opened the resting lanes wants to see what is in them.
                    let lane = held.row(now, overdue, (true, false), phone);
                    later.push((held, LaterLane { lane, next }));
                    continue;
                }
            }
            let waits_for_you = held.waits_for_you(phone);
            let starts_open = waits_for_you || overdue > 0;
            let lane = held.row(now, overdue, (starts_open, waits_for_you), phone);
            current.push((held, lane));
        }
        // Lanes that changed at the same moment stay in the order of the computer.
        current.sort_by_key(|(_, lane)| (urgency(lane), Reverse(lane.changed_at)));
        later.sort_by_key(|(_, later)| Reverse(later.lane.changed_at));
        let mut seen = HashSet::new();
        let works = current.iter().flat_map(|(held, _)| &held.works);
        Page {
            running: running(works.filter(|work| seen.insert(*work))),
            lanes: current.into_iter().map(|(_, lane)| lane).collect(),
            later: later.into_iter().map(|(_, lane)| lane).collect(),
            unreadable_lanes: self.unreadable_lanes,
            changes_at: changes.into_iter().filter(|at| *at > now).min(),
        }
    }
}

/// The lower, the further up. The person can act on what waits for them, so that comes before whatever is late.
fn urgency(lane: &Lane) -> u8 {
    if lane.waits_for_you {
        0
    } else if lane.overdue > 0 {
        1
    } else {
        2
    }
}

impl HeldLane {
    fn row(
        &self,
        now: Millis,
        overdue: u32,
        (starts_open, waits_for_you): (bool, bool),
        phone: Phone<'_>,
    ) -> Lane {
        Lane {
            id: self.id.clone(),
            title: self.title.clone(),
            status: self.status.clone(),
            changed_at: self.changed_at,
            starts_open,
            waits_for_you,
            overdue,
            finished: self.finished,
            unreadable_items: self.unreadable_items,
            running: self.running.clone(),
            items: self.items.iter().map(|item| item.row(now, phone)).collect(),
        }
    }
}

impl HeldItem {
    fn row(&self, now: Millis, phone: Phone<'_>) -> Item {
        let wait = match &self.wait {
            Waiting::For(wait) => Some(wait),
            Waiting::No | Waiting::Unreadable => None,
        };
        let overdue = self.due.is_some_and(|due| now > due);
        Item {
            id: self.id.clone(),
            text: self.text.clone(),
            bead: match self.state {
                State::Done => Bead::Done,
                _ if wait.is_some_and(|wait| wait.needs_person(phone)) => Bead::WaitsForYou,
                _ if overdue => Bead::Overdue,
                State::Active => Bead::Active,
                State::Pending => Bead::Pending,
                State::Blocked if matches!(self.wait, Waiting::Unreadable) => Bead::Unknown,
                State::Blocked => Bead::WaitsForOther,
                State::Unknown => Bead::Unknown,
            },
            meta: match (wait, self.due, self.changed_at) {
                (Some(wait), ..) => wait.meta(phone),
                (None, Some(at), _) => Meta::Due { at, overdue },
                (None, None, Some(at)) => Meta::ChangedAt(at),
                (None, None, None) => Meta::Nothing,
            },
            chain_end: wait.and_then(|wait| wait.chain_end(phone)),
            follow_up: self.follow_up.clone(),
        }
    }
}
