//! Three computers whose Trackers disagree, stand still, begin anew and go away, while the person opens the page, looks at another
//! Fonso and leaves. After each step everything on the page is from the one reply that counts, a check is the answer to the question
//! that stands there now, and the limits reached have no gap. Once everything is quiet, the page says what the newest computer says.

use std::collections::{BTreeMap, BTreeSet};

use crate::support::*;

const FONSOS: [&str; 2] = ["ada", "bo"];

/// The truth on one computer.
#[derive(Default)]
struct Tracker {
    is_down: bool,
    status: Value,
    synced_at: Option<Millis>,
    /// The limits reached, each by a number that no other one in the world has. A new ledger comes after the old ones.
    ledgers: Vec<Vec<u64>>,
}

/// A question on its way.
struct Flying {
    asked: Asked,
    end: Option<End>,
}

/// What the phone has heard of one computer, kept in the simplest way there is.
#[derive(Clone, Default)]
struct Heard {
    status: Option<Value>,
    has_failed: bool,
}

struct World {
    phone: Phone,
    trackers: [Tracker; 3],
    heard: [Heard; 3],
    is_paired: [bool; 3],
    flying: Vec<Flying>,
    /// Which revision each watch has told last.
    told: BTreeMap<Number, i64>,
    /// What each check was about, by its answer.
    checks: BTreeMap<Nanos, (usize, Value)>,
    fonso: Option<&'static str>,
    project: Option<&'static str>,
    is_front: bool,
    number: u64,
    checked: usize,
}

/// Amounts of any size. Most are so large that no other reply has the same.
fn any(random: &mut Random) -> u64 {
    random.next() >> *random.one_of(&[0, 0, 1, 20, 50, 63])
}

fn any_period(random: &mut Random, more: Value) -> Value {
    let mut period = json!({
        "priced_nanos": any(random), "held_nanos": any(random), "estimated_nanos": any(random),
        "reached": random.once_in(3),
    });
    if random.once_in(2) {
        period["limit_nanos"] = any(random).into();
    }
    with(period, more)
}

fn any_sums(random: &mut Random) -> Value {
    json!({"day": any_period(random, json!({})), "month": any_period(random, json!({"source": "override"}))})
}

/// Every amount that a reply says, with the sums of three parts.
fn amounts_in(value: &Value, found: &mut BTreeSet<Nanos>) {
    match value {
        Value::Object(members) => {
            let number = |name: &str| members.get(name).and_then(Value::as_u64).map(Nanos::from);
            let parts = ["priced_nanos", "held_nanos", "estimated_nanos"].map(number);
            found.extend(parts.into_iter().flatten());
            if let [Some(one), Some(two), Some(three)] = parts {
                found.insert(one + two + three);
            }
            let limits = ["limit_nanos", "day_nanos", "month_nanos"].map(number);
            found.extend(limits.into_iter().flatten());
            if let (Some(limit), Some(spent)) = (number("limit_nanos"), number("spent_nanos")) {
                found.insert(limit.saturating_sub(spent));
            }
            members
                .values()
                .for_each(|member| amounts_in(member, found));
        }
        Value::Array(all) => all.iter().for_each(|one| amounts_in(one, found)),
        _ => {}
    }
}

/// Every amount on a row but the limits that were reached.
fn amounts_on(row: &Row) -> Vec<Nanos> {
    let columns = (row.amounts.iter()).flat_map(|both| [both.today, both.month]);
    let mut all: Vec<Nanos> = columns
        .flat_map(|amount| [amount.spent, amount.limit])
        .flatten()
        .collect();
    for note in &row.notes {
        match note {
            Note::HeldToday { nano_usd } => all.push(*nano_usd),
            Note::Parts {
                charged,
                held,
                estimated,
                ..
            } => all.extend([charged, held, estimated]),
            _ => {}
        }
    }
    if let What::MediaRule(rule) = &row.what
        && let Allowance::Limit { limit, left, .. } = rule.allowance
    {
        all.push(limit);
        all.extend(left);
    }
    all
}

