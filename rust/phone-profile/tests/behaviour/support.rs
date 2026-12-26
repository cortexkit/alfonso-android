//! A phone with a few computers, whose questions are answered by hand.

use phone_profile::*;
use serde_json::{Value as Json, json};

pub fn session(number: u64) -> Option<Session> {
    Some(Session {
        number,
        reads: true,
        saves: true,
        lists: true,
    })
}

/// A profile as a computer says it. The token is any text that differs from the others.
pub fn said(token: &str, user: Json, knows: &[(&str, &str, &str)]) -> Json {
    let one = |(kind, id, text): &(&str, &str, &str)| json!({"scope": {"kind": kind, "id": id}, "text": text});
    let knows: Vec<Json> = knows.iter().map(one).collect();
    json!({"result": {"token": token, "unchanged": false, "user": user, "expertise": knows}})
}

pub fn named(token: &str, name: &str) -> Json {
    said(token, json!({ "name": name }), &[])
}

pub fn unchanged(token: &str) -> Json {
    json!({"result": {"token": token, "unchanged": true}})
}

/// A question that is out.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub id: AskId,
    pub computer: String,
    pub question: Question,
    pub params: Json,
}

pub struct Phone {
    pub profile: Profile,
    pub asked: Vec<Asked>,
    pub calls: Vec<Call>,
    pub kept: Option<Vec<u8>>,
}

impl Phone {
    /// With these computers, and nothing read.
    pub fn with(computers: &[(&str, Option<Session>)]) -> Self {
        let mut phone = Self {
            profile: Profile::new(None),
            asked: Vec::new(),
            calls: Vec::new(),
            kept: None,
        };
        phone.computers(computers);
        phone
    }

    /// With one computer that has said this.
    pub fn after(answer: &Json) -> Self {
        let mut phone = Self::with(&[("studio", session(1))]);
        phone.event(Event::Look);
        phone.hears(answer);
        phone
    }

    pub fn computers(&mut self, computers: &[(&str, Option<Session>)]) {
        let all = computers.iter().map(|(key, session)| Computer {
            key: ComputerKey::from(*key),
            session: *session,
        });
        self.event(Event::Computers(all.collect()));
    }

    pub fn event(&mut self, event: Event<'_>) {
        for order in self.profile.handle(event) {
            match order {
                Order::Ask {
                    id,
                    computer,
                    question,
                    params,
                } => self.asked.push(Asked {
                    id,
                    computer: computer.as_str().to_owned(),
                    question,
                    params: serde_json::from_str(&params).expect("it's JSON"),
                }),
                Order::Save(call) => self.calls.push(call),
                Order::Keep(bytes) => self.kept = bytes,
            }
        }
    }

    /// The oldest question is answered with this.
    pub fn hears(&mut self, answer: &Json) -> Asked {
        let asked = self.asked.remove(0);
        self.event(Event::Heard(
            asked.id,
            Came::Answer(answer.to_string().as_bytes()),
        ));
        asked
    }

    pub fn hears_nothing(&mut self) -> Asked {
        let asked = self.asked.remove(0);
        self.event(Event::Heard(asked.id, Came::Nothing));
        asked
    }

    pub fn saves(&mut self, id: u64, change: Change) -> Call {
        self.event(Event::Save(SaveId(id), change));
        self.calls.pop().expect("it goes out")
    }

    pub fn ends(&mut self, id: u64, end: End<'_>) {
        self.event(Event::Ended(SaveId(id), end));
    }

    pub fn lines(&self) -> Lines {
        self.profile.page().lines.expect("a computer has said them")
    }

    pub fn name(&self) -> Line<std::sync::Arc<str>> {
        self.lines().name
    }

    /// What became of the last save.
    pub fn end(&self) -> Option<SavedEnd> {
        self.profile.page().saved.map(|saved| saved.end)
    }
}

pub fn is(text: &str) -> Line<std::sync::Arc<str>> {
    Line {
        value: Value::Is { value: text.into() },
        is_saving: false,
    }
}

pub fn being_saved(text: &str) -> Line<std::sync::Arc<str>> {
    Line {
        is_saving: true,
        ..is(text)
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
