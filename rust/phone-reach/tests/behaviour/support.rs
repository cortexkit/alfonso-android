//! A phone whose questions are answered by hand.

use phone_reach::*;
use serde_json::{Value, json};

pub fn key(name: &str) -> ComputerKey {
    ComputerKey::from(name)
}

pub fn session(number: u64) -> Option<Session> {
    Some(Session {
        number,
        reads: true,
    })
}

/// A service that has one thing, in a group.
pub fn service(id: &str, state: &str) -> Value {
    let thing = json!({"name": "do", "surface": "tool", "state": state, "requires": []});
    json!({"module": id, "display_name": format!("The {id}"), "state": state, "view_only": false,
        "groups": [{"id": "all", "title": "All of it", "state": state, "operations": [thing]}], "operations": []})
}

pub fn answer(services: &[Value]) -> Value {
    json!({ "modules": services })
}

#[derive(Default)]
pub struct Phone {
    pub reach: Reach,
    pub asks: Vec<(AskId, ComputerKey)>,
    pub watched: Vec<ComputerKey>,
    pub now: Millis,
}

impl Phone {
    /// With the page of studio open, and nothing answered.
    pub fn open() -> Self {
        let mut phone = Self::default();
        phone.computers(&[("studio", session(1)), ("home", session(2))]);
        phone.event(Event::Open(key("studio")));
        phone
    }

    /// With this answer of studio.
    pub fn with(answer: &Value) -> Self {
        let mut phone = Self::open();
        phone.hears(answer);
        phone
    }

    pub fn computers(&mut self, computers: &[(&str, Option<Session>)]) {
        let all = computers.iter().map(|(name, session)| Computer {
            key: key(name),
            session: *session,
        });
        self.event(Event::Computers(all.collect()));
    }

    pub fn event(&mut self, event: Event<'_>) {
        for order in self.reach.handle(event) {
            match order {
                Order::Ask { id, computer } => self.asks.push((id, computer)),
                Order::Watch(computer) => self.watched.push(computer),
                Order::StopWatching(computer) => {
                    let at = self.watched.iter().position(|it| *it == computer);
                    self.watched.remove(at.expect("it was watched"));
                }
            }
        }
    }

    /// The oldest question is answered with this, a second after the last one.
    pub fn hears(&mut self, answer: &Value) {
        self.comes(Came::Answer(answer.to_string().as_bytes()));
    }

    pub fn comes(&mut self, came: Came<'_>) {
        self.now += 1_000;
        let (id, _) = self.asks.remove(0);
        self.event(Event::Heard(id, came, self.now));
    }

    pub fn page(&self) -> Page {
        self.reach.page().expect("a page is open")
    }

    /// The ids of the services.
    pub fn ids(&self) -> Vec<String> {
        let services = self.page().services.expect("it has answered");
        services.iter().map(|it| it.id.to_string()).collect()
    }
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }
}