/// One of the three has a newer Tracker than the others.
fn paired_as(index: usize) -> Computer {
    Computer {
        has_small_answers: index == 1,
        ..computer(index)
    }
}

impl World {
    fn new(random: &mut Random) -> Self {
        let mut world = Self {
            phone: Phone::new(3),
            trackers: Default::default(),
            heard: Default::default(),
            is_paired: [true; 3],
            flying: Vec::new(),
            told: BTreeMap::new(),
            checks: BTreeMap::new(),
            fonso: None,
            project: None,
            is_front: false,
            number: 0,
            checked: 0,
        };
        let all = (0..3).map(paired_as).collect();
        world.phone.on(Event::Computers(all));
        for index in 0..3 {
            world.trackers[index].ledgers.push(Vec::new());
            world.changes(index, random);
        }
        world
    }

    fn next(&mut self) -> u64 {
        self.number += 1;
        self.number
    }

    /// Something is spent, or the computers have exchanged their totals.
    fn changes(&mut self, index: usize, random: &mut Random) {
        let now = self.phone.now.real;
        let revision = self.next();
        let tracker = &mut self.trackers[index];
        tracker.synced_at = match random.below(12) {
            0 => None,
            // Its clock was wrong.
            1 => Some(now - random.below(100_000) as Millis),
            2..=5 => tracker.synced_at,
            _ => Some(now + random.below(3) as Millis),
        };
        let mut shares = json!({});
        let mut reports = Vec::new();
        for (other, machine) in MACHINES.iter().enumerate() {
            if other == index || random.once_in(2) {
                shares[machine] = spend(any(random));
                reports.push(json!({
                    "computer": machine, "limits_match": random.once_in(2), "stale": random.once_in(3),
                    "this": other == index, "written_at_ms": now,
                }));
            }
        }
        let list = |random: &mut Random, ids: &[&str]| {
            let mut all = json!({});
            for id in ids {
                if random.once_in(2) {
                    all[id] = any_sums(random);
                }
            }
            all
        };
        let rule = json!({
            "rule_id": "of the status", "scope": "overall", "covers": "video", "mode": "limit", "period": "day",
            "limit_nanos": any(random), "spent_nanos": any(random),
        });
        tracker.status = json!({
            "time_zone": "UTC", "at_limit": "card", "when_unreachable": random.one_of(&["stop", "keep_going"]),
            "synced_at_ms": tracker.synced_at, "status_revision": revision, "computers": reports,
            "overall": {
                "day": any_period(random, json!({"by_computer": shares})),
                "month": any_period(random, json!({"by_computer": shares})),
            },
            "alfonso_default": {"day_nanos": any(random)},
            "alfonso": list(random, &FONSOS), "project": list(random, &["app", "docs"]),
            "sign_in": list(random, &["apikey:x"]), "unresolved_unmatched_metered_calls": 0, "media": [rule],
        });
    }

    fn reaches_limits(&mut self, index: usize, count: usize) {
        for _ in 0..count {
            let number = self.next();
            self.trackers[index]
                .ledgers
                .last_mut()
                .unwrap()
                .push(number);
        }
        // The notice of a Tracker is about the events as well.
        let revision = self.next();
        self.trackers[index].status["status_revision"] = revision.into();
    }

    fn revision(&self, index: usize) -> i64 {
        self.trackers[index].status["status_revision"]
            .as_i64()
            .unwrap()
    }

