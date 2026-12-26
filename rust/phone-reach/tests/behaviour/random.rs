//! Two computers whose services come and go while somebody reads.
//!
//! After every step the pages show exactly the last answer that came in this visit. When everything is quiet, they say what the computer
//! says.

use std::collections::{BTreeMap, BTreeSet};

use phone_reach::*;
use serde_json::Value;

use crate::support::*;

const COMPUTERS: [&str; 2] = ["studio", "home"];

/// The services of a computer, each with its state.
type Services = BTreeMap<String, &'static str>;

fn answer_of(services: &Services) -> Value {
    let all: Vec<Value> = services
        .iter()
        .map(|(id, state)| service(id, state))
        .collect();
    answer(&all)
}

struct World {
    random: Random,
    phone: Phone,
    sessions: [Option<Session>; 2],
    services: [Services; 2],
    /// Questions and notices on their way, and answers on their way back.
    asked: Vec<(AskId, usize)>,
    notices: Vec<usize>,
    answers: Vec<(AskId, usize, Option<Services>)>,
    count: u64,
    /// The page that is open, the last answer in this visit, and every service that was there in it.
    open: Option<(usize, Option<Services>, BTreeSet<String>)>,
    reached: BTreeSet<String>,
}

impl World {
    fn step(&mut self) {
        match self.random.below(12) {
            0 => {
                let which = self.random.below(2);
                self.sessions[which] = match self.sessions[which] {
                    Some(_) => None,
                    None => {
                        self.count += 1;
                        // Notices of the old watch are lost, and the new one opens.
                        self.notices.retain(|it| *it != which);
                        self.notices.push(which);
                        let reads = !self.random.once_in(8);
                        session(self.count).map(|it| Session { reads, ..it })
                    }
                };
                self.tells_computers();
            }
            1..4 => {
                let which = self.random.below(2);
                let id = ["notes", "mail", "board"][self.random.below(3)];
                match self.random.below(4) {
                    0 => drop(self.services[which].remove(id)),
                    state => {
                        let state = ["on", "off", "mixed"][state - 1];
                        self.services[which].insert(id.into(), state);
                    }
                }
                if self.sessions[which].is_some() {
                    self.notices.push(which);
                }
            }
            4 if self.open.is_none() || self.random.once_in(3) => {
                let which = self.random.below(2);
                self.opens(which);
            }
            5 if self.random.once_in(4) => {
                self.open = None;
                self.phone.event(Event::Close);
            }
            6 => self.phone.event(Event::Look),
            _ => {
                let is_lost = self.random.once_in(6);
                self.something_arrives(is_lost);
            }
        }
        self.check();
    }

    fn opens(&mut self, which: usize) {
        self.open = Some((which, None, BTreeSet::new()));
        self.phone.event(Event::Open(key(COMPUTERS[which])));
    }

    fn tells_computers(&mut self) {
        let all = [0, 1].map(|at| (COMPUTERS[at], self.sessions[at]));
        self.phone.computers(&all);
    }

    fn something_arrives(&mut self, is_lost: bool) {
        let all = self.asked.len() + self.notices.len() + self.answers.len();
        if all == 0 {
            return;
        }
        let at = self.random.below(all);
        if at < self.asked.len() {
            let (id, which) = self.asked.swap_remove(at);
            let says = self.sessions[which].map(|_| self.services[which].clone());
            self.answers.push((id, which, says));
        } else if at < self.asked.len() + self.notices.len() {
            let which = self.notices.swap_remove(at - self.asked.len());
            self.phone.event(Event::Changed(key(COMPUTERS[which])));
        } else {
            let at = at - self.asked.len() - self.notices.len();
            let (id, _, services) = self.answers.swap_remove(at);
            self.phone.now += 1;
            let now = self.phone.now;
            let Some(services) = services.filter(|_| !is_lost) else {
                return self.phone.event(Event::Heard(id, Came::NoAnswer, now));
            };
            let body = answer_of(&services).to_string();
            let came = Came::Answer(body.as_bytes());
            self.phone.event(Event::Heard(id, came, now));
            if self.phone.reach.page().and_then(|it| it.reading.checked_at) == Some(now) {
                let (_, last, ever) = self.open.as_mut().expect("a page has taken it");
                ever.extend(services.keys().cloned());
                *last = Some(services);
            }
        }
    }

