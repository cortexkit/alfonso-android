//! What every part needs to do something: the moment, the numbers and the list of orders.

use std::collections::HashMap;

use phone_merge::{ComputerKey, Millis};
use phone_wire::services::PREFRONTAL;

use crate::events::{Call, Now, Order, QuestionId, ReadId, Runner, Tap, TapId, WatchId};
use crate::limits::READING;
use crate::slot::Slot;

/// The computers with a session, and which operations each of them lacks.
pub(crate) type Here = HashMap<ComputerKey, Vec<String>>;

#[derive(Debug)]
pub(crate) struct Desk {
    pub now: Now,
    /// The number of the next thing.
    next: u64,
    pub orders: Vec<Order>,
    pub here: Here,
}

impl Desk {
    pub fn new() -> Self {
        Self {
            now: Now { steady: 0, real: 0 },
            next: 1,
            orders: Vec::new(),
            here: HashMap::new(),
        }
    }

    fn number(&mut self) -> u64 {
        self.next += 1;
        self.next - 1
    }

    pub fn question(&mut self) -> QuestionId {
        QuestionId(self.number())
    }

    /// Whether a call of this operation has a chance. A computer without a session may well offer it.
    pub fn may_offer(&self, computer: &ComputerKey, operation: &str) -> bool {
        let lacks = self.here.get(computer);
        !lacks.is_some_and(|lacks| lacks.iter().any(|its| its == operation))
    }

    pub fn read(
        &mut self,
        computer: &ComputerKey,
        operation: &'static str,
        params: String,
    ) -> ReadId {
        let id = ReadId(self.number());
        self.orders.push(Order::Read {
            id,
            computer: computer.clone(),
            call: call(operation, params),
            time: READING,
        });
        id
    }

    /// Reads what belongs into this slot if it's due.
    pub fn fill<T>(
        &mut self,
        slot: &mut Slot<T>,
        due: Option<Millis>,
        computer: &ComputerKey,
        (operation, params): (&'static str, String),
    ) -> bool {
        if due.is_none_or(|due| due > self.now.steady) {
            return false;
        }
        if !self.may_offer(computer, operation) {
            slot.is_not_offered = true;
            return false;
        }
        let id = self.read(computer, operation, params);
        slot.is_asked(id, self.now.steady);
        true
    }

    /// Lets go of what is on its way for this slot.
    pub fn forget<T>(&mut self, slot: &mut Slot<T>) {
        self.orders.extend(slot.forget().map(Order::Forget));
    }

    /// Ends the wait for an answer that doesn't come.
    pub fn look_at_the_time<T>(&mut self, slot: &mut Slot<T>) {
        if slot
            .given_up_at()
            .is_some_and(|until| until <= self.now.steady)
        {
            self.forget(slot);
            slot.fails();
        }
    }

    /// Asks for the models of a runner. Its number is the `id` of [`Order::ReadModels`] and of the [`Event::Models`](crate::Event::Models)
    /// that answers it, and [`Order::Forget`] ends it.
    pub fn read_models(&mut self, computer: &ComputerKey, runner: Runner) -> ReadId {
        let id = ReadId(self.number());
        self.orders.push(Order::ReadModels {
            id,
            computer: computer.clone(),
            runner,
        });
        id
    }

    pub fn watch(
        &mut self,
        computer: &ComputerKey,
        operation: &'static str,
        params: String,
    ) -> WatchId {
        let id = WatchId(self.number());
        self.orders.push(Order::Watch {
            id,
            computer: computer.clone(),
            call: call(operation, params),
        });
        id
    }

    pub fn tap(&mut self, computer: &ComputerKey, tap: Tap) -> TapId {
        let id = TapId(self.number());
        let computer = computer.clone();
        self.orders.push(Order::Tap { id, computer, tap });
        id
    }
}

fn call(operation: &'static str, params: String) -> Call {
    Call {
        service: PREFRONTAL,
        operation,
        params,
    }
}