    /// What the computer answers now. It can take a while until the phone has it.
    fn serves(&mut self, asked: &Asked) -> End {
        let tracker = &self.trackers[asked.computer];
        if tracker.is_down {
            return match asked.computer {
                0 => End::NoAnswer,
                _ => End::Refused("fed_target_unavailable".into()),
            };
        }
        match asked.operation {
            STATUS => answer(&tracker.status),
            EVENTS => {
                let ledger = tracker.ledgers.last().unwrap();
                let name = |place: usize| format!("{}:{place}", tracker.ledgers.len());
                let is_newest = asked.params.get("newest").is_some();
                assert!(!is_newest || asked.computer == 1, "it doesn't know that");
                let after = match asked.params.get("after") {
                    None if is_newest => ledger.len().saturating_sub(50),
                    None => 0,
                    Some(after) => {
                        let place = (0..=ledger.len()).find(|place| *after == *name(*place));
                        let Some(place) = place else {
                            return End::Refused("invalid_request".into());
                        };
                        place
                    }
                };
                let rows: Vec<Value> =
                    (ledger
                        .iter()
                        .enumerate()
                        .skip(after)
                        .take(if is_newest { 50 } else { 7 }))
                    .map(|(place, number)| {
                        json!({
                            "at_ms": number, "cursor": name(place + 1), "decision": "refuse",
                            "limit": {"scope": "overall", "period": "day", "limit_nanos": number},
                        })
                    })
                    .collect();
                answer(&json!({"rows": rows, "through": name(ledger.len())}))
            }
            _ => {
                let number = self.next();
                let about = (asked.computer, asked.params.clone());
                self.checks.insert(number.into(), about);
                let rule = json!({
                    "rule_id": "of the check", "scope": "overall", "covers": "media", "mode": "limit", "period": "day",
                    "limit_nanos": number, "remaining_nanos": 0,
                });
                let decision =
                    json!({"mode": "limit", "rule_id": "of the check", "limits": [rule]});
                answer(&json!({"media": {"image": decision}}))
            }
        }
    }

    fn takes_off(&mut self) {
        for asked in &self.phone.open {
            if (self.flying.iter()).all(|flying| flying.asked.number != asked.number) {
                self.flying.push(Flying {
                    asked: asked.clone(),
                    end: None,
                });
            }
        }
    }

    /// An answer arrives. If the phone has given the question up meanwhile, it must change nothing.
    fn lands(&mut self, at: usize) {
        let mut flying = self.flying.remove(at);
        let end = match flying.end.take() {
            Some(end) => end,
            None => self.serves(&flying.asked),
        };
        let asked = flying.asked;
        let is_waited_for = self.phone.open.iter().any(|one| one.number == asked.number);
        if is_waited_for && asked.operation == STATUS {
            let heard = &mut self.heard[asked.computer];
            heard.has_failed = !matches!(end, End::Answer(_));
            if let End::Answer(body) = &end {
                let mut body: Value = serde_json::from_slice(body).unwrap();
                heard.status = Some(body["result"].take());
            }
        }
        self.phone.open.retain(|one| one.number != asked.number);
        self.phone.on(Event::Ended(asked.number, end));
        assert_eq!(self.phone.unexpected, None);
    }

    fn watch_speaks(&mut self, at: usize) {
        let (watch, computer) = self.phone.watches[at];
        let revision = self.revision(computer);
        if self.trackers[computer].is_down {
            self.phone.on(Event::WatchEnded(watch));
        } else if self.told.insert(watch, revision) != Some(revision) {
            let body = json!({"status_revision": revision, "events_cursor": "c"});
            let body = body.to_string().into_bytes();
            self.phone.on(Event::Notice(watch, body));
        }
    }

    fn goes_down(&mut self, computer: usize) {
        self.trackers[computer].is_down = true;
        let its: Vec<Number> = (self.phone.watches.iter())
            .filter(|(_, one)| *one == computer)
            .map(|(watch, _)| *watch)
            .collect();
        for watch in its {
            self.phone.on(Event::WatchEnded(watch));
        }
    }

    fn pairs(&mut self) {
        let paired = (0..3).filter(|index| self.is_paired[*index]);
        self.phone
            .on(Event::Computers(paired.map(paired_as).collect()));
    }

