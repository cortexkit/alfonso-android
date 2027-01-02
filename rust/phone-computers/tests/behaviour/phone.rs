//! A phone with these pages, and the words with which the tests speak of computers.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_computers::{
    At, Came, ChangeId, Computer, Computers, Event, Link, Offered, Order, Page, QuestionId, SignId,
    Signs, What,
};
use phone_views::{ComputerKey, ComputerName, Millis, Now, Reach};
use sentences::{Sentence, text};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

pub fn key(name: &str) -> ComputerKey {
    name.into()
}

/// It answers, and it offers both questions.
pub fn on(name: &str) -> Computer {
    on_with(name, 1, Offered::Yes)
}

pub fn on_with(name: &str, session: u64, offered: Offered) -> Computer {
    Computer {
        key: key(name),
        fingerprint: Some(name.to_lowercase().into()),
        pairing: 1,
        name: Arc::new(ComputerName {
            name: name.into(),
            mark: None,
        }),
        reach: Reach::Answering,
        link: Some(Link {
            session,
            read: offered,
            notes: offered,
            update: Offered::TooOld,
            standing: Offered::TooOld,
            names_main: false,
            signs: None,
        }),
    }
}

pub fn off(name: &str) -> Computer {
    Computer {
        reach: Reach::silent(Some(1_798_737_600_000)),
        link: None,
        ..on(name)
    }
}

pub fn part(id: &str, version: &str) -> Value {
    json!({
        "module_id": id, "name": format!("The {id}"), "version": version, "state": "running",
        "enabled": true, "live": true, "health": "ok", "health_line": "Running normally",
        "resources": {}, "cpu_last_hour": {},
    })
}

pub fn row(id: &str, from: &str, to: &str) -> Value {
    json!({"id": id, "name": format!("The {id}"), "from": from, "to": to})
}

/// What a computer answers.
pub fn answer(parts: &[Value], updates: &[Value]) -> Vec<u8> {
    let computer = json!({
        "schema": "ck.computer/v1", "read_at_ms": 1, "cortexkit": {"version": "0.25.80"},
        "parts": parts,
        "updates": {"report": {
            "schema": "ck.upgrade.check/v1", "index": {"state": "ok"}, "updates": updates,
        }},
        "update_from_here": {"possible": true},
    });
    json!({ "computer": computer }).to_string().into_bytes()
}

/// What a computer answers when it's asked for the notes of this part.
pub fn notes(part: &str, to: &str, versions: &[(&str, &str)]) -> Vec<u8> {
    let entries = versions.iter().map(|(version, notes)| {
        json!({"version": version, "published_at": "2026-12-20T10:00:00Z", "notes": notes})
    });
    let changelog = json!({"entries": entries.collect::<Vec<_>>()});
    json!({"notes": {"part": part, "from": "0.0.1", "to": to, "changelog": changelog}})
        .to_string()
        .into_bytes()
}

pub fn said(sentence: Option<&Sentence>) -> Option<String> {
    sentence.map(text)
}

/// Both clocks go on together here, and this is how far the time of day is ahead.
pub const REAL: Millis = 1_798_800_000_000;

/// A change that the phone has ordered.
#[derive(Clone, Debug, PartialEq)]
pub enum Sent {
    Accept { signed: SignId, plan: String },
    Start { plan: String },
}

pub struct Phone {
    pub rules: Computers,
    pub now: Millis,
    /// The questions that are under way, the oldest first.
    pub out: Vec<(QuestionId, ComputerKey, What)>,
    /// The number of the newest one.
    pub last_question: u64,
    /// What lies in the storage.
    pub kept: BTreeMap<ComputerKey, Vec<u8>>,
    pub writes: usize,
    pub notes: Vec<String>,
    /// What has happened and what the phone did then, for a life that breaks a promise.
    pub said: Vec<String>,
    /// What outlives the app for sure: the run of updates.
    pub run: Option<String>,
    /// How often it was written.
    pub run_writes: usize,
    /// The storage refuses what has to last.
    pub is_full: bool,
    /// The last thing that has to last couldn't be written. As in the app, that holds back only the one change that comes next.
    is_unwritten: bool,
    /// Android's checks that were opened, each with the time that is signed and both lines.
    pub signs: Vec<(SignId, Vec<Signs>, Millis, String)>,
    /// The signatures that may be used.
    pub signed: BTreeMap<SignId, (Vec<Signs>, Millis)>,
    /// The changes that are under way: what, at whom, and whether the storage has refused what has to be written first.
    pub changes: Vec<(ChangeId, ComputerKey, Sent, bool)>,
}

impl Phone {
    /// The app is in front, and none of the pages is open.
    pub fn new(computers: Vec<Computer>) -> Self {
        Self::after(computers, BTreeMap::new())
    }

    /// The same after an earlier start that has left this.
    pub fn after(computers: Vec<Computer>, kept: BTreeMap<ComputerKey, Vec<u8>>) -> Self {
        let mut phone = Self {
            rules: Computers::default(),
            now: 1_000_000,
            out: Vec::new(),
            last_question: 0,
            kept,
            writes: 0,
            notes: Vec::new(),
            said: Vec::new(),
            run: None,
            run_writes: 0,
            is_full: false,
            is_unwritten: false,
            signs: Vec::new(),
            signed: BTreeMap::new(),
            changes: Vec::new(),
        };
        phone.hears(Event::InFront(true));
        phone.hears(Event::Computers(computers));
        phone
    }

