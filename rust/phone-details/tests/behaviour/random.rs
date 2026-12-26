//! A long history that goes on while a phone reads it in pages. Whatever happens in between, and in whatever order the
//! answers come, no row is there twice, none is missing without a sign, and nothing looks better known than it is.

use std::collections::{BTreeMap, HashMap, HashSet};

use phone_details::{Details, Doing, First, Habits, Next, Older, Request, Tab, WorkKind, WorkRow};

use crate::support::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Queued,
    Runs,
    Paused,
    Ended,
}

#[derive(Clone)]
struct Work {
    kind: &'static str,
    id: String,
    /// The computer orders by this. It's the beginning, or for work that hasn't begun the moment it was given away.
    place: i64,
    began: Option<i64>,
    ended: Option<i64>,
    state: State,
    parent: Option<(&'static str, String)>,
}

/// A computer with the history of one Fonso.
struct Computer {
    works: Vec<Work>,
    /// All that there ever was.
    given: HashSet<(&'static str, String)>,
    asks: Vec<i64>,
    events: Vec<i64>,
    now: i64,
    /// Cursors from before an update aren't known any more.
    version: u64,
    knows_omit: bool,
}

const KINDS: [&str; 3] = ["mason", "sidekick", "spec_campaign"];

impl Computer {
    fn new(random: &mut Random) -> Self {
        let mut computer = Self {
            works: Vec::new(),
            given: HashSet::new(),
            asks: Vec::new(),
            events: Vec::new(),
            now: 1_000,
            version: 0,
            knows_omit: random.once_in(2),
        };
        for _ in 0..200 {
            computer.gives_work_away(random);
        }
        for _ in 0..300 {
            computer.goes_on(random);
        }
        computer
    }

    fn gives_work_away(&mut self, random: &mut Random) {
        self.now += random.below(3) as i64;
        let queued = random.once_in(5);
        let parent = random.once_in(3) && !self.works.is_empty();
        let parent = parent
            .then(|| random.one_of(&self.works))
            .map(|one| (one.kind, one.id.clone()));
        let kind = *random.one_of(&KINDS);
        // Now and then two of different kinds have the same id.
        let before = format!("w{}", self.given.len().saturating_sub(1));
        let mut id = format!("w{}", self.given.len());
        if random.once_in(9) && !self.given.contains(&(kind, before.clone())) {
            id = before;
        }
        self.given.insert((kind, id.clone()));
        self.works.push(Work {
            kind,
            id,
            place: self.now,
            began: (!queued).then_some(self.now),
            ended: None,
            state: if queued { State::Queued } else { State::Runs },
            parent,
        });
    }

    /// Something happens on it.
    fn goes_on(&mut self, random: &mut Random) {
        self.now += random.below(3) as i64;
        let now = self.now;
        match random.below(12) {
            0..=2 => self.gives_work_away(random),
            3 => self.asks.push(now),
            4 => self.events.push(now),
            5 if !self.works.is_empty() => {
                let gone = random.below(self.works.len());
                self.works.remove(gone);
            }
            6 if random.once_in(5) => self.version += 1,
            _ if !self.works.is_empty() => {
                let index = random.below(self.works.len());
                let work = &mut self.works[index];
                match work.state {
                    State::Queued => {
                        // It begins, and moves to the top with that.
                        (work.state, work.began, work.place) = (State::Runs, Some(now), now);
                    }
                    State::Runs if random.once_in(4) => work.state = State::Paused,
                    State::Runs => (work.state, work.ended) = (State::Ended, Some(now)),
                    State::Paused => work.state = State::Runs,
                    State::Ended if random.once_in(8) => {
                        (work.state, work.began, work.place, work.ended) =
                            (State::Runs, Some(now), now, None);
                    }
                    State::Ended => {}
                }
            }
            _ => {}
        }
    }

    /// The work of the wanted kinds, the one that began last first.
    fn ordered(&self, kind: Option<&str>) -> Vec<&Work> {
        let mut works: Vec<&Work> = (self.works.iter())
            .filter(|one| kind.is_none_or(|kind| kind == one.kind))
            .collect();
        works.sort_by(|a, b| (b.place, b.kind, &b.id).cmp(&(a.place, a.kind, &a.id)));
        works
    }