    fn step(&mut self, random: &mut Random) {
        let on = random.below(3);
        match random.below(40) {
            0..=3 => self.changes(on, random),
            4 | 5 => {
                let count = *random.one_of(&[1, 1, 3, 30]);
                self.reaches_limits(on, count);
            }
            6 if random.once_in(3) => {
                self.trackers[on].ledgers.push(Vec::new());
                self.reaches_limits(on, 0);
            }
            7 => self.goes_down(on),
            8 | 9 => {
                self.trackers[on].is_down = false;
                if random.once_in(2) && self.is_paired[on] {
                    self.phone.on(Event::Session(key(on)));
                }
            }
            10 if random.once_in(3) => {
                self.is_paired[on] = !self.is_paired[on];
                self.heard[on] = Heard::default();
                self.pairs();
            }
            11 if random.once_in(3) => {
                self.is_front = !self.is_front;
                self.phone.on(Event::Front(self.is_front));
            }
            12 => self.phone.on(Event::Pulled),
            13 | 14 => {
                self.fonso = *random.one_of(&[None, Some("ada"), Some("bo")]);
                self.phone.on(Event::CheckFonso(self.fonso.map(Into::into)));
            }
            15 => {
                self.project = *random.one_of(&[None, Some("app"), Some("docs")]);
                self.phone
                    .on(Event::CheckProject(self.project.map(Into::into)));
            }
            16..=18 => {
                let time = random.below(20_000) as Millis;
                self.phone.waits(time);
            }
            19..=22 if !self.phone.watches.is_empty() => {
                let at = random.below(self.phone.watches.len());
                self.watch_speaks(at);
            }
            23..=26 if !self.flying.is_empty() => {
                let at = random.below(self.flying.len());
                if self.flying[at].end.is_none() {
                    let asked = self.flying[at].asked.clone();
                    self.flying[at].end = Some(self.serves(&asked));
                }
            }
            27.. if !self.flying.is_empty() => {
                let at = random.below(self.flying.len());
                self.lands(at);
            }
            _ => {}
        }
        self.takes_off();
    }

    /// The computer whose reply counts, worked out anew each time.
    fn counts(&self) -> Option<usize> {
        let mut best: Option<(usize, (Option<i64>, bool))> = None;
        for (index, heard) in self.heard.iter().enumerate() {
            if let Some(status) = &heard.status {
                let rank = (status["synced_at_ms"].as_i64(), !heard.has_failed);
                if best.is_none_or(|(_, known)| rank > known) {
                    best = Some((index, rank));
                }
            }
        }
        best.map(|(index, _)| index)
    }

    fn holds(&mut self) {
        let page = self.phone.page();
        let counts = self.counts();
        let shown = page.shown.as_ref();
        assert_eq!(
            shown.map(|shown| shown.computer.key.clone()),
            counts.map(key)
        );
        let paired: Vec<usize> = (0..3).filter(|index| self.is_paired[*index]).collect();
        let have_all_failed = paired.iter().all(|index| self.heard[*index].has_failed);
        assert_eq!(
            page.cannot_read.is_some(),
            have_all_failed && !paired.is_empty()
        );
        let (Some(shown), Some(index)) = (shown, counts) else {
            return;
        };
        let status = self.heard[index].status.clone().unwrap();
        assert_eq!(shown.answers, !self.heard[index].has_failed);
        assert_eq!(shown.synced_at, status["synced_at_ms"].as_i64());

        let mut said = BTreeSet::new();
        amounts_in(&status, &mut said);
        for row in shown
            .rows
            .iter()
            .filter(|row| row.section != Section::Reached)
        {
            for amount in amounts_on(row) {
                assert!(
                    said.contains(&amount),
                    "{amount} isn't in the reply: {row:?}"
                );
            }
        }
        let total = |span: &str| {
            let of = |part: &str| Nanos::from(status["overall"][span][part].as_u64().unwrap());
            of("priced_nanos") + of("held_nanos") + of("estimated_nanos")
        };
        let overall = shown.rows.iter().find(|row| row.what == What::Overall);
        let overall = overall.unwrap().amounts.unwrap();
        assert_eq!(overall.today.spent, Some(total("day")));
        assert_eq!(overall.month.spent, Some(total("month")));

        let reached = self.reached(shown);
        assert!(reached.len() <= 50);
        let has_no_gap = reached.is_empty()
            || (self.trackers[index].ledgers.iter())
                .any(|ledger| ledger.windows(reached.len()).any(|part| part == reached));
        assert!(has_no_gap, "{reached:?}");

        if let CheckState::Checked { kinds, .. } = self.phone.budgets.check().state {
            self.checked += 1;
            let Decides::Rule(MediaRule {
                allowance: Allowance::Limit { limit, .. },
                ..
            }) = &kinds[0].decides
            else {
                panic!("{kinds:?}");
            };
            assert_eq!(self.checks[limit], (index, self.question()));
        }
    }

