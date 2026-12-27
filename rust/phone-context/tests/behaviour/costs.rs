//! What an answer costs. A count says the same on every computer; a time doesn't.

use std::time::{Duration, Instant};

use phone_context::{Batch, Change, Contexts, Event, Now, Number, Older, Order, Rows};

use crate::support::*;

fn thousand() -> Vec<Value> {
    // As large as a real one.
    let more = |nth: i64| {
        json!({"cursor": format!("c{nth}"), "run_id": format!("run_{nth}"), "provider": "anthropic", "model": "claude-opus-5-5",
            "finish": "toolUse", "started_at_ms": nth, "finished_at_ms": nth + 9, "message_id": format!("msg_{nth}"),
            "account_ref": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "cache_ttl_ms": 300_000,
            "tools_digest": "tools-v1", "system_digest": "system-v1", "reasoning": 5})
    };
    let one = |nth: i64| with(step(&format!("step-{nth}"), nth * 1_000), more(nth));
    (0..1_000).map(one).collect()
}

/// A tab that waits for the first page of the feed.
fn waiting() -> Phone {
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&[], false));
    phone
}

#[test]
fn one_new_step_is_one_change_however_long_the_list_is() {
    let mut phone = waiting();
    phone.answers(FEED, &page(&thousand(), None, "c1000"));
    assert_eq!(phone.screen.rows.len(), 1_000);
    phone.notice(FEED_WATCH, &json!({"through": "c1001"}));
    let number = phone.number(FEED);
    let before = phone.contexts.work();
    let body = page(&[step("new", 9_000_000)], None, "c1001").to_string();
    let result = Ok(body.into_bytes());
    phone
        .contexts
        .handle(phone.now, Event::Answer { number, result });
    let batch = phone.contexts.take().expect("a new step");
    let Rows::Changes(changes) = batch.steps else {
        panic!("a whole list");
    };
    assert!(matches!(&changes[..], [Change::Put { after: None, .. }]));
    assert_eq!(phone.contexts.work() - before, 2);
}

#[test]
fn a_reading_that_changes_nothing_changes_nothing() {
    let mut phone = Phone::with(&[step("a", 1), step("b", 2)]);
    phone.makes(step("c", 3), "c2");
    phone.waits(5 * SECOND);
    let revision = phone.screen.revision;
    let same = json!({"result": {"state": "unchanged", "version": "v1"}});
    phone.answers(SECTION, &same);
    phone.makes(step("c", 3), "c3");
    assert_eq!(phone.screen.revision, revision);
}

/// `cargo test --release -p phone-context -- --ignored --nocapture how_long`
#[test]
#[ignore = "prints times"]
fn how_long_a_thousand_steps_and_one_more_take() {
    let body = page(&thousand(), None, "c1000").to_string();
    let more = page(&[step("new", 9_000_000)], None, "c1001").to_string();
    let took = |contexts: &mut Contexts, now: Now, number, body: &str| {
        let result = Ok(body.as_bytes().to_vec());
        let start = Instant::now();
        let out = contexts.handle(now, Event::Answer { number, result });
        let batch = contexts.take();
        let took = start.elapsed();
        assert!(batch.is_some());
        assert!(
            out.orders
                .iter()
                .all(|order| !matches!(order, Order::Forget(_)))
        );
        took
    };
    let (mut first, mut second) = (Vec::new(), Vec::new());
    for _ in 0..200 {
        let mut phone = waiting();
        let number = phone.number(FEED);
        first.push(took(&mut phone.contexts, phone.now, number, &body));
        // The answer went past the phone of the test, which only knows what it has taken in itself.
        phone.open.remove(&number);
        phone.notice(FEED_WATCH, &json!({"through": "c1001"}));
        let number = phone.number(FEED);
        second.push(took(&mut phone.contexts, phone.now, number, &more));
    }
    first.sort();
    second.sort();
    println!(
        "{} bytes with 1,000 steps to the page: half of them in {:?}, 95 of 100 in {:?}",
        body.len(),
        first[100],
        first[190]
    );
    println!(
        "one more step: half of them in {:?}, 95 of 100 in {:?}",
        second[100], second[190]
    );
}

