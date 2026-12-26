//! Lives by chance: computers that move Fonsos and refuse to, a check that takes the person minutes, lost answers, a second device that
//! starts and stops as well, a computer that is off for an hour, an app that ends at any moment, and a person who does everything at any
//! time.
//!
//! The world knows what is really so and what each computer has told this phone. After each step it holds the page against the second.

use std::collections::{BTreeMap, BTreeSet};

use crate::support::*;

/// The same numbers for the same seed (SplitMix64).
struct Dice(u64);

impl Dice {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        usize::try_from((mixed ^ (mixed >> 31)) % end as u64).expect("it's small")
    }

    fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    fn span(&mut self, most: Millis) -> Millis {
        Millis::try_from(self.below(usize::try_from(most).expect("it's small")))
            .expect("it's small")
    }
}

const NAMES: [&str; 3] = ["studio", "home-pc", "laptop"];
const MEMBERS: [&str; 3] = [A, B, C];
/// This phone is paired with the first two.
const PAIRED: usize = 2;

fn at(member: &str) -> usize {
    (MEMBERS.iter().position(|its| *its == member)).expect("one of the three")
}

/// A move as the computer has written it down that the Fonso leaves.
#[derive(Clone, Debug)]
struct Move {
    cut: String,
    key: String,
    to: usize,
    step: &'static str,
    is_stopping: bool,
    /// The computer that gets the Fonso is stuck with it. The old one doesn't know that.
    is_fork: bool,
}

impl Move {
    fn is_over(&self) -> bool {
        matches!(self.step, "released" | "aborted")
    }

    /// As the computer has it that gets the Fonso.
    fn received(&self) -> Value {
        let hold = json!({"code": "participant_failed", "module_id": "basal"});
        let more = json!({
            "side": "receiver", "peer": null, "peer_name": null, "request_key": null,
            "status": self.is_fork.then_some("held_as_fork"), "hold": self.is_fork.then_some(hold),
        });
        record(&self.cut, "activating", &more)
    }

    fn record(&self) -> Value {
        let more = json!({
            "peer": MEMBERS[self.to], "peer_name": NAMES[self.to], "request_key": self.key,
            "abort_requested": self.is_stopping.then(|| json!({"reason": "operator"})),
            "reason": (self.step == "aborted").then_some("operator"),
        });
        record(&self.cut, self.step, &more)
    }
}

/// What a computer has said about the place of the Fonso.
#[derive(Clone, Debug, PartialEq)]
struct Told {
    holder: usize,
    epoch: u32,
    moves: Option<(String, usize, usize)>,
}

#[derive(Debug, Default)]
struct Machine {
    session: Option<u64>,
    /// It's off until then.
    off_until: Millis,
    moves: Vec<Move>,
    /// What it has told in this session, and the last word of all.
    told: Option<Told>,
    before: Option<Told>,
}

/// Something of the phone that a computer has got, or will get.
#[derive(Debug)]
struct Request {
    left: Left,
    at: usize,
    /// When the person has said whether it's them, or the computer gives up.
    decided: Millis,
    is_yes: bool,
    /// In which session it left. Its answer comes only in that one.
    session: Option<u64>,
    is_heard: bool,
}

struct World {
    phone: Phone,
    dice: Dice,
    machines: [Machine; 3],
    holder: usize,
    epoch: u32,
    requests: Vec<Request>,
    /// The ends that are on their way to the phone.
    ends: Vec<(Millis, TapId, End)>,
    sessions: u64,
    cuts: usize,
    /// The keys of the starts that the phone has sent, and how many taps on the button there were.
    keys: BTreeSet<String>,
    taps: usize,
    /// How many of the phone's requests have really arrived at a moment at which the computer would have asked the person.
    reached: BTreeMap<&'static str, usize>,
    /// The last words of the old computer about each move, in the session in which they came.
    heard: BTreeMap<String, (usize, u64, Move)>,
    /// The computers that have said last that they are stuck with a move, with the session.
    forks: BTreeMap<String, (usize, u64)>,
    /// It has said that this one can't be stopped any more.
    too_late: BTreeSet<String>,
    seen_left: usize,
    is_calm: bool,
}

