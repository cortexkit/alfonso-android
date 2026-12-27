//! A phone with its screen, whose services the test itself speaks for.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashSet, VecDeque},
};

use phone_context::{
    Address, Batch, Call, Change, ComputerId, Contexts, Event, Facts, Failure, Fills, Now, Number,
    Order, PanelFills, Rows, StepRow,
};
pub use serde_json::{Value, json};

pub const SECOND: i64 = 1_000;
pub const COMPUTER: ComputerId = ComputerId(1);

pub const FEED: &str = "usage.steps.read";
pub const FEED_WATCH: &str = "usage.steps.subscribe";
pub const HISTORY: &str = "usage.cache.steps";
pub const SNAPSHOT: &str = "usage.steps.context";
pub const SECTION: &str = "session_data.read";
pub const CONTEXT_WATCH: &str = "context.watch";
pub const WHY: &str = "context.cache_why";
pub const RUNNER: &str = "agent.session_for_harness";

/// `value` with the members of `more` put over its own. A `null` takes a member away.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        if member.is_null() {
            members.remove(name);
        } else {
            members.insert(name.clone(), member.clone());
        }
    }
    value
}

/// A step as the feed names it: 90 of its 100 tokens came from the cache.
pub fn step(id: &str, at: i64) -> Value {
    json!({"step_ref": id, "harness": "pi", "session": "s1", "source": "file", "occurred_at_ms": at, "input": 7,
        "cache_read": 90, "cache_write": 3, "output": 20, "prompt": 100, "retention": 0.97, "verdict": "stable",
        "prompt_dropped": false})
}

/// A step that has lost its cache because Magic Context has rebuilt the history.
pub fn rebuilt(id: &str, at: i64, view: u64) -> Value {
    let more = json!({"verdict": "bust", "cause": "view_changed", "view_version": view, "cache_read": 10, "input": 87});
    with(step(id, at), more)
}

pub fn page(rows: &[Value], next: Option<&str>, through: &str) -> Value {
    json!({"result": {"rows": rows, "next": next, "through": through}})
}

/// A page of the older steps. One without a number there gets its moment as one.
pub fn older(steps: &[Value], has_earlier: bool) -> Value {
    let numbered = steps.iter().map(|step| {
        let number = json!({"cursor": step["occurred_at_ms"]});
        with(number, step.clone())
    });
    let steps: Vec<Value> = numbered.collect();
    json!({"result": {"harness": "pi", "session": "s1", "steps": steps, "earlier_steps": has_earlier, "undated_steps": 0}})
}

pub fn breakdown(total: u64, version: &str) -> Value {
    json!({"result": {"state": "ready", "version": version, "row": {"as_of": {"at_ms": 30, "step_ref": "m3"},
        "context_window": {"source": "usage", "tokens": 1000}, "managed": {"value": true},
        "parts": [{"part": "system_prompt", "estimate": false, "tokens": total / 4},
            {"part": "tool_definitions", "estimate": true, "tokens": null}],
        "total": {"source": "provider", "tokens": total}, "unattributed": total - total / 4}}})
}

pub fn not_managed() -> Value {
    json!({"result": {"state": "ready", "version": "u1", "row": {"managed": {"value": false}, "parts": []}}})
}

pub fn summarizer(more: Value) -> Value {
    json!({"result": {"state": "ready", "row": {"summarizer": more}}})
}

pub fn runner(name: &str) -> Value {
    json!({"result": {"harness": "pi", "session": "s1", "runner": name}})
}

pub fn at(harness: &str, session: &str) -> Address {
    Address {
        computer: COMPUTER,
        harness: harness.into(),
        session: session.into(),
    }
}

pub fn refused(code: &str) -> Failure {
    refused_with(code, &Value::Null)
}

/// With what belongs to the code.
pub fn refused_with(code: &str, detail: &Value) -> Failure {
    Failure::Refused {
        code: code.to_owned(),
        detail: (!detail.is_null()).then(|| detail.to_string().into_bytes()),
    }
}

thread_local! {
    static NOTES: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) };
}

/// So many of the last things that have happened are printed when a random world goes wrong.
const NOTED: usize = 60;

fn notes(line: impl FnOnce() -> String) {
    NOTES.with_borrow_mut(|notes| {
        notes.push_back(line());
        if notes.len() > NOTED {
            notes.pop_front();
        }
    });
}

/// What has happened last.
pub fn noted() -> String {
    NOTES.with_borrow_mut(|notes| Vec::from(std::mem::take(notes)).join("\n"))
}

/// What a screen has of a page. It only knows what the batches have told it.
#[derive(Clone, Debug, Default)]
pub struct Screen {
    pub rows: Vec<StepRow>,
    pub facts: Option<Facts>,
    pub revision: u64,
}