    fn row(&self, work: &Work, omit: bool) -> Value {
        let status = match work.state {
            State::Queued => "pending",
            State::Runs => "running",
            State::Paused => "paused",
            State::Ended => "done",
        };
        let parent = (work.parent.as_ref()).filter(|(kind, id)| {
            self.works
                .iter()
                .any(|one| one.kind == *kind && one.id == *id)
        });
        json!({"kind": work.kind, "id": work.id, "title": format!("{} {}", work.kind, work.id), "status": status,
            "startedAtMs": work.began, "endedAtMs": work.ended, "prompt": (!omit).then(|| format!("Do {}.", work.id)),
            "parent": parent.map(|(kind, id)| json!({"kind": kind, "id": id, "title": format!("{kind} {id}")}))})
    }

    fn answers(&self, request: &Request) -> Result<Value, &'static str> {
        let asked = params(request);
        if request.operation == "work.row" {
            let one = self.works.iter().find(|one| one.id == asked["id"]);
            return one.map(|one| self.row(one, false)).ok_or("not_found");
        }
        let omit = asked.get("omit").is_some();
        if omit && !self.knows_omit {
            return Err("invalid_request");
        }
        let limit = asked["limit"].as_u64().expect("a limit") as usize;
        let kind = asked
            .get("kinds")
            .map(|kinds| kinds[0].as_str().expect("a kind"));
        // What is asked for with a cursor begins below the row that it names.
        let below = |name: &str| -> Result<Option<Value>, &'static str> {
            let Some(cursor) = asked.get(name) else {
                return Ok(None);
            };
            let cursor: Value =
                serde_json::from_str(cursor.as_str().expect("a text")).expect("as it was given");
            if cursor["version"] != self.version || cursor["kind"] != json!(kind) {
                return Err("invalid_request");
            }
            Ok(Some(cursor["last"].clone()))
        };
        let cursor =
            |last: Value| json!({"version": self.version, "kind": kind, "last": last}).to_string();

        let all = self.ordered(kind);
        let at = |one: &Work| (one.place, one.kind.to_owned(), one.id.clone());
        let is_first = asked.get("workCursor").is_none();
        let left: Vec<&Work> = match below("workCursor")? {
            Some(last) => {
                let last: (i64, String, String) = serde_json::from_value(last).expect("a place");
                all.iter().copied().filter(|one| at(one) < last).collect()
            }
            None => all.clone(),
        };
        let page = &left[..limit.min(left.len())];
        let numbers = |name: &str| -> Result<(Vec<i64>, Option<String>), &'static str> {
            let list = if name == "asksCursor" {
                &self.asks
            } else {
                &self.events
            };
            let last = below(name)?.map_or(i64::MAX, |last| last.as_i64().expect("a number"));
            // Two at the same moment differ by their index.
            let mut left: Vec<i64> = (list.iter().enumerate())
                .map(|(index, at)| at * 10_000 + index as i64)
                .collect();
            left.retain(|one| *one < last);
            left.reverse();
            let more = left.len() > limit;
            left.truncate(limit);
            Ok((left.clone(), more.then(|| cursor(json!(left[limit - 1])))))
        };
        let (asks, asks_cursor) = numbers("asksCursor")?;
        let (events, next) = numbers("timelineCursor")?;
        let listed = |state: State| -> Vec<&Work> {
            all.iter()
                .copied()
                .filter(|one| one.state == state)
                .collect()
        };
        let (running, paused) = (listed(State::Runs), listed(State::Paused));
        let rows = |works: &[&Work]| -> Vec<Value> {
            works.iter().map(|one| self.row(one, omit)).collect()
        };
        let mut answer = json!({
            "work": rows(page),
            "workCursor": (left.len() > limit).then(|| cursor(json!(at(page[limit - 1])))),
            "closedAsks": asks.iter().map(|one| ask(&one.to_string(), one / 10_000)).collect::<Vec<_>>(),
            "asksCursor": asks_cursor,
            "timeline": {"events": events.iter().map(|one| said(&one.to_string(), one / 10_000)).collect::<Vec<_>>(), "nextCursor": next},
        });
        let mut sent: HashSet<(&str, &str)> = page.iter().map(|one| (one.kind, &*one.id)).collect();
        let mut children: Vec<&Work> = page.to_vec();
        if is_first {
            let count = |state: Option<State>| {
                let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
                for one in self
                    .works
                    .iter()
                    .filter(|one| state.is_none_or(|state| state == one.state))
                {
                    *counts.entry(one.kind).or_default() += 1;
                }
                counts
            };
            answer = with(
                answer,
                json!({
                    "running": rows(&running[..running.len().min(50)]), "paused": rows(&paused[..paused.len().min(50)]),
                    "workCounts": count(None), "runningCounts": count(Some(State::Runs)), "pausedCounts": count(Some(State::Paused)),
                }),
            );
            if running.len() > 50 {
                answer["runningTruncated"] = true.into();
            }
            if paused.len() > 50 {
                answer["pausedTruncated"] = true.into();
            }
            for one in running.iter().take(50).chain(paused.iter().take(50)) {
                sent.insert((one.kind, &one.id));
                children.push(one);
            }
        }
        let mut parents = Vec::new();
        while let Some(child) = children.pop() {
            let Some((kind, id)) = &child.parent else {
                continue;
            };
            let parent = self
                .works
                .iter()
                .find(|one| one.kind == *kind && one.id == *id);
            if let Some(parent) = parent.filter(|_| sent.insert((kind, id))) {
                parents.push(self.row(parent, omit));
                children.push(parent);
            }
        }
        answer["parents"] = parents.into();
        Ok(answer)
    }

    fn find(&self, row: &WorkRow) -> Option<&Work> {
        self.works
            .iter()
            .find(|one| word(&row.key.kind) == one.kind && one.id == *row.key.id)
    }
}