impl World {
    fn new(seed: u64) -> Self {
        let mut world = Self {
            phone: Phone::new(),
            dice: Dice(seed.wrapping_mul(0xd6e8_feb8_6659_fd93)),
            machines: Default::default(),
            holder: 0,
            epoch: 1,
            requests: Vec::new(),
            ends: Vec::new(),
            sessions: 1,
            cuts: 0,
            keys: BTreeSet::new(),
            taps: 0,
            reached: BTreeMap::new(),
            heard: BTreeMap::new(),
            forks: BTreeMap::new(),
            too_late: BTreeSet::new(),
            seen_left: 0,
            is_calm: false,
        };
        world.holder = world.dice.below(PAIRED);
        for at in 0..PAIRED {
            world.has_a_session(at);
        }
        world.tells_everything();
        world
    }

    fn reaches(&mut self, what: &'static str) {
        *self.reached.entry(what).or_default() += 1;
    }

    fn now(&self) -> Millis {
        self.phone.now.steady
    }

    // The computers

    fn has_a_session(&mut self, at: usize) {
        self.sessions += 1;
        self.machines[at].session = Some(self.sessions);
    }

    /// The phone hears of the computers as they are, and of the Fonso as they have told it.
    fn tells_everything(&mut self) {
        let computers: Vec<Computer> = (0..PAIRED)
            .map(|at| {
                let its = computer(NAMES[at], MEMBERS[at]);
                match self.machines[at].session {
                    Some(_) => Computer {
                        session: self.machines[at].session,
                        ..its
                    },
                    None => silent(its),
                }
            })
            .collect();
        if self.phone.computers != computers {
            self.phone.computers.clone_from(&computers);
            self.phone.event(Event::Computers(computers));
        }
        let fonso = Some(self.fonso());
        if self.phone.fonso != fonso {
            self.phone.fonso.clone_from(&fonso);
            self.phone.event(Event::Fonso(fonso));
        }
    }

    /// Who has it for sure, by what was told. It's the rule of `phone-views` in short.
    fn surely_on(&self) -> Option<usize> {
        let told = || self.machines.iter().filter_map(|its| its.told.as_ref());
        let newest = told().max_by_key(|its| its.epoch)?;
        let mut before = self.machines.iter().filter_map(|its| its.before.as_ref());
        (!before.any(|its| its.epoch > newest.epoch)).then_some(newest.holder)
    }

    fn fonso(&self) -> Fonso {
        let last = self.machines.iter().filter_map(|its| its.before.as_ref());
        let last = last.max_by_key(|its| its.epoch).map(|its| its.holder);
        let mut told = self.machines.iter().filter_map(|its| its.told.as_ref());
        let moves = told.find_map(|its| its.moves.clone());
        Fonso {
            on: last.filter(|at| *at < PAIRED).map(|at| NAMES[at].into()),
            now: WhereNow {
                on: self.surely_on().map(|at| MEMBERS[at].into()),
                moves: moves.map(|(cut, from, to)| OnTheWay {
                    cut: cut.as_str().into(),
                    from: Some(MEMBERS[from].into()),
                    to: Some(MEMBERS[to].into()),
                    to_name: Some(name(NAMES[to])),
                }),
            },
            changes_harness: false,
        }
    }

    /// This computer says where the Fonso is.
    fn tells(&mut self, at: usize) {
        if self.machines[at].session.is_none() {
            return;
        }
        let open = self.machines.iter().enumerate();
        let mut open = open.flat_map(|(from, its)| its.moves.iter().map(move |one| (from, one)));
        let moves = open.find(|(from, one)| !one.is_over() && (*from == at || one.to == at));
        let told = Told {
            holder: self.holder,
            epoch: self.epoch,
            moves: moves.map(|(from, one)| (one.cut.clone(), from, one.to)),
        };
        let its = &mut self.machines[at];
        (its.told, its.before) = (Some(told.clone()), Some(told));
    }