    /// Its last steps, when a test ends with a panic.
    fn says_its_last_steps(&self) {
        let from = self.said.len().saturating_sub(150);
        for line in &self.said[from..] {
            eprintln!("{line}");
        }
    }

    /// The next start of the app, with what lasted of this one and, if it's still there, what only saves a moment.
    pub fn next_start(mut self, computers: Vec<Computer>, kept: bool, me: &str) -> Self {
        let kept = if kept {
            std::mem::take(&mut self.kept)
        } else {
            BTreeMap::new()
        };
        let mut phone = Self::new(Vec::new());
        phone.rules = Computers::default();
        (phone.now, phone.is_full, phone.kept) = (self.now, self.is_full, kept);
        phone.run = self.run.take();
        phone.said = std::mem::take(&mut self.said);
        phone.said.push("the app begins anew".to_owned());
        phone.hears(Event::IsCalled(Some(me.into())));
        phone.hears(Event::InFront(true));
        phone.hears(Event::Computers(computers));
        phone
    }

    pub fn time(&self) -> Now {
        Now {
            steady: self.now,
            real: REAL + self.now,
        }
    }

    pub fn hears(&mut self, event: Event<'_>) {
        let mut said = format!("{} {event:?}", self.now);
        if let Event::Ended(id, _) = &event {
            said = format!("{} {id:?} has ended", self.now);
        }
        let orders = self.rules.handle(event, self.time());
        self.said.push(format!("{said} => {orders:?}"));
        for order in orders {
            match order {
                Order::Ask { id, computer, what } => {
                    self.last_question = id.0;
                    self.out.push((id, computer, what));
                }
                Order::Forget(id) => self.out.retain(|(one, ..)| *one != id),
                Order::Find(computer) => {
                    let value = self.kept.get(&computer).cloned();
                    self.hears(Event::Found(computer, value.as_deref()));
                }
                Order::Keep { computer, answer } => {
                    self.writes += 1;
                    self.kept.insert(computer, answer);
                }
                Order::Note(text) => self.notes.push(text),
                Order::Sign {
                    id,
                    computers,
                    issued_at_ms,
                    title,
                    names,
                } => {
                    let words = format!("{} | {}", text(&title), text(&names));
                    self.signs.push((id, computers, issued_at_ms, words));
                }
                Order::EndSign(id) => self.signs.retain(|(one, ..)| *one != id),
                Order::ForgetSigned(id) => assert!(self.signed.remove(&id).is_some()),
                Order::Accept {
                    id,
                    signed,
                    computer,
                    plan,
                } => {
                    assert!(self.signed.contains_key(&signed), "nobody has signed that");
                    let sent = Sent::Accept { signed, plan };
                    let is_refused = std::mem::take(&mut self.is_unwritten);
                    self.changes.push((id, computer, sent, is_refused));
                }
                Order::Start { id, computer, plan } => {
                    let sent = Sent::Start { plan };
                    let is_refused = std::mem::take(&mut self.is_unwritten);
                    self.changes.push((id, computer, sent, is_refused));
                }
                // What has left already goes on.
                Order::TakeBack(_) => {}
                Order::KeepRun(None) => self.run = None,
                Order::KeepRun(value) => {
                    self.is_unwritten = self.is_full;
                    self.run_writes += 1;
                    if !self.is_full {
                        self.run = value.map(|its| String::from_utf8(its).expect("a text"));
                    }
                }
                Order::FindRun => {
                    let value = self.run.clone();
                    self.hears(Event::FoundRun(value.as_deref().map(str::as_bytes)));
                }
            }
        }
    }

    pub fn opens(&mut self, at: At) {
        self.hears(Event::Opened);
        self.hears(Event::Comes(at));
    }

    /// The time goes on, and the rules are woken whenever they want it.
    pub fn waits(&mut self, span: Millis) {
        let until = self.now + span;
        while let Some(at) = self.rules.wake_at().filter(|at| *at <= until) {
            assert!(at > self.now, "it names a moment that has passed");
            self.now = at;
            self.hears(Event::Tick);
        }
        self.now = until;
    }

    /// Whom it asks for itself just now.
    pub fn asks(&self) -> Vec<&str> {
        let out = self.out.iter();
        out.filter(|(_, _, what)| *what == What::Itself)
            .map(|(_, computer, _)| computer.as_str())
            .collect()
    }

    /// Whom it asks what is new, and for which part.
    pub fn asks_what_is_new(&self) -> Vec<(&str, &str)> {
        let out = self
            .out
            .iter()
            .filter_map(|(_, computer, what)| match what {
                What::Notes(part) => Some((computer.as_str(), part.as_str())),
                What::Itself | What::Standing | What::Main => None,
            });
        out.collect()
    }

    /// The oldest question to this computer ends.
    pub fn ends(&mut self, computer: &str, came: Came<'_>) {
        let at = (self.out.iter()).position(|(_, one, _)| one.as_str() == computer);
        let (id, ..) = self.out.remove(at.expect("it's asked"));
        self.hears(Event::Ended(id, came));
    }

    pub fn answers(&mut self, computer: &str, body: &[u8]) {
        self.ends(computer, Came::Answer(body));
    }

    pub fn page(&self) -> Page {
        self.rules.page()
    }

    /// What stands at the ends of the rows in the list, by the computer.
    pub fn list(&self) -> Vec<String> {
        let list = self.page().list.into_iter().map(|row| {
            let mark = if row.end.needs_attention { "! " } else { "" };
            format!("{}: {mark}{}", row.computer, text(&row.end.words))
        });
        list.collect()
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.says_its_last_steps();
        }
    }
}