fn word(kind: &WorkKind) -> &str {
    match kind {
        WorkKind::Mason => "mason",
        WorkKind::Sidekick => "sidekick",
        WorkKind::Consult => "consult",
        WorkKind::Campaign => "spec_campaign",
        WorkKind::Other(word) => word,
    }
}

/// What holds at every moment.
fn check(details: &Details) {
    let page = details.work();
    let mut seen = HashSet::new();
    for row in page.running.iter().chain(&page.paused).chain(&page.others) {
        assert!(seen.insert(row.key.clone()), "{:?} is there twice", row.key);
        assert!(row.below <= 2);
        assert!(details.card(&row.key).is_some());
    }
    assert!(page.running.iter().all(|row| row.doing == Doing::Running));
    assert!(
        page.paused
            .iter()
            .all(|row| matches!(row.doing, Doing::Paused { .. }))
    );
    let is_cut = page
        .running_count
        .is_some_and(|count| count as usize > page.running.len());
    if !is_cut && page.chosen.is_none() {
        assert!(page.others.iter().all(|row| row.doing != Doing::Running));
    }
    let days: Vec<i64> = page.others.iter().filter_map(|row| row.day).collect();
    assert!(days.is_sorted_by(|a, b| a >= b), "{days:?}");
    let asks: Vec<i64> = details
        .asks()
        .closed
        .iter()
        .map(|one| one.id.as_str().parse().expect("a number"))
        .collect();
    assert!(asks.is_sorted_by(|a, b| a > b), "{asks:?}");
    let events: Vec<i64> = details
        .timeline()
        .events
        .iter()
        .map(|one| one.id.parse().expect("a number"))
        .collect();
    assert!(events.is_sorted_by(|a, b| a > b), "{events:?}");
}

/// A few in every run. `PHONE_DETAILS_CASES=1000` with `--release` tries more after a change of the rules.
fn histories() -> u64 {
    let more = std::env::var("PHONE_DETAILS_CASES").ok();
    more.map_or(15, |more| more.parse().expect("a number"))
}

/// Sends a request and all that comes of its refusal, each answered at once.
fn run(phone: &mut Phone, computer: &Computer, request: Request) -> bool {
    let mut request = request;
    loop {
        match computer.answers(&request) {
            Ok(answer) => {
                let answer = answer.to_string();
                let read =
                    (phone.details).answered(request.id, answer.as_bytes(), &mut phone.habits);
                // The computer has work of another kind with the same id, and gives that one.
                return read.unwrap_or(false);
            }
            Err(code) => match phone.details.refused(request.id, code, &phone.habits) {
                Next::Ask(next) => request = next,
                Next::Nothing | Next::NotRead => return false,
            },
        }
    }
}

