//! Histories as a computer sends them, and a phone that reads them.

use phone_details::{Details, Doing, Habits, Millis, Request, Tab, WorkKey, WorkKind, WorkRow};
pub use serde_json::{Value, json};

pub const MINUTE: Millis = 60_000;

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

/// A Mason whose work is done. It began at `began` and took a minute.
pub fn done(id: &str, began: Millis) -> Value {
    json!({"kind": "mason", "id": id, "title": format!("about {id}"), "prompt": format!("Do {id}."), "status": "done",
        "startedAtMs": began, "endedAtMs": began + MINUTE})
}

/// A Mason at work.
pub fn runs(id: &str, began: Millis) -> Value {
    let more = json!({"status": "running", "endedAtMs": null, "runState": {"state": "running", "sinceMs": began}});
    with(done(id, began), more)
}

/// `one` as work that `parent` has started.
pub fn started_by(one: Value, parent: &Value) -> Value {
    let parent = json!({"kind": parent["kind"], "id": parent["id"], "title": parent["title"]});
    with(one, json!({"parent": parent}))
}

pub fn ask(id: &str, closed_at: Millis) -> Value {
    json!({"askId": id, "question": format!("Which {id}?"), "outcome": "answered", "answer": "This one",
        "closedAtMs": closed_at})
}

pub fn said(id: &str, at: Millis) -> Value {
    json!({"kind": "status", "id": id, "atMs": at, "text": format!("I did {id}")})
}

/// A newest page of the work with the lists of what runs and is paused. The numbers are those of the lists.
pub fn newest(work: &[Value], cursor: Option<&str>, running: &[Value], paused: &[Value]) -> Value {
    let count = |rows: &[Value]| {
        let mut counts = json!({});
        for row in rows {
            let Some(kind) = row["kind"].as_str() else {
                continue;
            };
            counts[kind] = (counts[kind].as_u64().unwrap_or(0) + 1).into();
        }
        counts
    };
    json!({"work": work, "workCursor": cursor, "running": running, "paused": paused, "workCounts": count(work),
        "runningCounts": count(running), "pausedCounts": count(paused), "closedAsks": [], "timeline": {"events": []}})
}

/// A later page of the work. It has no numbers.
pub fn later(work: &[Value], cursor: Option<&str>) -> Value {
    json!({"work": work, "workCursor": cursor, "closedAsks": [], "timeline": {"events": []}})
}

pub fn mason(id: &str) -> WorkKey {
    key(WorkKind::Mason, id)
}

pub fn key(kind: WorkKind, id: &str) -> WorkKey {
    WorkKey {
        kind,
        id: id.into(),
    }
}

/// One Fonso's history on a phone, and what the phone knows about its computer.
pub struct Phone {
    pub details: Details,
    pub habits: Habits,
}

impl Phone {
    pub fn new() -> Self {
        Self {
            details: Details::new("ag_fay".into()),
            habits: Habits::default(),
        }
    }

    /// A phone that has read this newest page.
    pub fn with(answer: &Value) -> Self {
        let mut phone = Self::new();
        phone.reads(answer);
        phone
    }

    pub fn asks_newest(&mut self) -> Request {
        self.details.newest(&self.habits).expect("a request")
    }

    pub fn asks_older(&mut self, tab: Tab) -> Request {
        self.details.older(tab, &self.habits).expect("a request")
    }

    pub fn is_answered(&mut self, request: &Request, answer: &Value) -> bool {
        (self.details)
            .answered(request.id, answer.to_string().as_bytes(), &mut self.habits)
            .expect("an answer")
    }

    pub fn reads(&mut self, answer: &Value) {
        let request = self.asks_newest();
        assert!(self.is_answered(&request, answer));
    }

    pub fn reads_older(&mut self, tab: Tab, answer: &Value) {
        let request = self.asks_older(tab);
        assert!(self.is_answered(&request, answer));
    }

    /// The ids of the three lists of the work.
    pub fn ids(&self) -> [String; 3] {
        let page = self.details.work();
        [ids(&page.running), ids(&page.paused), ids(&page.others)]
    }

    pub fn others(&self) -> String {
        ids(&self.details.work().others)
    }

    /// The row of a work, wherever it stands.
    pub fn row(&self, id: &str) -> WorkRow {
        let page = self.details.work();
        let mut all = (page.running.into_iter())
            .chain(page.paused)
            .chain(page.others);
        all.find(|row| *row.key.id == *id).expect("the row")
    }

    pub fn doing(&self, id: &str) -> Doing {
        self.row(id).doing
    }
}

/// The ids of rows, each with a dot in front for every step that it's moved in.
pub fn ids(rows: &[WorkRow]) -> String {
    let one = |row: &WorkRow| format!("{}{}", ".".repeat(row.below.into()), row.key.id);
    rows.iter().map(one).collect::<Vec<_>>().join(" ")
}

pub fn params(request: &Request) -> Value {
    serde_json::from_str(&request.params).expect("JSON")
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