/// A tab in front of a chat with very many steps, of which the newest 200 are read. The page of the test would take longer to
/// follow each change than all that is measured.
struct Long {
    contexts: Contexts,
    now: Now,
    open: Vec<(Number, &'static str, Value)>,
    watch: Option<Number>,
    /// The number of the oldest step that is here.
    oldest: i64,
}

impl Long {
    fn new() -> Self {
        let mut long = Self {
            contexts: Contexts::new(),
            now: Now {
                steady: 0,
                real: 1_700_000_000_000,
            },
            open: Vec::new(),
            watch: None,
            oldest: 1_000_000,
        };
        long.happens(Event::Session {
            steps_summary: false,
            computer: COMPUTER,
            session: Some(1),
        });
        long.happens(Event::Open {
            fonso: "ag_fay".into(),
            at: Some(at("pi", "s1")),
        });
        let number = long.finds(FEED_WATCH);
        long.watch = Some(number);
        long.happens(Event::WatchStands(number));
        let newest = long.older(200);
        long.answers(HISTORY, newest);
        long.answers(FEED, page(&[], None, "c1").to_string());
        long.answers(RUNNER, runner("runs").to_string());
        long
    }

    fn happens(&mut self, event: Event) -> Option<Batch> {
        let out = self.contexts.handle(self.now, event);
        for order in out.orders {
            if let Order::Ask { number, call, .. } | Order::Watch { number, call, .. } = order {
                let params = serde_json::from_str(&call.params).expect("JSON");
                self.open.push((number, call.operation, params));
            }
        }
        self.contexts.take()
    }

    fn finds(&mut self, operation: &str) -> Number {
        let index = self.open.iter().position(|(_, open, _)| *open == operation);
        let index = index.unwrap_or_else(|| panic!("{operation} isn't open: {:?}", self.open));
        self.open.remove(index).0
    }

    /// Answers, and says how long it took until the screen has its changes.
    fn answers(&mut self, operation: &str, body: String) -> (Duration, Option<Batch>) {
        let number = self.finds(operation);
        let result = Ok(body.into_bytes());
        let start = Instant::now();
        let batch = self.happens(Event::Answer { number, result });
        (start.elapsed(), batch)
    }

    /// The next page before what is here, as large as a real one. Each hundredth step has lost its cache to a rebuilt history.
    fn older(&mut self, count: i64) -> String {
        let steps: Vec<Value> = (self.oldest - count..self.oldest)
            .map(|nth| {
                let id = format!("01a2a8fa-f80a-74fe-ad8a-{nth:012}");
                let step = match nth % 100 {
                    0 => rebuilt(&id, nth * 1_000, nth as u64),
                    _ => step(&id, nth * 1_000),
                };
                let more = json!({"cursor": nth, "harness": null, "session": null, "source": null, "finish": "completed",
                    "run_id": "run-example", "provider": "anthropic", "model": "claude-opus-5-5", "reasoning": 5});
                with(step, more)
            })
            .collect();
        self.oldest -= count;
        older(&steps, true).to_string()
    }

    /// One page more, with the reasons that it leads to.
    fn goes_back(&mut self) -> (Duration, Duration) {
        let body = self.older(500);
        let batch = self.happens(Event::NearTheEnd("ag_fay".into()));
        assert_eq!(batch.expect("the foot").facts.older, Older::Loading);
        let (page, batch) = self.answers(HISTORY, body);
        let Rows::Changes(changes) = batch.expect("a page").steps else {
            panic!("a whole list");
        };
        assert_eq!(changes.len(), 500);
        let index = self.open.iter().position(|(_, open, _)| *open == WHY);
        let views = self.open[index.expect("the reasons")].2["views"].clone();
        let decisions: Vec<Value> = (views.as_array().expect("a list").iter())
            .map(|view| json!({"view_version": view, "cause": "execute", "status": "applied"}))
            .collect();
        let body = json!({"result": {"state": "ready", "decisions": decisions}}).to_string();
        (page, self.answers(WHY, body).0)
    }

    fn with(count: usize) -> Self {
        let mut long = Self::new();
        for _ in 0..(count - 200).div_ceil(500) {
            long.goes_back();
        }
        long
    }