/// What a reading must have brought when it was answered at once: `newest_at` is the moment of the last newest page.
fn check_whole(phone: &Phone, computer: &Computer, newest_at: i64) {
    let page = phone.details.work();
    let chosen = page.chosen.as_ref().map(word);
    let shown: HashMap<(&str, &str), &WorkRow> =
        (page.running.iter().chain(&page.paused).chain(&page.others))
            .map(|row| ((word(&row.key.kind), &*row.key.id), row))
            .collect();
    // How far down the list goes. Work that is drawn only because it has started something doesn't count.
    let lowest = match page.older {
        Older::Nothing => i64::MIN,
        _ => {
            let listed = page.others.iter().filter(|row| row.doing != Doing::Unknown);
            let places = listed.filter_map(|row| Some((row, computer.find(row)?)));
            let mut lowest = i64::MAX;
            for (row, work) in places {
                // The tree's day is that of its newest work, so only a row that stands alone says where the list is.
                if row.day == Some(work.place) {
                    lowest = lowest.min(work.place);
                }
            }
            lowest
        }
    };
    for work in computer.ordered(chosen) {
        if work.place > lowest && work.place < newest_at {
            assert!(
                shown.contains_key(&(work.kind, &*work.id)),
                "{} {} is missing",
                work.kind,
                work.id
            );
        }
    }
    // Only for the chosen kind does the computer say what runs again. Work of another kind is there because it has started
    // some of the rows.
    for ((kind, id), row) in &shown {
        let work = computer
            .works
            .iter()
            .find(|one| (one.kind, &*one.id) == (*kind, *id));
        let is_chosen = chosen.is_none_or(|chosen| chosen == *kind);
        if let (Some(work), Doing::Ended(_), true) = (work, &row.doing, is_chosen) {
            assert!(
                work.state == State::Ended || work.place >= newest_at,
                "{kind} {id} hasn't ended"
            );
        }
    }
}

/// The numbers and lists on top are those of the newest page, all together.
fn check_top(phone: &Phone, answer: &Value) {
    let page = phone.details.work();
    let sum = |name: &str| {
        answer[name]
            .as_object()
            .expect("numbers")
            .values()
            .map(|one| one.as_u64().expect("a number"))
            .sum::<u64>()
    };
    assert_eq!(page.runs.map(u64::from), Some(sum("runningCounts")));
    let ids = |rows: &[WorkRow]| -> HashSet<(String, String)> {
        rows.iter()
            .map(|row| (word(&row.key.kind).to_owned(), row.key.id.to_string()))
            .collect()
    };
    let sent = |name: &str| -> HashSet<(String, String)> {
        let text = |one: &Value| one.as_str().expect("a text").to_owned();
        answer[name]
            .as_array()
            .expect("a list")
            .iter()
            .map(|one| (text(&one["kind"]), text(&one["id"])))
            .collect()
    };
    assert_eq!(
        (ids(&page.running), ids(&page.paused)),
        (sent("running"), sent("paused"))
    );
}

fn phone(random: &mut Random) -> Phone {
    let limit = 1 + random.below(50) as u8;
    Phone {
        details: Details::new("ag_fay".into()).with_limit(limit),
        habits: Habits::default(),
    }
}

const TABS: [Tab; 4] = [Tab::Work, Tab::Work, Tab::Asks, Tab::Timeline];

#[test]
fn a_history_that_goes_on_while_it_is_read_has_no_hole_and_no_row_twice() {
    let (mut joined, mut checked) = (0, 0);
    cases(histories(), |random| {
        let mut computer = Computer::new(random);
        let mut phone = phone(random);
        let mut newest_at = i64::MIN;
        for _ in 0..60 {
            for _ in 0..random.below(8) {
                computer.goes_on(random);
            }
            computer.now += 1;
            let tab = *random.one_of(&TABS);
            let older = (!random.once_in(3))
                .then(|| phone.details.older(tab, &phone.habits))
                .flatten();
            let is_newest = older.is_none() || tab != Tab::Work;
            let version = phone.details.work().others.len();
            let request = older.unwrap_or_else(|| phone.asks_newest());
            let begins_anew = computer.answers(&request).is_err();
            if run(&mut phone, &computer, request.clone()) && (is_newest || begins_anew) {
                newest_at = computer.now;
            }
            joined += usize::from(!is_newest && phone.details.work().others.len() > version);
            check(&phone.details);
            check_whole(&phone, &computer, newest_at);
            if is_newest && !begins_anew {
                check_top(&phone, &computer.answers(&request).expect("an answer"));
            }
            while let Some(request) = phone.details.next_check() {
                checked += 1;
                run(&mut phone, &computer, request);
                check(&phone.details);
            }
        }
        // In the end somebody reads it to its beginning, and has it all.
        run_all(&mut phone, &computer);
        check_whole(&phone, &computer, i64::MAX);
    });
    assert!(
        joined > 100 && checked > 30,
        "the history is too dull: {joined} {checked}"
    );
}

