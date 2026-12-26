//! Computers whose Spending Trackers answer, and a phone that carries out every order.

use std::{path::PathBuf, sync::Arc};

pub use phone_budgets::*;
use phone_wire::operations;
pub use serde_json::{Value, json};

/// The moment at which most tests begin. The samples were recorded then.
pub const NOW: Millis = 1_767_340_800_000;
pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;

pub const STATUS: &str = "spend.limits.status";
pub const EVENTS: &str = "spend.limits.events";
pub const CHECK: &str = "spend.limits.media_check";

pub const NAMES: [&str; 3] = ["studio", "mbp", "attic"];
/// The ids with which the computers speak about each other. The samples have the same ones.
pub const MACHINES: [&str; 3] = [
    "00000000000000000000000000000001",
    "00000000000000000000000000000002",
    "00000000000000000000000000000003",
];

pub fn text(words: &str) -> Arc<str> {
    words.into()
}

pub fn key(computer: usize) -> ComputerKey {
    ComputerKey::from(format!("key-of-{}", NAMES[computer]))
}

pub fn computer(index: usize) -> Computer {
    Computer {
        key: key(index),
        name: NAMES[index].into(),
        machine: Some(MACHINES[index].into()),
        has_small_answers: false,
    }
}

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn without(mut value: Value, name: &str) -> Value {
    value.as_object_mut().expect("an object").remove(name);
    value
}

pub fn spend(nanos: u64) -> Value {
    json!({"priced_nanos": nanos, "held_nanos": 0, "estimated_nanos": 0})
}

pub fn period(nanos: u64) -> Value {
    with(
        spend(nanos),
        json!({"reached": false, "resets_at_ms": NOW + 60 * MINUTE}),
    )
}

pub fn limited(nanos: u64, limit: u64) -> Value {
    with(period(nanos), json!({"limit_nanos": limit}))
}

pub fn sums(day: u64, month: u64) -> Value {
    json!({"day": period(day), "month": period(month)})
}

/// A status without anybody in it, synced at this moment. The revision is the moment, too.
pub fn status(synced_at: Option<Millis>, day: u64, month: u64) -> Value {
    json!({
        "time_zone": "Europe/Madrid", "at_limit": "refuse", "when_unreachable": "keep_going", "synced_at_ms": synced_at,
        "status_revision": synced_at.unwrap_or(1), "computers": [], "overall": sums(day, month), "alfonso_default": {},
        "alfonso": {}, "project": {}, "sign_in": {}, "unresolved_unmatched_metered_calls": 0, "media": [],
    })
}

pub fn answer(value: &Value) -> End {
    End::Answer(json!({ "result": value }).to_string().into_bytes())
}

/// A question that is under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub number: Number,
    pub computer: usize,
    pub operation: &'static str,
    pub params: Value,
}

#[derive(Debug)]
pub struct Phone {
    pub budgets: Budgets,
    pub now: Now,
    /// The questions that are under way.
    pub open: Vec<Asked>,
    /// The watches that were opened and not closed.
    pub watches: Vec<(Number, usize)>,
    /// How many questions there were at all.
    pub count: usize,
    pub unexpected: Option<String>,
}

fn kind_of(operation: &str) -> Option<operations::Kind> {
    operations::kind_of(ASTROCYTE, operation)
}

fn index(computer: &ComputerKey) -> usize {
    (0..NAMES.len())
        .find(|index| key(*index) == *computer)
        .expect("a computer")
}

impl Phone {
    /// So many paired computers, and the page isn't open.
    pub fn new(computers: usize) -> Self {
        let mut phone = Self {
            budgets: Budgets::new(),
            now: Now {
                steady: 5_000,
                real: NOW,
            },
            open: Vec::new(),
            watches: Vec::new(),
            count: 0,
            unexpected: None,
        };
        phone.on(Event::Computers((0..computers).map(computer).collect()));
        phone
    }

    /// The same with the page open.
    pub fn front(computers: usize) -> Self {
        let mut phone = Self::new(computers);
        phone.on(Event::Front(true));
        phone
    }

    /// One computer that has said this.
    pub fn with(status: &Value) -> Self {
        let mut phone = Self::front(1);
        phone.says(0, status);
        phone
    }