    fn check(&mut self) {
        let asks = std::mem::take(&mut self.phone.asks);
        for (id, computer) in asks {
            let which = COMPUTERS
                .iter()
                .position(|it| *it == computer.as_str())
                .unwrap();
            assert_eq!(self.open.as_ref().map(|it| it.0), Some(which));
            assert!(self.sessions[which].is_some_and(|it| it.reads));
            self.asked.push((id, which));
        }
        let page = self.phone.reach.page();
        let Some((which, last, ever)) = &self.open else {
            assert_eq!(page, None);
            assert!(self.phone.watched.is_empty());
            return;
        };
        assert_eq!(self.phone.watched, [key(COMPUTERS[*which])]);
        let page = page.expect("it's open");
        self.reached
            .extend(page.reading.trouble.map(|it| format!("{it:?}")));
        let Some(last) = last else {
            assert_eq!((page.services, page.reading.checked_at), (None, None));
            return;
        };
        let rows = page.services.expect("there was an answer");
        let shown = rows.iter().map(|row| (row.id.to_string(), row.stands));
        let expected = last
            .iter()
            .map(|(id, state)| (id.clone(), Some(stands(state))));
        assert!(shown.eq(expected), "{rows:?} isn't {last:?}");
        for id in ["notes", "mail", "board"] {
            let (service, group) = (
                self.phone.reach.service(id).unwrap(),
                self.phone.reach.group(id, "all").unwrap(),
            );
            let is_here = last.contains_key(id);
            assert_eq!((service.is_gone, group.is_gone), (!is_here, !is_here));
            assert_eq!(
                (service.groups.len(), group.things.len()),
                (is_here.into(), is_here.into())
            );
            assert_eq!(service.title.is_some(), ever.contains(id));
            if service.is_gone && service.title.is_some() {
                self.reached.insert("gone with its title".into());
            }
        }
    }

    fn becomes_quiet(&mut self) {
        for which in [0, 1] {
            self.count += 1;
            self.sessions[which] = session(self.count);
            self.notices.push(which);
        }
        self.tells_computers();
        if self.open.is_none() {
            self.opens(0);
        }
        self.check();
        while self.asked.len() + self.notices.len() + self.answers.len() > 0 {
            self.something_arrives(false);
            self.check();
        }
        let (which, last, _) = self.open.as_ref().unwrap();
        assert_eq!(last.as_ref(), Some(&self.services[*which]));
        let reading = self.phone.page().reading;
        assert_eq!((reading.trouble, reading.is_under_way), (None, false));
    }
}

fn stands(state: &str) -> Stands {
    match state {
        "on" => Stands::AllOn,
        "off" => Stands::Off,
        _ => Stands::SomeOn,
    }
}

#[test]
fn whatever_happens_the_pages_show_the_last_answer() {
    let mut reached = BTreeSet::new();
    for case in 0..2_000 {
        struct Name(u64);
        impl Drop for Name {
            fn drop(&mut self) {
                if std::thread::panicking() {
                    eprintln!("this was case {}", self.0);
                }
            }
        }
        let _name = Name(case);
        let mut world = World {
            random: Random(case),
            phone: Phone::default(),
            sessions: [None; 2],
            services: Default::default(),
            asked: Vec::new(),
            notices: Vec::new(),
            answers: Vec::new(),
            count: 0,
            open: None,
            reached: BTreeSet::new(),
        };
        world.tells_computers();
        for _ in 0..100 {
            world.step();
        }
        world.becomes_quiet();
        reached.append(&mut world.reached);
    }
    for what in ["Away", "NotOffered", "NoAnswer", "gone with its title"] {
        assert!(reached.contains(what), "never seen: {what}");
    }
}