fn run_all(phone: &mut Phone, computer: &Computer) {
    let request = phone.asks_newest();
    assert!(run(phone, computer, request));
    while let Some(request) = phone.details.older(Tab::Work, &phone.habits) {
        run(phone, computer, request);
    }
    assert_eq!(phone.details.work().older, Older::Nothing);
}

/// Requests are answered by the state at any moment between sending and hearing, in any order, or never.
#[test]
fn answers_in_any_order_never_make_a_row_twice_or_a_wrong_order() {
    let (mut ignored, mut choices) = (0, 0);
    cases(histories(), |random| {
        let mut computer = Computer::new(random);
        let mut phone = phone(random);
        let mut waiting: Vec<(Request, Option<Result<Value, &'static str>>)> = Vec::new();
        for _ in 0..200 {
            computer.goes_on(random);
            let request = match random.below(12) {
                0 => phone.details.newest(&phone.habits),
                1..=3 => phone.details.older(*random.one_of(&TABS), &phone.habits),
                4 => phone.details.next_check(),
                5 if random.once_in(3) => {
                    choices += 1;
                    let kind = *random.one_of(
                        &[None, Some(WorkKind::Mason), Some(WorkKind::Sidekick)].each_ref(),
                    );
                    phone.details.choose(kind.clone(), &phone.habits)
                }
                6 => {
                    let page = phone.details.work();
                    let row =
                        (!page.others.is_empty()).then(|| random.one_of(&page.others).key.clone());
                    row.and_then(|key| phone.details.whole_request(&key))
                }
                _ => None,
            };
            waiting.extend(request.map(|request| (request, None)));
            if waiting.is_empty() {
                continue;
            }
            let index = random.below(waiting.len());
            let (request, answer) = &mut waiting[index];
            if answer.is_none() {
                *answer = Some(computer.answers(request));
                continue;
            }
            let (request, answer) = waiting.swap_remove(index);
            match answer.expect("an answer") {
                _ if random.once_in(10) => phone.details.gave_up(request.id),
                Ok(answer) => {
                    let mut habits = phone.habits.clone();
                    // Work of two kinds with the same id is no answer for the other's card.
                    let _ = phone.details.answered(
                        request.id,
                        answer.to_string().as_bytes(),
                        &mut habits,
                    );
                    phone.habits = habits;
                }
                Err(code) => match phone.details.refused(request.id, code, &phone.habits) {
                    Next::Ask(next) => waiting.push((next, None)),
                    Next::Nothing => ignored += 1,
                    Next::NotRead => {}
                },
            }
            check(&phone.details);
        }
        for (request, _) in waiting {
            phone.details.gave_up(request.id);
        }
        run_all(&mut phone, &computer);
        check(&phone.details);
        check_whole(&phone, &computer, i64::MAX);
        assert_eq!(phone.details.work().first, First::Read);
    });
    assert!(
        choices > 20 && ignored > 1,
        "the phone is too calm: {choices} {ignored}"
    );
}

#[test]
fn broken_bytes_never_stop_the_phone() {
    let mut read = 0;
    cases(1_500, |random| {
        let work: Vec<Value> = (0..5)
            .map(|index| started_by(done(&index.to_string(), 9 - index), &done("4", 5)))
            .collect();
        let answer = with(
            newest(&work, Some("c"), &[runs("9", 5)], &[]),
            json!({"closedAsks": [ask("a", 1)],
            "timeline": {"events": [said("e", 1)]}}),
        );
        let mut bytes = answer.to_string().into_bytes();
        for _ in 0..=random.below(3) {
            let at = random.below(bytes.len());
            match random.below(4) {
                0 => bytes[at] = random.below(256) as u8,
                1 => bytes[at] = *random.one_of(b"{}[]\",:0\\"),
                2 => bytes[at] = b'7',
                _ => {
                    bytes.remove(at);
                }
            }
        }
        let mut phone = Phone::new();
        let request = phone.asks_newest();
        if phone
            .details
            .answered(request.id, &bytes, &mut phone.habits)
            .is_ok()
        {
            read += 1;
            let page = phone.details.work();
            for row in page.running.iter().chain(&page.others) {
                assert!(phone.details.card(&row.key).is_some());
            }
        }
    });
    assert!(read > 200, "nearly nothing was read: {read}");
}