    fn makes_a_step(&mut self, nth: i64) -> Duration {
        let event = Event::Notice {
            number: self.watch.expect("a watch"),
            body: json!({"through": format!("c{nth}")})
                .to_string()
                .into_bytes(),
        };
        self.happens(event);
        let step = step(&format!("new {nth}"), 2_000_000_000 + nth);
        let body = page(&[step], None, &format!("c{nth}")).to_string();
        let (took, batch) = self.answers(FEED, body);
        assert!(
            matches!(batch.expect("a step").steps, Rows::Changes(changes) if changes.len() == 1)
        );
        took
    }
}

#[test]
fn a_page_and_a_step_cost_the_same_however_long_the_list_is() {
    let mut costs = Vec::new();
    for count in [200, 5_000] {
        let mut long = Long::with(count);
        let before = long.contexts.work();
        let body = long.older(500);
        long.happens(Event::NearTheEnd("ag_fay".into()));
        long.answers(HISTORY, body);
        let page = long.contexts.work() - before;
        long.makes_a_step(2);
        costs.push((page, long.contexts.work() - before - page));
    }
    assert_eq!(costs, [(1_000, 2), (1_000, 2)]);
}

#[test]
fn going_back_ends_at_a_hundred_thousand_and_new_steps_still_come() {
    let mut long = Long::new();
    let line = |nth: i64| {
        format!(
            r#"{{"step_ref":"old {nth}","occurred_at_ms":{},"verdict":"stable"}}"#,
            900_000_000 + nth
        )
    };
    let rows: Vec<String> = (0..99_300).map(line).collect();
    let notice = json!({"through": "c2"}).to_string().into_bytes();
    let number = long.watch.expect("a watch");
    long.happens(Event::Notice {
        number,
        body: notice,
    });
    let body = format!(
        r#"{{"rows":[{}],"next":null,"through":"c2"}}"#,
        rows.join(",")
    );
    let facts = long.answers(FEED, body).1.expect("very many").facts;
    assert_eq!((facts.cache.steps, facts.older), (99_500, Older::Exist));
    // One page has room.
    let page = long.older(500);
    long.happens(Event::NearTheEnd("ag_fay".into()));
    let facts = long.answers(HISTORY, page).1.expect("a page").facts;
    assert_eq!((facts.cache.steps, facts.older), (100_000, Older::NotShown));
    let nothing = long.happens(Event::NearTheEnd("ag_fay".into()));
    assert!(nothing.is_none() && !long.open.iter().any(|(_, open, _)| *open == HISTORY));
    long.makes_a_step(3);
    let all = long
        .happens(Event::Lost("ag_fay".into()))
        .expect("all of it");
    assert_eq!(all.facts.cache.steps, 100_001);
}

/// `cargo test --release -p phone-context -- --ignored --nocapture how_long`
#[test]
#[ignore = "prints times"]
fn how_long_a_page_and_a_step_take_with_76_000_steps() {
    let few: Vec<_> = (0..40).map(|_| Long::new().goes_back().0).collect();
    let mut long = Long::with(76_000);
    let bytes = {
        let bytes = long.older(500).len();
        long.oldest += 500;
        bytes
    };
    let print = |what: &str, mut all: Vec<Duration>| {
        all.sort();
        let (half, most) = (all[all.len() / 2], all[all.len() * 95 / 100]);
        println!(
            "{what}: half of them in {half:?}, 95 of 100 in {most:?}, all in {:?}",
            all[all.len() - 1]
        );
    };
    print(
        "one new step",
        (2..202).map(|nth| long.makes_a_step(nth)).collect(),
    );
    let pages: Vec<_> = (0..40).map(|_| long.goes_back()).collect();
    print(
        &format!("a page of 500 steps, {bytes} bytes, on top of 200"),
        few,
    );
    print(
        "the same on top of 76,000",
        pages.iter().map(|page| page.0).collect(),
    );
    print(
        "the reasons for five steps",
        pages.iter().map(|page| page.1).collect(),
    );
    let start = Instant::now();
    long.happens(Event::Left);
    println!("leaving: {:?}", start.elapsed());
}

/// What the process has in memory now, and the most that it had, in MB. Only Linux says it.
fn memory() -> [f64; 2] {
    let status = std::fs::read_to_string("/proc/self/status").expect("Linux");
    ["VmRSS:", "VmHWM:"].map(|name| {
        let line = status.lines().find_map(|line| line.strip_prefix(name));
        let number = line.and_then(|line| line.split_whitespace().next());
        number
            .and_then(|number| number.parse::<f64>().ok())
            .expect("a number")
            / 1_024.0
    })
}

/// Alone in its process: `cargo test --release -p phone-context -- --ignored --nocapture how_much_memory`
#[test]
#[ignore = "prints how much memory is used"]
fn how_much_memory_many_steps_need() {
    let mut long = Long::with(200);
    let [before, _] = memory();
    let mut count = 200;
    for goal in [1_000, 76_000, 100_000] {
        while count + 500 <= goal {
            long.goes_back();
            count += 500;
        }
        let [now, most] = memory();
        println!(
            "{count} steps: {:.1} MB, {:.1} MB for a moment",
            now - before,
            most - before
        );
    }
    let all = long.happens(Event::Lost("ag_fay".into()));
    println!(
        "with all rows for the screen: {:.1} MB",
        memory()[0] - before
    );
    drop(all);
    long.happens(Event::Left);
    println!("after leaving: {:.1} MB", memory()[0] - before);
}
