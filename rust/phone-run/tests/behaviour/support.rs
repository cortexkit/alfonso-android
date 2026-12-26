//! Runs as a computer sends them, and a phone that shows one.

use std::sync::Arc;

use phone_run::{Card, Event, Millis, Number, Order, Page, Run, Shown, Stands};
pub use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub const SECOND: Millis = 1_000;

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

pub fn step(id: &str, state: &str, parents: &[&str]) -> Value {
    json!({"id": id, "kind": "seat", "label": format!("Step {id}"), "state": state, "session": null, "parents": parents})
}

pub fn graph(version: &str, state: &str, nodes: &[Value]) -> Value {
    json!({"id": "ct_1", "kind": "consult", "title": "Is it safe?", "state": state, "version": version, "nodes": nodes})
}

/// A run that is too large for a notice, by a member that nobody knows.
pub fn large(version: &str, bytes: usize) -> Value {
    let nodes = [step("a", "running", &[])];
    let graph = graph(version, "running", &nodes);
    let missing = bytes - graph.to_string().len() - r#","filler":"""#.len();
    with(graph, json!({"filler": "x".repeat(missing)}))
}

pub fn digest(answer: &Value) -> String {
    let sum = Sha256::digest(answer.to_string());
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn snapshot(answer: &Value) -> Value {
    json!({"frame": "snapshot", "digest": digest(answer), "body": answer})
}

pub fn hint(answer: &Value) -> Value {
    json!({"frame": "hint", "digest": digest(answer)})
}

/// The page of one run on a phone, and its clock.
pub struct Phone {
    pub run: Run,
    pub now: Millis,
}

impl Phone {
    /// The page is in front, and there is a session. The watch was just ordered.
    pub fn opens() -> (Self, Number) {
        let mut phone = Self {
            run: Run::new("ct_1"),
            now: 1_000,
        };
        assert_eq!(phone.does(Event::SessionUp), []);
        let watch = watch(&phone.does(Event::InFront(true)));
        (phone, watch)
    }

    /// A page that shows this run, brought by the watch.
    pub fn shows(answer: &Value) -> (Self, Number) {
        let (mut phone, watch) = Self::opens();
        assert_eq!(phone.is_told(watch, &snapshot(answer)), []);
        (phone, watch)
    }

    /// The page of a computer without a watch, and the first question.
    pub fn without_a_watch() -> (Self, Number) {
        let (mut phone, watch) = Self::opens();
        let ended = Event::WatchEnded {
            number: watch,
            end: phone_run::WatchEnd::NotAllowed,
            code: None,
        };
        let call = ask(&phone.does(ended));
        (phone, call)
    }

    pub fn does(&mut self, event: Event) -> Vec<Order> {
        self.run.handle(event, self.now)
    }

    pub fn is_told(&mut self, number: Number, notice: &Value) -> Vec<Order> {
        let body = notice.to_string().into_bytes();
        self.does(Event::Notice { number, body })
    }

    pub fn is_answered(&mut self, number: Number, answer: &Value) -> Vec<Order> {
        let body = answer.to_string().into_bytes();
        self.does(Event::Answered { number, body })
    }

    /// The time goes on, and the phone is woken whenever it wants to be. Gives each order with its moment.
    pub fn waits(&mut self, time: Millis) -> Vec<(Millis, Order)> {
        let end = self.now + time;
        let mut orders = Vec::new();
        while let Some(at) = self.run.wake_at().filter(|at| *at <= end) {
            assert!(at > self.now, "it wants to be woken without an end");
            self.now = at;
            let new = self.does(Event::Tick);
            orders.extend(new.into_iter().map(|order| (at, order)));
        }
        self.now = end;
        orders
    }

    pub fn page(&self) -> Page {
        self.run.page()
    }

    pub fn stands(&self) -> Stands {
        self.page().stands
    }

    pub fn shown(&self) -> Arc<Shown> {
        self.page().shown.expect("a run")
    }

    pub fn card(&self, id: &str) -> Card {
        let shown = self.shown();
        let at = shown.picture.card(id).expect("the card");
        shown.picture.cards[at as usize].clone()
    }
}

/// The number of the watch, which is the only order.
pub fn watch(orders: &[Order]) -> Number {
    match orders {
        [
            Order::Watch {
                number,
                operation,
                params,
            },
        ] => {
            assert_eq!(
                (*operation, &**params),
                ("work.graph_watch", r#"{"id":"ct_1"}"#)
            );
            *number
        }
        other => panic!("not a watch alone: {other:?}"),
    }
}

/// The number of the question, which is the only order.
pub fn ask(orders: &[Order]) -> Number {
    match orders {
        [
            Order::Ask {
                number,
                operation,
                params,
                ..
            },
        ] => {
            assert_eq!((*operation, &**params), ("work.graph", r#"{"id":"ct_1"}"#));
            *number
        }
        other => panic!("not a question alone: {other:?}"),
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