    /// The question that stands on the page of the check now.
    fn question(&self) -> Value {
        let mut question = json!({ "agent_id": self.fonso });
        if let Some(project) = self.project {
            question["project_id"] = project.into();
        }
        question
    }

    /// The numbers of the limits reached on the page, the oldest first.
    fn reached(&self, shown: &Shown) -> Vec<u64> {
        let number = |row: &Row| match &row.what {
            What::Reached { limit, .. } => Some(u64::try_from(*limit).unwrap()),
            _ => None,
        };
        shown.rows.iter().rev().filter_map(number).collect()
    }

    /// Everything answers again, and nothing changes any more.
    fn gets_quiet(&mut self) {
        for tracker in &mut self.trackers {
            tracker.is_down = false;
        }
        if !self.is_paired.contains(&true) {
            self.is_paired[0] = true;
            self.pairs();
        }
        self.is_front = true;
        self.phone.on(Event::Front(true));
        // Long enough for the reply that counts to grow old, so that the others say what they have.
        for _ in 0..40 {
            self.takes_off();
            while !self.flying.is_empty() {
                self.lands(0);
                self.takes_off();
                self.holds();
            }
            for at in 0..self.phone.watches.len() {
                let watch = self.phone.watches[at].0;
                self.phone.on(Event::WatchStands(watch));
                self.watch_speaks(at);
            }
            self.phone.waits(10 * SECOND);
        }
        self.holds();
        assert!(self.phone.open.is_empty(), "{:?}", self.phone.open);
        assert_eq!(self.phone.budgets.wake_at(), None);
    }

    fn says_what_the_newest_says(&mut self) {
        let mut newest: Option<usize> = None;
        for index in (0..3).filter(|index| self.is_paired[*index]) {
            let is_newer =
                |known: usize| self.trackers[index].synced_at > self.trackers[known].synced_at;
            if newest.is_none_or(is_newer) {
                newest = Some(index);
            }
        }
        let newest = newest.unwrap();
        let tracker = &self.trackers[newest];
        assert_eq!(self.heard[newest].status.as_ref(), Some(&tracker.status));
        let shown = self.phone.shown();
        assert_eq!(shown.computer.key, key(newest));
        let ledger = tracker.ledgers.last().unwrap();
        let latest = &ledger[ledger.len().saturating_sub(50)..];
        assert_eq!(self.reached(&shown), latest);

        // A phone that has only ever heard this one reply has the same rows.
        let mut other = Phone::new(3);
        other.now = self.phone.now;
        let paired = (0..3).filter(|index| self.is_paired[*index]);
        other.on(Event::Computers(paired.map(paired_as).collect()));
        other.on(Event::Front(true));
        other.says(newest, &tracker.status);
        let rows = |shown: Shown| -> Vec<Row> {
            let rows = shown.rows.into_iter();
            rows.filter(|row| row.section != Section::Reached).collect()
        };
        assert_eq!(rows(shown), rows(other.shown()));

        let state = self.phone.budgets.check().state;
        assert_eq!(
            matches!(state, CheckState::Checked { .. }),
            self.fonso.is_some(),
            "{state:?}"
        );
    }
}

#[test]
fn whatever_happens_the_page_is_one_reply_and_in_the_end_the_newest() {
    let mut checked = 0;
    let mut long = 0;
    cases(200, |random| {
        let mut world = World::new(random);
        world.is_front = true;
        world.phone.on(Event::Front(true));
        world.takes_off();
        for _ in 0..200 {
            world.step(random);
            world.holds();
        }
        world.gets_quiet();
        world.says_what_the_newest_says();
        checked += world.checked;
        let shown = world.phone.shown();
        long += usize::from(world.reached(&shown).len() == 50);
    });
    // Otherwise the world was too calm to prove anything.
    assert!(checked > 2_500, "{checked}");
    assert!(long > 10, "{long}");
}
