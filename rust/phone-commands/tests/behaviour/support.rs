//! Small helpers for the tests.

use std::path::PathBuf;

use phone_commands::{
    Ask, AskId, Came, Card, Chat, CommandKey, Commands, Event, Given, Kept, Millis, Now, Order,
    Page, PressId, Run, RunEnd, Shown,
};
use serde_json::{Value, json};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

/// The time of day at the beginning of each test.
pub const REAL: Millis = 1_800_000_000_000;

pub const STUDIO: &str = "studio";

pub fn chat(session: &str) -> Chat {
    Chat {
        computer: STUDIO.into(),
        harness: "opencode2".into(),
        session: session.into(),
    }
}

pub fn key(service: &str, id: &str) -> CommandKey {
    CommandKey {
        service: service.into(),
        id: id.into(),
    }
}

/// One phone, and everything that the crate says.
pub struct Phone {
    pub commands: Commands,
    pub now: Millis,
    /// What it said last.
    pub said: Vec<Order>,
}

impl Phone {
    pub fn new() -> Self {
        Self::found(Vec::new())
    }

    pub fn found(kept: Vec<Kept>) -> Self {
        let now = Now {
            steady: 0,
            real: REAL,
        };
        let (commands, said) = Commands::start(kept, '.', now);
        Self {
            commands,
            now: 0,
            said,
        }
    }

    /// The chat `ses_1` is open and quiet, and its list has these commands.
    pub fn with(entries: &[Value]) -> Self {
        let mut phone = Self::new();
        phone.event(Event::Session(STUDIO.into(), true));
        phone.event(Event::Open(chat("ses_1")));
        phone.event(Event::Quiet);
        phone.tells_the_subject();
        phone.answers(&json!({ "commands": entries }));
        phone
    }

    /// The same, and the first command is in the field. Its preview is on the screen.
    pub fn with_card(entry: &Value, preview: &Value) -> Self {
        let mut phone = Self::with(std::slice::from_ref(entry));
        phone.picks(entry);
        phone.answers(preview);
        phone
    }

    pub fn event(&mut self, event: Event) -> &[Order] {
        let now = Now {
            steady: self.now,
            real: REAL + self.now,
        };
        self.said = self.commands.handle(event, now);
        &self.said
    }

    /// Lets the time go on, with a tick whenever the crate has asked for one. Gives everything that it said meanwhile.
    pub fn wait(&mut self, span: Millis) -> &[Order] {
        let end = self.now + span;
        let mut said = Vec::new();
        while let Some(at) = self.commands.wake_at().filter(|at| *at <= end) {
            self.now = self.now.max(at);
            self.event(Event::Tick);
            said.append(&mut self.said);
        }
        self.now = end;
        self.said = said;
        &self.said
    }

    // What a computer says

    /// The only question that it has asked with the last event.
    #[track_caller]
    pub fn asked(&self) -> Ask {
        let asks: Vec<_> = asks(&self.said);
        let [ask] = &asks[..] else {
            panic!("not one question: {:?}", self.said);
        };
        ask.clone()
    }

    pub fn hears(&mut self, id: AskId, came: Came) -> &[Order] {
        self.event(Event::Heard(id, came))
    }

    /// Answers the question that was just asked.
    #[track_caller]
    pub fn answers(&mut self, body: &Value) -> &[Order] {
        let id = self.asked().id;
        self.hears(id, came(body))
    }

    #[track_caller]
    pub fn tells_the_subject(&mut self) {
        let ask = self.asked();
        assert_eq!(ask.operation, "session.details");
        let params: Value = serde_json::from_str(&ask.params).expect("it's JSON");
        self.answers(&json!({"subject": subject(params["session"].as_str().expect("a chat"))}));
    }

    // What the person does

    pub fn types(&mut self, text: &str) {
        self.event(Event::Draft {
            text: text.into(),
            has_more: false,
        });
    }

    pub fn picks(&mut self, entry: &Value) {
        self.event(Event::Pick(key_of(entry)));
    }

    pub fn sets(&mut self, key: &str, text: &str) {
        self.event(Event::Set {
            key: key.into(),
            given: Given::Text(text.into()),
        });
    }

    /// Presses the button for its whole time, with the preview that is on the screen.
    #[track_caller]
    pub fn presses(&mut self, id: u64) -> &[Order] {
        let seen = self.shown().id;
        self.event(Event::Press {
            id: PressId(id),
            seen,
            held: true,
        })
    }

    pub fn ends(&mut self, id: u64, end: RunEnd) {
        self.event(Event::Ended(PressId(id), end));
    }

    // What there is to see

    pub fn page(&self) -> Page {
        self.commands.page()
    }

    #[track_caller]
    pub fn card(&self) -> Card {
        self.page().card.expect("a card")
    }

    #[track_caller]
    pub fn shown(&self) -> Shown {
        self.card().preview.shown.expect("a preview")
    }

    pub fn is_on(&self) -> bool {
        self.card().run.is_some_and(|run| run.is_on)
    }

    /// The only run that was given out with the last event.
    #[track_caller]
    pub fn run(&self) -> Run {
        let runs = runs(&self.said);
        let [run] = &runs[..] else {
            panic!("not one run: {:?}", self.said);
        };
        run.clone()
    }

    pub fn titles(&self) -> Vec<String> {
        self.page().list.into_iter().map(|row| row.title).collect()
    }
}

pub fn asks(said: &[Order]) -> Vec<Ask> {
    let asks = said.iter().filter_map(|order| match order {
        Order::Ask(ask) => Some(ask.clone()),
        _ => None,
    });
    asks.collect()
}

pub fn runs(said: &[Order]) -> Vec<Run> {
    let runs = said.iter().filter_map(|order| match order {
        Order::Run(run) => Some(run.clone()),
        _ => None,
    });
    runs.collect()
}

pub fn came(body: &Value) -> Came {
    Came::Answer(body.to_string().into_bytes())
}

pub fn said(body: &Value) -> RunEnd {
    RunEnd::Answered(body.to_string().into_bytes())
}

pub fn subject(session: &str) -> Value {
    json!({"runner": "thalamus-harness", "harness": "opencode2", "session": session})
}

/// A command in a list.
pub fn entry(id: &str, title: &str, effects: &[&str], args: Value) -> Value {
    let mut command = json!({"id": id, "title": title, "summary": format!("About {id}."), "subject": "session",
        "args": args, "effects": effects});
    if effects != ["read"] {
        command["run"] = json!({});
    }
    json!({"module": "garden", "command": command})
}

pub fn key_of(entry: &Value) -> CommandKey {
    let text = |value: &Value| value.as_str().expect("a text").to_owned();
    CommandKey {
        service: text(&entry["module"]),
        id: text(&entry["command"]["id"]),
    }
}

/// A preview that says how many beds there are.
pub fn beds(version: &str, beds: i64) -> Value {
    json!({"version": version, "available": true, "effect": "Opens the tap.", "facts": [{"label": "Beds", "value": beds}]})
}

pub fn params(json: &str) -> Value {
    serde_json::from_str(json).expect("it's JSON")
}

pub fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }

    pub fn one_of<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}
