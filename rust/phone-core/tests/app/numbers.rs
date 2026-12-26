//! Numbers for links, watches and readings. Only the keeper of `phone-link` can make them. So one gets two hundred invented
//! computers here, and the numbers in its orders are collected.

use phone_core::{LinkId, ReadingId, WatchId};
use phone_link::{Action, ComputerId, Event, Keeper};

pub struct Numbers {
    links: Vec<LinkId>,
    watches: Vec<WatchId>,
    readings: Vec<ReadingId>,
}

impl Numbers {
    pub fn new() -> Self {
        let mut numbers = Self {
            links: Vec::new(),
            watches: Vec::new(),
            readings: Vec::new(),
        };
        let mut keeper = Keeper::new(1);
        let computers = (0..200).map(ComputerId).collect();
        let mut waiting = vec![
            Event::SignedIn(true),
            Event::Paired(computers),
            Event::Front,
        ];
        while let Some(event) = waiting.pop() {
            for action in keeper.handle(event, 0) {
                match action {
                    Action::Connect(_, link) => {
                        numbers.links.push(link);
                        waiting.push(Event::SessionUp(link));
                    }
                    Action::OpenWatch { watch, .. } => numbers.watches.push(watch),
                    Action::Read { reading, .. } => numbers.readings.push(reading),
                    _ => {}
                }
            }
        }
        numbers
    }

    pub fn link(&mut self) -> LinkId {
        self.links.pop().expect("there are enough")
    }

    pub fn watch(&mut self) -> WatchId {
        self.watches.pop().expect("there are enough")
    }

    pub fn reading(&mut self) -> ReadingId {
        self.readings.pop().expect("there are enough")
    }
}