    /// The move that runs gets a step further, if it can.
    fn moves_on(&mut self) {
        for from in 0..3 {
            if self.now() < self.machines[from].off_until {
                continue;
            }
            let Some(nth) = self.machines[from]
                .moves
                .iter()
                .position(|its| !its.is_over())
            else {
                continue;
            };
            let mut its = self.machines[from].moves[nth].clone();
            let is_handed = self.holder == its.to;
            let is_there = self.now() >= self.machines[its.to].off_until;
            match its.step {
                "preparing" | "exported" | "sealed" | "published"
                    if its.is_stopping && !is_handed =>
                {
                    its.step = "aborted";
                }
                "preparing" => its.step = "exported",
                "exported" => its.step = "sealed",
                "sealed" => its.step = "published",
                "published" if is_handed && its.is_fork => its.is_fork = !self.dice.once_in(5),
                "published" if is_handed => {
                    (its.step, its.is_stopping) = ("releasing", false);
                }
                "published" if is_there => {
                    its.is_fork = self.dice.once_in(4);
                    self.holder = its.to;
                    self.epoch += 1;
                }
                "releasing" => its.step = "released",
                _ => {}
            }
            self.machines[from].moves[nth] = its;
        }
    }

    /// What this computer makes of a start. The same key gets the same move again.
    fn starts(&mut self, at: usize, to: &str, key: &str) -> Result<String, &'static str> {
        if let Some(known) = self.machines[at].moves.iter().find(|its| its.key == key) {
            return Ok(known.cut.clone());
        }
        if self.holder != at {
            return Err("not_holder");
        }
        // One that it has got and hasn't finished counts as well.
        let mut all = self.machines.iter().flat_map(|its| &its.moves);
        let is_arriving = all.any(|its| its.to == at && its.step == "published");
        if is_arriving || self.machines[at].moves.iter().any(|its| !its.is_over()) {
            return Err("move_in_progress");
        }
        self.cuts += 1;
        let cut = format!("{:032x}", self.cuts);
        self.machines[at].moves.push(Move {
            cut: cut.clone(),
            key: key.to_owned(),
            to: crate::random::at(to),
            step: "preparing",
            is_stopping: false,
            is_fork: false,
        });
        Ok(cut)
    }

    fn aborts(&mut self, at: usize, cut: &str) -> Result<Value, &'static str> {
        let holder = self.holder;
        let its = self.machines[at]
            .moves
            .iter_mut()
            .find(|its| its.cut == cut);
        let its = its.ok_or("unknown_move")?;
        if its.step == "aborted" {
            return Ok(its.record());
        }
        if holder == its.to || matches!(its.step, "releasing" | "released") {
            return Err("invalid_state");
        }
        its.is_stopping = true;
        Ok(its.record())
    }

    /// Everything that is due at the computers, and what comes back from them.
    fn works(&mut self) {
        let now = self.now();
        let due = |its: &mut Request| its.decided <= now;
        let requests: Vec<Request> = self.requests.extract_if(.., due).collect();
        for request in requests {
            let Request { left, at, .. } = &request;
            // The computer was switched off with it.
            if now < self.machines[*at].off_until {
                if request.is_heard {
                    self.ends.push((now, left.id, End::NotKnown));
                }
                continue;
            }
            let end = match (left.operation, request.is_yes) {
                (_, false) => refused("operator_declined", &Value::Null),
                (MOVE, true) => {
                    let to = left.params["to"].as_str().expect("a target").to_owned();
                    match self.starts(*at, &to, left.key()) {
                        Ok(cut) => {
                            self.reaches("started");
                            begun(&cut)
                        }
                        Err(code) => refused(code, &json!({"cut_id": "?"})),
                    }
                }
                (_, true) => {
                    let cut = left.params["cut_id"].as_str().expect("a move").to_owned();
                    match self.aborts(*at, &cut) {
                        Ok(record) => {
                            self.reaches("stopped");
                            done(&record)
                        }
                        Err(code) => refused(code, &Value::Null),
                    }
                }
            };
            if request.is_heard {
                let id = left.id;
                let span = self.dice.span(500);
                // Without the session in which it left, nobody hears the answer.
                let is_there = self.machines[*at].session == request.session;
                let end = if is_there { end } else { End::NotKnown };
                self.ends.push((now + span, id, end));
            }
        }
        let ends: Vec<_> = self.ends.extract_if(.., |(at, ..)| *at <= now).collect();
        for (_, id, end) in ends {
            self.end_is_heard(id, end);
        }
    }

    fn end_is_heard(&mut self, id: TapId, end: End) {
        let left = self.phone.left.iter().find(|its| its.id == id).cloned();
        if let (End::Refused { code, .. }, Some(left)) = (&end, &left)
            && code == "invalid_state"
        {
            let cut = left.params["cut_id"].as_str().expect("a move");
            self.too_late.insert(cut.to_owned());
        }
        if let (End::Done(body), Some(left)) = (&end, &left)
            && left.operation == ABORT
        {
            let record: Value = serde_json::from_slice(body).expect("JSON");
            let cut = record["cut_id"].as_str().expect("a move").to_owned();
            self.hears_of(&cut);
        }
        self.phone.event(Event::Ended(id, end));
    }

    /// The phone gets the record of this move as it is now.
    fn hears_of(&mut self, cut: &str) {
        for (at, machine) in self.machines.iter().enumerate() {
            let its = machine.moves.iter().find(|its| its.cut == cut);
            if let (Some(its), Some(session)) = (its, machine.session) {
                let said = (at, session, its.clone());
                self.heard.insert(cut.to_owned(), said);
            }
        }
    }

    /// A tap goes out, or never leaves. Each is looked at in the moment in which it does.
    fn carries(&mut self, before: Option<Page>) {
        while self.seen_left < self.phone.left.len() {
            let left = self.phone.left[self.seen_left].clone();
            self.seen_left += 1;
            let line = |line: &Vec<u8>| String::from_utf8_lossy(line).contains(left.key());
            let mut kept = self.phone.kept.iter();
            let (key, _) = kept.find(|(_, its)| line(its)).expect("it's written down");
            let at = NAMES.iter().position(|its| *its == key.as_str());
            let at = at.expect("a paired one");
            // Two stops of two moves are two questions.
            let is_same = |its: &Request| {
                its.left.operation == left.operation
                    && its.at == at
                    && its.left.params["cut_id"] == left.params["cut_id"]
            };
            assert!(
                !self.requests.iter().any(is_same),
                "the person could be asked a second time while the first question is open"
            );
            if left.operation == MOVE {
                self.taps_are_right(&left, before.as_ref());
            }
            let now = self.now();
            let Some(session) = self.machines[at].session.filter(|_| !self.dice.once_in(12)) else {
                self.ends
                    .push((now + self.dice.span(LEAVES), left.id, End::NotSent));
                continue;
            };
            // Mostly the person is quick. Sometimes they take minutes, and sometimes the computer gives up.
            let check = match self.dice.below(6) {
                0 => 200 * SECOND,
                1 => self.dice.span(LIVES - SECOND),
                _ => self.dice.span(8 * SECOND),
            };
            let arrives = now + self.dice.span(LEAVES);
            let is_heard = !self.dice.once_in(4);
            let request = Request {
                at,
                decided: arrives + check,
                is_yes: !self.dice.once_in(5) && !self.dice.once_in(10),
                session: Some(session),
                is_heard,
                left: left.clone(),
            };
            if !is_heard {
                let lost = now + self.dice.span(LEAVES + LIVES);
                self.ends.push((lost.max(arrives), left.id, End::NotKnown));
                self.reaches("lost");
            }
            self.requests.push(request);
        }
    }

    /// One tap on the button that stood there, and what stood above it was so.
    fn taps_are_right(&mut self, left: &Left, before: Option<&Page>) {
        self.keys.insert(left.key().to_owned());
        assert!(self.keys.len() <= self.taps, "nobody has tapped");
        let sheet = before.and_then(|page| page.sheet.clone()).expect("a sheet");
        let picked = sheet.picked.expect("one was chosen");
        assert!(picked.can_start);
        assert_eq!(left.params["to"], &*picked.member);
        let List::Are(targets) = sheet.list else {
            panic!("a list");
        };
        let target = targets.iter().find(|its| its.member == picked.member);
        let costs = &target.expect("it's on the list").costs;
        let to = at(&picked.member);
        let is_paired = to < PAIRED;
        assert_eq!(costs.out_of_reach.is_none(), is_paired);
        let is_silent = is_paired && self.machines[to].session.is_none();
        assert_eq!(costs.is_not_connected, is_silent);
        self.reaches(match (is_paired, is_silent) {
            (false, _) => "to one that isn't paired",
            (true, true) => "to one that is silent",
            (true, false) => "to one that answers",
        });
    }

    // The phone and the person

    /// Questions get their answers, some late and some never.
    fn answers(&mut self) {
        for _ in 0..4 {
            if self.phone.asked.is_empty() {
                return;
            }
            let nth = self.dice.below(self.phone.asked.len());
            let asked = self.phone.asked.remove(nth);
            let at = NAMES.iter().position(|its| *its == asked.computer.as_str());
            let at = at.expect("a paired one");
            if self.machines[at].session.is_none() || (!self.is_calm && self.dice.once_in(8)) {
                self.phone.event(Event::Read(asked.id, Came::Nothing));
                continue;
            }
            let came = match asked.operation {
                TARGETS if self.holder != at => Came::Refused("held_elsewhere".to_owned()),
                TARGETS => {
                    let all = (0..3).map(|at| member(MEMBERS[at], NAMES[at], &json!({})));
                    let all: Vec<Value> = all.collect();
                    let body = json!({ "targets": all });
                    Came::Answer(body.to_string().into())
                }
                MOVES => {
                    let its = self.machines[at].moves.clone();
                    let records: Vec<Value> = its.iter().rev().map(Move::record).collect();
                    for one in &its {
                        self.hears_of(&one.cut);
                    }
                    Came::Answer(moves(&records).to_string().into())
                }
                STATUS => {
                    let cut = asked.params["cut_id"].as_str().expect("a move");
                    let its = self.machines[at].moves.iter().find(|its| its.cut == cut);
                    let body = match its.map(Move::record) {
                        Some(record) => {
                            self.hears_of(cut);
                            record
                        }
                        None => {
                            let mut all = self.machines.iter().flat_map(|its| &its.moves);
                            let its = all.find(|its| its.cut == cut && its.to == at);
                            let its = its.expect("it's one of its two computers").clone();
                            let session = self.machines[at].session.expect("it has one");
                            self.forks.remove(cut);
                            if its.is_fork {
                                self.forks.insert(cut.to_owned(), (at, session));
                            }
                            its.received()
                        }
                    };
                    Came::Answer(body.to_string().into())
                }
                other => panic!("nobody asks for {other}"),
            };
            self.phone.event(Event::Read(asked.id, came));
        }
    }

    fn does_something(&mut self) {
        let Some(page) = self.phone.journey.page() else {
            return self.phone.opens();
        };
        let key = |world: &mut Self| {
            world.sessions += 1;
            format!("key {}", world.sessions)
        };
        match self.dice.below(14) {
            0 => {
                self.phone.event(Event::Close);
                if !self.dice.once_in(3) {
                    self.phone.opens();
                }
            }
            1 => self.phone.event(Event::CloseSheet),
            2 => self.phone.event(Event::ReadAgain),
            3 => {
                self.phone.event(Event::Shown(false));
                if !self.dice.once_in(4) {
                    self.phone.event(Event::Shown(true));
                }
            }
            4 | 5 => {
                let to = MEMBERS[self.dice.below(3)];
                self.phone.event(Event::Pick(to.into()));
            }
            6..=9 => {
                if let Some(cut) = page.card.map(|card| card.cut) {
                    if self.dice.once_in(3) {
                        let key = key(self);
                        self.phone.event(Event::Stop { cut, key });
                    }
                } else if let Some(picked) = page.sheet.as_ref().and_then(|its| its.picked.as_ref())
                {
                    // Now and then the finger is slower than the page.
                    let late = u64::from(self.dice.once_in(10));
                    let stamp = Stamp(picked.stamp.0 - late);
                    let key = key(self);
                    self.taps += 1;
                    self.phone.event(Event::Start { stamp, key });
                } else {
                    self.phone.event(Event::OpenSheet);
                }
            }
            _ => self.phone.event(Event::Shown(true)),
        }
    }

    fn something_happens(&mut self) {
        match self.dice.below(30) {
            0..=8 => {
                let before = self.phone.journey.page();
                self.does_something();
                self.carries(before);
            }
            9..=13 => self.moves_on(),
            14..=18 => {
                let at = self.dice.below(PAIRED);
                self.tells(at);
            }
            19 => {
                // The app ends. What is out goes on, and nobody hears how.
                self.phone.starts_anew();
                self.requests
                    .iter_mut()
                    .for_each(|its| its.is_heard = false);
                self.ends.clear();
                self.heard.clear();
                self.too_late.clear();
                self.forks.clear();
                self.reaches("the app has ended");
            }
            20 => {
                // Another device starts one. The person says yes there.
                let (from, to) = (self.holder, self.dice.below(3));
                if from != to && self.now() >= self.machines[from].off_until {
                    let key = format!("of another device {}", self.cuts);
                    let _ = self.starts(from, MEMBERS[to], &key);
                }
            }
            21 => {
                let from = self.dice.below(3);
                let mut open = self.machines[from]
                    .moves
                    .iter()
                    .filter(|its| !its.is_over());
                if let Some(cut) = open.next().map(|its| its.cut.clone()) {
                    let _ = self.aborts(from, &cut);
                }
            }
            22 => {
                let at = self.dice.below(PAIRED);
                self.is_gone(at);
            }
            23 if self.dice.once_in(4) => {
                let at = self.dice.below(3);
                self.machines[at].off_until = self.now() + 60 * MINUTE;
                self.is_gone(at);
                self.reaches("a computer is off for an hour");
            }
            24..=26 => {
                let at = self.dice.below(PAIRED);
                if self.machines[at].session.is_none() && self.now() >= self.machines[at].off_until
                {
                    self.has_a_session(at);
                }
            }
            _ => {}
        }
    }

    fn is_gone(&mut self, at: usize) {
        let machine = &mut self.machines[at];
        (machine.session, machine.told) = (None, None);
    }

    fn step(&mut self) {
        let span = match self.dice.below(12) {
            0 => self.dice.span(100 * SECOND),
            _ => self.dice.span(2 * SECOND),
        };
        self.passes(span);
        self.something_happens();
        self.tells_everything();
        self.holds();
    }

    fn passes(&mut self, span: Millis) {
        let end = self.now() + span;
        while self.now() < end {
            let next = (end - self.now()).min(SECOND);
            let count = self.phone.left.len();
            self.phone.wait(next);
            self.works();
            self.answers();
            assert_eq!(count, self.phone.left.len(), "something has left by itself");
            self.holds();
        }
    }

    // What has to be so after each step

    fn holds(&mut self) {
        let Some(page) = self.phone.journey.page() else {
            return;
        };
        let Some(card) = page.card else {
            return;
        };
        let cut = card.cut.to_string();
        let heard = self.heard.get(&cut).cloned();
        // What the old computer has said in the session that is there now.
        let says = heard
            .as_ref()
            .filter(|(at, session, _)| self.machines[*at].session == Some(*session));
        let on = self.surely_on();
        match card.state {
            CardState::Moves { steps, stop, stuck } => {
                if let Some(stuck) = &stuck {
                    let (at, session) = self.forks.get(&cut).expect("one of them has said it");
                    assert_eq!(self.machines[*at].session, Some(*session), "it says so now");
                    assert_eq!(*stuck, Stuck::CouldntTakeOver("basal".into()));
                    assert_eq!(stop, Stop::Nothing);
                    let (_, _, its) = heard.as_ref().expect("the old one has said something");
                    assert_eq!(its.step, "published");
                    self.reaches("stuck");
                }
                if stop == Stop::Offered {
                    let (at, _, its) = says.expect("the computer has said something about it");
                    assert_eq!(on, Some(*at), "the computers say that it's still there");
                    let can = matches!(its.step, "preparing" | "exported" | "sealed" | "published");
                    assert!(can && !its.is_stopping, "{its:?}");
                    self.reaches("a button to stop it");
                }
                if stop == Stop::TooLate {
                    let (_, _, its) = says.expect("the computer has said something about it");
                    let is_handed = on == Some(its.to) || its.step == "releasing";
                    assert!(is_handed || self.too_late.contains(&cut), "{its:?}, {on:?}");
                    assert!(on.is_some(), "nobody knows where it is");
                    self.reaches("too late");
                }
                for step in steps.iter() {
                    let runs = matches!(step.mark, Mark::Runs | Mark::Waits);
                    match step.what {
                        StepIs::Waits if runs => {
                            let (at, ..) = says.expect("the computer says so now");
                            assert_eq!(on, Some(*at));
                            if step.note == Some(StepNote::NotConnected) {
                                self.reaches("a wait for one that is silent");
                            }
                        }
                        StepIs::HandsOver if runs => {
                            let (_, _, its) = says.expect("the computer says so now");
                            assert_eq!(on, Some(its.to));
                            self.reaches("handing over");
                        }
                        _ => {}
                    }
                }
            }
            CardState::Moved { .. } => {
                let (at, _, its) = heard.expect("the computer has said it");
                assert_eq!(its.step, "released");
                assert_ne!(on, Some(at), "it has come back");
                assert!(on.is_none_or(|on| on == its.to), "it has moved on");
                self.reaches("moved");
            }
            CardState::Stopped { .. } => {
                let (at, _, its) = heard.expect("the computer has said it");
                assert_eq!(its.step, "aborted");
                assert!(on.is_none_or(|on| on == at), "it's somewhere else");
                self.reaches("stopped, and it stays");
            }
            CardState::StopIsStuck { .. } => panic!("nothing gets stuck here"),
        }
    }

    /// Nothing goes wrong any more, and after a while the page is right.
    fn calms_down(&mut self) {
        self.is_calm = true;
        self.phone.opens();
        for _ in 0..8 {
            for at in 0..3 {
                self.machines[at].off_until = 0;
                if at < PAIRED && self.machines[at].session.is_none() {
                    self.has_a_session(at);
                }
                self.tells(at);
            }
            self.tells_everything();
            self.passes(MINUTE);
        }
        let page = self.phone.page();
        assert!(!matches!(
            page.start.as_ref().map(|its| &its.state),
            Some(StartState::Underway | StartState::InDoubt)
        ));
        let open = self.machines.iter().enumerate();
        let mut open = open.flat_map(|(at, its)| its.moves.iter().map(move |one| (at, one)));
        let open = open.find(|(_, its)| !its.is_over());
        match open {
            Some((from, its)) => {
                let card = page.card.expect("something moves");
                assert_eq!((&*card.cut, page.row), (its.cut.as_str(), None));
                let CardState::Moves { steps, stop, stuck } = card.state else {
                    panic!("it still moves");
                };
                let can_ask = from < PAIRED && its.to < PAIRED;
                assert_eq!(stuck.is_some(), can_ask && its.is_fork, "{its:?}");
                assert_eq!(steps.is_empty(), from >= PAIRED);
                let is_there = self.holder == from && from < PAIRED && !its.is_stopping;
                assert_eq!(stop == Stop::Offered, is_there, "{its:?}");
                self.reaches("right, and it moves");
            }
            None => {
                let is_here = self.holder < PAIRED;
                assert_eq!(page.row.is_some_and(|row| row.can_open), is_here);
                self.reaches("right, and it rests");
            }
        }
        // Each move of this phone comes from a tap of its own.
        let all = self.machines.iter().flat_map(|its| &its.moves);
        let ours: Vec<&str> = all
            .map(|its| its.key.as_str())
            .filter(|key| self.keys.contains(*key))
            .collect();
        let different: BTreeSet<&str> = ours.iter().copied().collect();
        assert_eq!(ours.len(), different.len(), "two moves from one tap");
    }
}

#[test]
fn whatever_happens_one_tap_starts_one_move_and_the_page_says_only_what_the_computers_say() {
    let mut reached: BTreeMap<&str, usize> = BTreeMap::new();
    for seed in 0..700 {
        struct Seed(u64);
        impl Drop for Seed {
            fn drop(&mut self) {
                if std::thread::panicking() {
                    eprintln!("this was life {}", self.0);
                }
            }
        }
        let _seed = Seed(seed);
        let mut world = World::new(seed);
        for _ in 0..200 {
            world.step();
        }
        world.calms_down();
        for (what, count) in world.reached {
            *reached.entry(what).or_default() += count;
        }
    }
    println!("{reached:#?}");
    for what in [
        "started",
        "stopped",
        "lost",
        "the app has ended",
        "a computer is off for an hour",
        "to one that isn't paired",
        "to one that is silent",
        "to one that answers",
        "a button to stop it",
        "too late",
        "a wait for one that is silent",
        "handing over",
        "stuck",
        "moved",
        "stopped, and it stays",
        "right, and it moves",
        "right, and it rests",
    ] {
        let count = reached.get(what).copied().unwrap_or_default();
        assert!(count > 15, "{what}: {count}");
    }
}
