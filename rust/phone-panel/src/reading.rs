//! When the details of one Fonso are read, and how often after a failure.

use phone_merge::Millis;

use crate::events::{AskId, Order};
use crate::limits::{LONGEST_PAUSE, PAUSE};

/// The reading of the details.
#[derive(Debug, Default)]
pub(crate) struct Reading {
    pub out: Option<AskId>,
    /// From when on they are wanted again.
    pub due: Option<Millis>,
    pub asked_at: Option<Millis>,
    pub in_vain: u32,
    /// They have come since the panel was opened and since the last change.
    pub came: bool,
    /// The Fonso's row is another one since they were asked for the last time.
    pub row_changed: bool,
}

impl Reading {
    /// What was asked says nothing about now any more.
    pub fn begins_anew(&mut self, now: Millis, orders: &mut Vec<Order>) {
        orders.extend(self.out.take().map(Order::Forget));
        (self.due, self.in_vain, self.came) = (Some(now), 0, false);
    }

    /// Nobody needs them any more.
    pub fn ends(&mut self, orders: &mut Vec<Order>) {
        orders.extend(self.out.take().map(Order::Forget));
        *self = Self::default();
    }

    pub fn is_due(&self, now: Millis) -> bool {
        self.out.is_none() && self.due.is_some_and(|due| due <= now)
    }

    pub fn goes_out(&mut self, id: AskId, now: Millis) {
        (self.out, self.due, self.asked_at) = (Some(id), None, Some(now));
    }

    /// They couldn't be read. Each further time the pause is longer.
    pub fn was_in_vain(&mut self, now: Millis) {
        let pause = PAUSE << self.in_vain.min(4);
        self.in_vain += 1;
        self.is_wanted_at(now + pause.min(LONGEST_PAUSE));
    }

    pub fn is_wanted_at(&mut self, at: Millis) {
        self.due = Some(self.due.map_or(at, |due| due.min(at)));
    }
}
