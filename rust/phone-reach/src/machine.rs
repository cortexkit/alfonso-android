//! The object that holds everything: the visit of one computer's pages, with the last answer and the reading that is under way.

use std::{collections::HashMap, sync::Arc};

use phone_merge::{ComputerKey, Millis};

use crate::{
    answer::{Answer, Service, read},
    events::{AskId, Came, Computer, Event, Order, Session},
    page::{GroupPage, Page, Reading, ServicePage, Title, Trouble},
};

/// What this phone may use on the computers of the person.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Reach {
    computers: Vec<Computer>,
    visit: Option<Visit>,
    /// The last number that was given to a reading.
    number: u64,
}

/// From the opening of a computer's page to the closing of the last one that belongs to it. The next visit begins empty.
#[derive(Debug)]
struct Visit {
    computer: ComputerKey,
    answer: Option<Answer>,
    checked_at: Option<Millis>,
    failed: Option<Trouble>,
    /// There's never more than one reading under way.
    out: Option<AskId>,
    /// Something has changed since that one was asked for, so it may be answered without the change, and another one has to follow.
    is_owed: bool,
    /// The names of all services and groups that were there during the visit. The page of one that goes keeps its title.
    titles: HashMap<(Arc<str>, Option<Arc<str>>), Title>,
}

impl Reach {
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes what has happened, and says what has to be done. The pages can be others afterwards.
    #[must_use = "the orders have to be done"]
    pub fn handle(&mut self, event: Event<'_>) -> Vec<Order> {
        let mut orders = Vec::new();
        match event {
            Event::Computers(computers) => self.set_computers(computers, &mut orders),
            Event::Open(computer) => {
                self.close(&mut orders);
                orders.push(Order::Watch(computer.clone()));
                self.visit = Some(Visit::new(computer));
                self.ask(&mut orders);
            }
            Event::Close => self.close(&mut orders),
            Event::Look => self.ask(&mut orders),
            Event::Changed(computer) => {
                if (self.visit.as_ref()).is_some_and(|visit| visit.computer == computer) {
                    self.ask(&mut orders);
                }
            }
            Event::Heard(id, came, now) => self.heard(id, came, now, &mut orders),
        }
        orders
    }

    fn set_computers(&mut self, computers: Vec<Computer>, orders: &mut Vec<Order>) {
        let before = self.session_that_reads();
        self.computers = computers;
        let is_paired = |visit: &Visit| {
            let mut all = self.computers.iter();
            all.any(|computer| computer.key == visit.computer)
        };
        if !self.visit.as_ref().is_some_and(is_paired) {
            return self.close(orders);
        }
        let now = self.session_that_reads();
        if now.is_some() && now != before {
            self.ask(orders);
        }
    }

    fn close(&mut self, orders: &mut Vec<Order>) {
        if let Some(visit) = self.visit.take() {
            orders.push(Order::StopWatching(visit.computer));
        }
    }

    fn session(&self) -> Option<Session> {
        let visit = self.visit.as_ref()?;
        let mut all = self.computers.iter();
        all.find(|computer| computer.key == visit.computer)?.session
    }

    fn session_that_reads(&self) -> Option<u64> {
        let session = self.session().filter(|session| session.reads)?;
        Some(session.number)
    }

    fn ask(&mut self, orders: &mut Vec<Order>) {
        let can_read = self.session_that_reads().is_some();
        let Some(visit) = &mut self.visit else {
            return;
        };
        if visit.out.is_some() {
            visit.is_owed = true;
            return;
        }
        // Without a session nothing is asked. The next one brings the answer.
        if !can_read {
            return;
        }
        self.number += 1;
        visit.is_owed = false;
        visit.out = Some(AskId(self.number));
        orders.push(Order::Ask {
            id: AskId(self.number),
            computer: visit.computer.clone(),
        });
    }

    fn heard(&mut self, id: AskId, came: Came<'_>, now: Millis, orders: &mut Vec<Order>) {
        let Some(visit) = self.visit.as_mut().filter(|visit| visit.out == Some(id)) else {
            return;
        };
        visit.out = None;
        let answer = match came {
            Came::Answer(body) => read(body).ok_or(Trouble::Unreadable),
            Came::Refused(_) => Err(Trouble::Refused),
            Came::NoAnswer => Err(Trouble::NoAnswer),
        };
        match answer {
            Err(trouble) => visit.failed = Some(trouble),
            Ok(answer) => visit.takes(answer, now),
        }
        if visit.is_owed {
            self.ask(orders);
        }
    }

    fn reading(&self, visit: &Visit) -> Reading {
        Reading {
            is_under_way: visit.out.is_some(),
            checked_at: visit.checked_at,
            trouble: match self.session() {
                None => Some(Trouble::Away),
                Some(session) if !session.reads => Some(Trouble::NotOffered),
                Some(_) => visit.failed,
            },
            unreadable: visit.answer.as_ref().map_or(0, |answer| answer.unreadable),
        }
    }

    /// The page of the computer. `None` if no page is open.
    pub fn page(&self) -> Option<Page> {
        let visit = self.visit.as_ref()?;
        Some(Page {
            computer: visit.computer.clone(),
            services: visit.answer.as_ref().map(|answer| answer.rows.clone()),
            reading: self.reading(visit),
        })
    }

    /// The page of one of its services. It's there for each id, also for one that has just gone. `None` if no page is open.
    pub fn service(&self, id: &str) -> Option<ServicePage> {
        let visit = self.visit.as_ref()?;
        let service = visit.service(id);
        Some(ServicePage {
            title: visit.title(id, None),
            is_gone: visit.answer.is_some() && service.is_none(),
            groups: service.map(|it| it.rows.clone()).unwrap_or_default(),
            things: service.map(|it| it.things.clone()).unwrap_or_default(),
            reading: self.reading(visit),
        })
    }

    /// The page of one group of a service. It's there for each id, like that of a service.
    pub fn group(&self, service: &str, id: &str) -> Option<GroupPage> {
        let visit = self.visit.as_ref()?;
        let group = visit.service(service).and_then(|it| it.groups.get(id));
        Some(GroupPage {
            title: visit.title(service, Some(id)),
            is_gone: visit.answer.is_some() && group.is_none(),
            things: group.map(|it| it.things.clone()).unwrap_or_default(),
            reading: self.reading(visit),
        })
    }
}

impl Visit {
    fn new(computer: ComputerKey) -> Self {
        Self {
            computer,
            answer: None,
            checked_at: None,
            failed: None,
            out: None,
            is_owed: false,
            titles: HashMap::new(),
        }
    }

    fn takes(&mut self, answer: Answer, now: Millis) {
        for (id, service) in &answer.services {
            self.titles
                .insert((id.clone(), None), service.title.clone());
            for (group, its) in &service.groups {
                let key = (id.clone(), Some(group.clone()));
                self.titles.insert(key, its.title.clone());
            }
        }
        self.answer = Some(answer);
        self.checked_at = Some(now);
        self.failed = None;
    }

    fn service(&self, id: &str) -> Option<&Service> {
        self.answer.as_ref()?.services.get(id)
    }

    fn title(&self, service: &str, group: Option<&str>) -> Option<Title> {
        let key = (service.into(), group.map(Into::into));
        self.titles.get(&key).cloned()
    }
}