impl Screen {
    pub fn takes(&mut self, batch: Batch) {
        assert!(batch.revision > self.revision);
        self.revision = batch.revision;
        self.facts = Some(batch.facts);
        match batch.steps {
            Rows::Fresh(rows) => self.rows = rows,
            Rows::Changes(changes) => {
                for change in changes {
                    self.changes(change);
                }
            }
        }
        let keys: HashSet<_> = self.rows.iter().map(|row| &row.key).collect();
        assert_eq!(keys.len(), self.rows.len(), "a step is there twice");
        assert!(self.rows.is_sorted_by(|above, below| above.at >= below.at));
    }

    fn changes(&mut self, change: Change<StepRow>) {
        let place = |rows: &[StepRow], key| {
            // Older steps come at the end, and thousands can be above them.
            let found = rows.iter().rposition(|row: &StepRow| row.key == key);
            found.expect("a row that the screen has")
        };
        match change {
            Change::Remove(key) => {
                let index = place(&self.rows, key);
                self.rows.remove(index);
            }
            Change::Put { after, row } => {
                let index = after.map_or(0, |after| place(&self.rows, after) + 1);
                self.rows.insert(index, row);
            }
            Change::Replace(row) => {
                let index = place(&self.rows, row.key.clone());
                self.rows[index] = row;
            }
        }
    }

    pub fn ids(&self) -> Vec<&str> {
        self.rows.iter().map(|row| &*row.key.0).collect()
    }

    pub fn facts(&self) -> &Facts {
        self.facts.as_ref().expect("a batch has come")
    }
}

/// A phone, with everything that it has asked and nobody has answered yet.
pub struct Phone {
    pub contexts: Contexts,
    pub now: Now,
    pub open: BTreeMap<Number, Call>,
    /// How long each open question may take.
    pub patience: BTreeMap<Number, i64>,
    pub screen: Screen,
    pub panel: Option<PanelFills>,
    /// Everything that was ever asked or watched, by its operation.
    pub asked: Vec<(&'static str, Value)>,
}

impl Phone {
    /// Without a session.
    pub fn alone() -> Self {
        Self {
            contexts: Contexts::new(),
            now: Now {
                steady: 0,
                real: 1_700_000_000_000,
            },
            open: BTreeMap::new(),
            patience: BTreeMap::new(),
            screen: Screen::default(),
            panel: None,
            asked: Vec::new(),
        }
    }

    /// With a session, and the tab of Fay in front.
    pub fn new() -> Self {
        let mut phone = Self::alone();
        phone.session(Some(1));
        phone.opens("ag_fay", "pi", "s1");
        phone
    }

    /// The same, after everything was read: these steps are all that the chat has.
    pub fn with(steps: &[Value]) -> Self {
        let mut phone = Self::new();
        phone.stands(FEED_WATCH);
        phone.answers(HISTORY, &older(steps, false));
        phone.answers(FEED, &page(&[], None, "c1"));
        phone.answers(RUNNER, &runner("runs"));
        phone.stands(CONTEXT_WATCH);
        phone.answers(SECTION, &breakdown(400, "v1"));
        phone.answers_summary(json!({"state": "idle"}));
        phone
    }

    pub fn happens(&mut self, event: Event) {
        notes(|| match &event {
            Event::Answer { number, result } => {
                let result = result.as_ref().map(|body| String::from_utf8_lossy(body));
                format!("{}: {number:?} {result:?}", self.now.steady)
            }
            Event::Notice { number, body } => {
                let body = String::from_utf8_lossy(body);
                format!("{}: {number:?} brings {body}", self.now.steady)
            }
            event => format!("{}: {event:?}", self.now.steady),
        });
        let out = self.contexts.handle(self.now, event);
        for order in out.orders {
            notes(|| format!("    {order:?}"));
            match order {
                Order::Ask {
                    number,
                    call,
                    patience,
                    ..
                } => {
                    self.patience.insert(number, patience);
                    self.notes(number, call);
                }
                Order::Watch { number, call, .. } => self.notes(number, call),
                Order::Forget(number) | Order::Close(number) => {
                    self.open.remove(&number).expect("something that is open");
                }
            }
        }
        if let Some(wake) = self.contexts.wake_at() {
            assert!(wake > self.now.steady, "it would be woken for ever");
        }
        if let Some(batch) = self.contexts.take() {
            self.screen.takes(batch);
            assert!(self.contexts.take().is_none(), "nothing is new");
        }
        if let Some(panel) = self.contexts.take_panel() {
            self.panel = Some(panel);
        }
    }

    fn notes(&mut self, number: Number, call: Call) {
        let params: Value = serde_json::from_str(&call.params).expect("JSON");
        self.asked.push((call.operation, params));
        self.open.insert(number, call);
    }

