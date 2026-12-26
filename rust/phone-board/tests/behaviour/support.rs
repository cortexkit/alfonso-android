//! Boards as a computer sends them, and the page that comes out.

use std::sync::Arc;

use phone_board::{
    Board, FonsoId, Item, Lane, Millis, Page, Parked, QuestionId, Reading, read_board,
};
pub use serde_json::{Value, json};

/// The moment at which most tests look at a board.
pub const NOW: Millis = 1_700_000_000_000;
pub const MINUTE: Millis = 60_000;
pub const HOUR: Millis = 60 * MINUTE;
pub const DAY: Millis = 24 * HOUR;

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

pub fn item(id: &str, state: &str) -> Value {
    json!({"id": id, "text": format!("about {id}"), "state": state})
}

/// An item that waits. `wait` has everything but its beginning, which was an hour ago.
pub fn waits(id: &str, wait: Value) -> Value {
    let wait = with(
        json!({"since_ms": NOW - HOUR, "ref_state": "pending"}),
        wait,
    );
    with(item(id, "blocked"), json!({"wait": wait}))
}

pub fn for_you(id: &str) -> Value {
    waits(id, json!({"on": "user", "ref": "ask:ask_1"}))
}

/// Waits for another Fonso's item, and has its time from there.
pub fn due_by_wait(id: &str, at: Millis) -> Value {
    let item = waits(id, json!({"on": "Bo", "ref": "item:ag_bo/it_1"}));
    with(item, json!({"eta_ms": at, "eta_source": "wait"}))
}

pub fn lane(id: &str, changed_at: Millis, items: &[Value]) -> Value {
    json!({"id": id, "title": format!("Lane {id}"), "status": "Going on", "updated_at_ms": changed_at, "items": items})
}

pub fn answer(lanes: &[Value]) -> Value {
    json!({"agentId": "ag_owner", "version": "bv2-1", "laneBlocks": lanes})
}

pub fn held(answer: &Value) -> Board {
    match read_board(answer.to_string().as_bytes()).expect("a board") {
        Reading::Board(board) => board,
        other => panic!("not a whole board: {other:?}"),
    }
}

pub fn nobody(_: &FonsoId) -> Option<Arc<str>> {
    None
}

pub fn not_parked(_: &QuestionId) -> Option<Parked> {
    None
}

pub fn page_at(now: Millis, lanes: &[Value]) -> Page {
    held(&answer(lanes)).page(now, nobody, not_parked)
}

/// The lane of a board that has only this one, whether it rests or not.
pub fn lane_at(now: Millis, one: Value) -> Lane {
    let page = page_at(now, &[one]);
    let later = page.later.into_iter().map(|later| later.lane);
    page.lanes.into_iter().chain(later).next().expect("a lane")
}

/// The row of a single item.
pub fn row_at(now: Millis, one: Value) -> Item {
    lane_at(now, lane("a", NOW, &[one])).items[0].clone()
}

pub fn row(one: Value) -> Item {
    row_at(NOW, one)
}

pub fn ids(lanes: &[Lane]) -> Vec<&str> {
    lanes.iter().map(|lane| &*lane.id).collect()
}

pub fn later_ids(page: &Page) -> Vec<&str> {
    page.later.iter().map(|later| &*later.lane.id).collect()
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
