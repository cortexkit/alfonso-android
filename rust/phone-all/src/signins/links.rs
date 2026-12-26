//! Runs the Connections overview reader for a sign-in detail, without opening a Connections page.

use std::sync::Arc;

use phone_connections::{LinkedService, LinkedStatus};
use phone_feature::{ComputerKey, Event, Facts, Feature, Millis, Now, Numbers, Order, PageNumber};
use phone_signins::ServiceCopy;

use crate::connections::{Connections, ConnectionsAt, OnConnections, OverviewEvent};

use super::{Ordered, Orders};

/// The service rows and the one status line that can accompany them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedServices {
    /// Connections named by the lists of the sign-in's computers.
    pub rows: Vec<LinkedService>,
    /// Whether an empty list really means there are no services.
    pub status: LinkedStatus,
}

#[derive(Debug, Default)]
pub(super) struct LinkReader(Option<(PageNumber, Connections)>);

pub(super) struct Turn<'a> {
    pub facts: &'a Arc<Facts>,
    pub now: Now,
    pub numbers: &'a mut Numbers<Ordered>,
    pub orders: &'a mut Orders,
}

impl LinkReader {
    pub fn read(
        &mut self,
        page: Option<PageNumber>,
        event: OverviewEvent,
        refresh: bool,
        mut turn: Turn<'_>,
    ) {
        if self.0.as_ref().map(|(number, _)| *number) != page {
            if let Some((number, mut reader)) = self.0.take() {
                turn.run(&mut reader, Event::Closed(number));
            }
            if let Some(number) = page {
                let mut reader = Connections::new_reader();
                turn.run(&mut reader, Event::Opened(number, ConnectionsAt::List));
                self.0 = Some((number, reader));
            }
        } else if let Some((number, reader)) = &mut self.0 {
            let event = if refresh {
                Event::Input(*number, OnConnections::Pull)
            } else {
                event
            };
            turn.run(reader, event);
        }
    }

    pub fn shown<'a>(
        &self,
        copies: impl Iterator<Item = (&'a ComputerKey, ServiceCopy<'a>)>,
        facts: &Facts,
    ) -> LinkedServices {
        let Some((_, reader)) = &self.0 else {
            return LinkedServices::default();
        };
        let mut shown = LinkedServices::default();
        for (key, copy) in copies {
            if !facts
                .computer_with_key(key)
                .is_some_and(Connections::offers_overview)
            {
                continue;
            }
            let (id, status) = match copy {
                ServiceCopy::Unique(id) => (Some(id), LinkedStatus::Complete),
                ServiceCopy::None => (None, LinkedStatus::Complete),
                ServiceCopy::Reading => (None, LinkedStatus::Reading),
                ServiceCopy::Unavailable => (None, LinkedStatus::Unavailable),
            };
            let overview = reader.rules.linked_services(key, id, &mut shown.rows);
            shown.status = shown.status.max(status).max(overview);
        }
        shown
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.0.as_ref()?.1.wake_at()
    }
}

impl Turn<'_> {
    fn run(&mut self, reader: &mut Connections, event: OverviewEvent) {
        for order in reader.reads(event, self.facts, self.now) {
            // Both readers start numbering at one; only the sign-in feature's numbers reach the core.
            let translated = match order {
                Order::Ask {
                    number,
                    session,
                    call,
                    patience,
                } => Order::Ask {
                    number: self.numbers.give(Ordered::Link(number)),
                    session,
                    call,
                    patience,
                },
                Order::Watch {
                    number,
                    session,
                    call,
                } => Order::Watch {
                    number: self.numbers.give(Ordered::Link(number)),
                    session,
                    call,
                },
                Order::Forget(number) => {
                    let Some(number) = self.numbers.take_its(&Ordered::Link(number)) else {
                        continue;
                    };
                    Order::Forget(number)
                }
                Order::Note(note) => Order::Note(note),
                // The overview has no changes or detail pages of its own.
                _ => continue,
            };
            self.orders.push(translated);
        }
    }
}