    pub fn session(&mut self, session: Option<u64>) {
        self.tracker_session(session, false);
    }

    pub fn tracker_session(&mut self, session: Option<u64>, steps_summary: bool) {
        self.open.clear();
        self.happens(Event::Session {
            computer: COMPUTER,
            session,
            steps_summary,
        });
    }

    pub fn opens(&mut self, fonso: &str, harness: &str, session: &str) {
        self.happens(Event::Open {
            fonso: fonso.into(),
            at: Some(at(harness, session)),
        });
    }

    pub fn opens_panel(&mut self) {
        self.happens(Event::PanelOpened {
            fonso: "ag_fay".into(),
            at: Some(at("pi", "s1")),
        });
    }

    /// The person comes near the last rows, or taps "Try again" there.
    pub fn nears_the_end(&mut self) {
        self.happens(Event::NearTheEnd("ag_fay".into()));
    }

    /// The open call of this operation. The two sections of Magic Context are told apart by [`summary`](Self::summary).
    pub fn find(&self, operation: &str) -> Option<Number> {
        let is_it = |call: &&Call| {
            call.operation == operation && !call.params.contains(r#""section":"summarizer""#)
        };
        let mut found = self.open.iter().filter(|(_, call)| is_it(call));
        let number = found.next().map(|(number, _)| *number);
        assert!(found.next().is_none(), "{operation} is asked twice at once");
        number
    }

    pub fn number(&self, operation: &str) -> Number {
        let number = self.find(operation);
        number.unwrap_or_else(|| panic!("{operation} isn't open: {:?}", self.open))
    }

    fn summary(&self) -> Number {
        let is_it = |call: &&Call| call.params.contains(r#""section":"summarizer""#);
        let mut found = self.open.iter().filter(|(_, call)| is_it(call));
        *found.next().expect("the summary is asked for").0
    }

    fn ends(&mut self, number: Number, result: Result<Vec<u8>, Failure>) {
        self.open.remove(&number);
        self.happens(Event::Answer { number, result });
    }

    pub fn answers(&mut self, operation: &str, body: &Value) {
        self.answers_exactly(operation, &body.to_string());
    }

    pub fn answers_exactly(&mut self, operation: &str, body: &str) {
        let number = self.number(operation);
        self.ends(number, Ok(body.as_bytes().to_vec()));
    }

    pub fn answers_summary(&mut self, state: Value) {
        let number = self.summary();
        let body = summarizer(state).to_string();
        self.ends(number, Ok(body.into_bytes()));
    }

    pub fn fails(&mut self, operation: &str, failure: Failure) {
        let number = self.number(operation);
        self.ends(number, Err(failure));
    }

    pub fn fails_summary(&mut self, failure: Failure) {
        let number = self.summary();
        self.ends(number, Err(failure));
    }

    pub fn stands(&mut self, operation: &str) {
        let number = self.number(operation);
        self.happens(Event::WatchStands(number));
    }

    pub fn notice(&mut self, operation: &str, body: &Value) {
        let number = self.number(operation);
        self.happens(Event::Notice {
            number,
            body: body.to_string().into_bytes(),
        });
    }

    pub fn watch_ends(&mut self, operation: &str, result: Result<(), Failure>) {
        let number = self.number(operation);
        self.open.remove(&number);
        self.happens(Event::WatchEnded { number, result });
    }

    /// Lets time pass, with every wake on the way.
    pub fn waits(&mut self, time: i64) {
        let until = self.now.steady + time;
        while let Some(wake) = self.contexts.wake_at().filter(|wake| *wake <= until) {
            self.goes_to(wake);
            self.happens(Event::Tick);
        }
        self.goes_to(until);
    }

    pub fn goes_to(&mut self, steady: i64) {
        self.now.real += steady - self.now.steady;
        self.now.steady = steady;
    }

    /// One more step, of which the watch tells.
    pub fn makes(&mut self, step: Value, through: &str) {
        self.notice(FEED_WATCH, &json!({"through": through}));
        self.answers(FEED, &page(&[step], None, through));
    }

    /// The parameters of the last call of this operation.
    pub fn last(&self, operation: &str) -> &Value {
        let mut all = self.asked.iter().rev();
        let found = all.find(|(name, _)| *name == operation);
        &found.expect("it was asked").1
    }

    pub fn count(&self, operation: &str) -> usize {
        self.asked
            .iter()
            .filter(|(name, _)| *name == operation)
            .count()
    }

    pub fn facts(&self) -> &Facts {
        self.screen.facts()
    }

    pub fn total(&self) -> Option<u64> {
        match &self.facts().fills {
            Fills::Measured(breakdown) => breakdown.total.map(|total| total.count),
            _ => None,
        }
    }
}

/// Chance that is the same on every computer: one seed always gives the same numbers.
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 16
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }
}