    pub fn on(&mut self, event: Event) {
        if let Event::WatchEnded(number) = event {
            self.watches.retain(|(open, _)| *open != number);
        }
        let output = self.budgets.on(event, self.now);
        self.unexpected = output.unexpected.map(|(_, why)| why.to_string());
        for order in output.orders {
            match order {
                Order::Ask {
                    number,
                    computer,
                    operation,
                    params,
                    patience,
                } => {
                    assert_eq!(kind_of(operation), Some(operations::Kind::Question));
                    assert_eq!(patience, 30 * SECOND);
                    self.count += 1;
                    self.open.push(Asked {
                        number,
                        computer: index(&computer),
                        operation,
                        params: serde_json::from_str(&params).expect("JSON"),
                    });
                }
                Order::Forget(number) => self.open.retain(|asked| asked.number != number),
                Order::Watch {
                    number,
                    computer,
                    operation,
                    params,
                } => {
                    assert_eq!(kind_of(operation), Some(operations::Kind::Watch));
                    assert_eq!(params, "{}");
                    self.watches.push((number, index(&computer)));
                }
                Order::Close(number) => self.watches.retain(|(open, _)| *open != number),
            }
        }
    }

    pub fn asked(&self, computer: usize, operation: &str) -> Option<Asked> {
        let is_it = |asked: &&Asked| asked.computer == computer && asked.operation == operation;
        self.open.iter().find(is_it).cloned()
    }

    /// The question under way at this computer ends so.
    pub fn ends(&mut self, computer: usize, operation: &str, end: End) {
        let asked = self.asked(computer, operation);
        let asked =
            asked.unwrap_or_else(|| panic!("no {operation} at {computer}: {:?}", self.open));
        self.open.retain(|one| one.number != asked.number);
        self.on(Event::Ended(asked.number, end));
    }

    /// The computer answers the question about its status.
    pub fn says(&mut self, computer: usize, status: &Value) {
        self.ends(computer, STATUS, answer(status));
        assert_eq!(self.unexpected, None);
    }

    /// The person reads everything anew, and this computer answers.
    pub fn says_anew(&mut self, computer: usize, status: &Value) {
        self.on(Event::Pulled);
        self.says(computer, status);
    }

    pub fn is_silent(&mut self, computer: usize) {
        self.ends(computer, STATUS, End::NoAnswer);
    }

    pub fn watch_of(&self, computer: usize) -> Number {
        let its = self.watches.iter().find(|(_, one)| *one == computer);
        its.expect("a watch").0
    }

    pub fn notice(&mut self, computer: usize, revision: i64) {
        let body = json!({"status_revision": revision, "events_cursor": "c0"});
        let event = Event::Notice(self.watch_of(computer), body.to_string().into_bytes());
        self.on(event);
    }

    /// Time goes by. The phone wakes whenever it wanted to.
    pub fn waits(&mut self, time: Millis) {
        let until = self.now.steady + time;
        while let Some(at) = self.budgets.wake_at().filter(|at| *at <= until) {
            let step = (at - self.now.steady).max(0);
            self.goes(step);
            self.on(Event::Tick);
            assert!(
                self.budgets
                    .wake_at()
                    .is_none_or(|next| next > self.now.steady),
                "it would never sleep"
            );
        }
        self.goes(until - self.now.steady);
    }

    fn goes(&mut self, step: Millis) {
        self.now.steady += step;
        self.now.real += step;
    }

    pub fn page(&self) -> Page {
        self.budgets.page(self.now.real)
    }

    pub fn shown(&self) -> Shown {
        self.page().shown.expect("a reply")
    }

    pub fn rows(&self, section: Section) -> Vec<Row> {
        let rows = self.shown().rows.into_iter();
        rows.filter(|row| row.section == section).collect()
    }

    /// Today's amount of everything together, which most tests tell a reply by.
    pub fn today(&self) -> Option<Nanos> {
        let page = self.page().shown?;
        let overall = page.rows.iter().find(|row| row.what == What::Overall);
        overall.expect("it's always there").amounts?.today.spent
    }

    /// The names of the Fonsos on the page, in their order, and "+2" for two that are folded.
    pub fn fonsos(&self) -> Vec<String> {
        let name = |row: Row| match row.what {
            What::Fonso { name, .. } => Some(name.map_or("?".to_owned(), |name| name.to_string())),
            What::More { count, .. } => Some(format!("+{count}")),
            _ => None,
        };
        (self.rows(Section::Fonsos).into_iter())
            .filter_map(name)
            .collect()
    }
}

pub fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// What stands in a sample, without the envelope of a reply.
pub fn sample(file: &str) -> Value {
    let bytes = std::fs::read(fixtures().join(file)).expect("a sample");
    let mut value: Value = serde_json::from_slice(&bytes).expect("JSON");
    for name in ["reply", "result"] {
        if let Some(inner) = value.get_mut(name) {
            value = inner.take();
        }
    }
    value
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// Runs a test with many random cases. A failing one says which it was.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
