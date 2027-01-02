//! Random lives of several computers that are updated with one press: answers that come late, twice or never, connections that break, plans that
//! change, refusals, updates that somebody else begins, computers that are unpaired, a storage that is full, a phone that lies in a pocket for
//! ten minutes, and an app that ends at any step.

use std::collections::{BTreeMap, BTreeSet};

use phone_computers::{
    At, Became, Came, ChangeId, Event, OnUpdate, QuestionId, Signed, UpdatesAll, What,
};
use phone_views::{ComputerKey, Millis};

use crate::home::{Ends, Home, ME, Service, has_confirmed, holds_no_secret, start_of};
use crate::lives::Dice;
use crate::phone::{MINUTE, REAL, SECOND, Sent, key};

const NAMES: [&str; 3] = ["Ash", "Birch", "Cedar"];

/// What is on its way back from a computer.
enum Back {
    Said(QuestionId, Result<Vec<u8>, &'static str>),
    Became(ChangeId, Result<Vec<u8>, &'static str>),
}

/// What a press with this number signs: each ticked computer with the plan that it had told of.
type Shown = Vec<(ComputerKey, String)>;

#[derive(Clone, Copy, Default)]
struct Heard {
    /// Only an answer to a later question counts.
    after: u64,
    /// It has told of itself.
    is_current: bool,
    /// When it has told of itself last, or since when nobody knows anything.
    since: Millis,
}

struct Life {
    dice: Dice,
    home: Home,
    back: Vec<Back>,
    /// The plan in the last answer that the phone has had of each computer.
    plans: BTreeMap<ComputerKey, String>,
    /// What the sheet showed, by its number.
    shown: BTreeMap<u64, Shown>,
    /// Computers past which the person has gone. The next one may begin although they're at work.
    past: BTreeSet<&'static str>,
    /// Those that were unpaired in the middle of their update. Nobody can know how they are, and a new run may begin all the same.
    lost: BTreeSet<&'static str>,
    /// Those that were unpaired since the person has confirmed them. They count as missing in that run, also when they're paired again.
    unpaired: BTreeSet<&'static str>,
    /// When the person has confirmed each of them last.
    confirmed_at: BTreeMap<&'static str, Millis>,
    /// What is known of each of them since the app came to the front, and in its session.
    heard: BTreeMap<&'static str, Heard>,
    is_open: bool,
    is_in_front: bool,
    /// What the person has signed, and since when it can't be used any more.
    confirmed: BTreeMap<ComputerKey, BTreeSet<String>>,
    runs: u32,
}

impl Life {
    fn new(seed: u64) -> Self {
        let mut life = Self {
            dice: Dice(seed),
            home: Home::new(&NAMES),
            back: Vec::new(),
            plans: BTreeMap::new(),
            shown: BTreeMap::new(),
            past: BTreeSet::new(),
            lost: BTreeSet::new(),
            unpaired: BTreeSet::new(),
            confirmed_at: BTreeMap::new(),
            heard: BTreeMap::new(),
            is_open: true,
            is_in_front: true,
            confirmed: BTreeMap::new(),
            runs: 0,
        };
        for one in &life.home.all {
            life.plans.insert(key(one.name), one.plan());
            let heard = Heard {
                is_current: true,
                since: life.home.phone.now,
                ..Heard::default()
            };
            life.heard.insert(one.name, heard);
        }
        if life.dice.once_in(3) {
            let name = NAMES[life.dice.below(NAMES.len())];
            life.home.at(name).requires_permission();
            life.home.phone.hears(Event::Pulled);
            life.home.answers_all();
        }
        life
    }

    fn service(&mut self, computer: &ComputerKey) -> &mut Service {
        let its = (self.home.all.iter_mut()).find(|one| key(one.name) == *computer);
        its.expect("it's paired")
    }

    fn step(&mut self) {
        let name = NAMES[self.dice.below(NAMES.len())];
        match self.dice.below(46) {
            0 if !self.home.at(name).is_paired => {
                self.home.at(name).is_paired = true;
                self.home.at(name).pairing += 1;
                self.comes(name);
            }
            0 if self.home.at(name).session.is_none() => self.comes(name),
            0 if self.dice.once_in(4) => {
                self.back.retain(|back| !matches!(back, Back::Said(..)));
                self.home.at(name).is_looked_for = self.dice.once_in(2);
                self.home.goes(name);
            }
            42 if self.home.at(name).is_looked_for => {
                self.home.at(name).is_looked_for = false;
                self.home.facts();
            }
            42 if self.dice.once_in(40) && self.home.at(name).is_paired => self.unpairs(name),
            45 if self.dice.once_in(3) => {
                let its = self.home.at(name);
                its.newer = Some(its.updates + 1);
            }
            43 if self.dice.once_in(30) && !self.home.at(name).is_at_work() => {
                self.home.at(name).begins_by_itself();
            }
            44 if self.home.at(name).standing == "waits" => {
                self.home.at(name).standing = if self.dice.once_in(4) {
                    "not_listed"
                } else {
                    "counts"
                };
            }
            1 => {
                let is_rare = self.dice.once_in(6);
                let its = self.home.at(name);
                if !its.is_at_work() && (its.updates == 0 || is_rare) {
                    let number = its.updates + 1;
                    its.finds_updates(number);
                }
            }
            2..=4 => self.an_update_goes_on(name),
            5..=8 | 24..=26 => self.a_question_arrives(),
            9..=12 => self.a_change_arrives(),
            13..=15 | 27..=31 => self.something_comes_back(),
            16 => {
                let span = match self.dice.below(40) {
                    0 => 40 * MINUTE,
                    1 | 2 => 6 * MINUTE,
                    3..=9 => MINUTE,
                    10..=19 => 12 * SECOND,
                    _ => 3 * SECOND,
                };
                self.goes_on(span);
            }
            17 if self.dice.once_in(12) => self.the_app_ends(),
            18 if !self.is_in_front || self.dice.once_in(6) => {
                self.is_in_front = !self.is_in_front;
                let is_in_front = self.is_in_front;
                if is_in_front && self.dice.once_in(3) {
                    self.goes_on(10 * MINUTE);
                }
                if is_in_front {
                    self.nobody_has_told();
                }
                self.home.phone.hears(Event::InFront(is_in_front));
            }
            19 if self.dice.once_in(6) => {
                let event = match self.dice.below(4) {
                    0 => Event::Pulled,
                    1 => Event::Locked,
                    2 => Event::Closed,
                    _ => Event::Comes(At::List),
                };
                self.is_open &= event != Event::Closed;
                self.home.phone.hears(event);
            }
            20 => {
                let is_full = &mut self.home.phone.is_full;
                *is_full = !*is_full && self.dice.once_in(8);
            }
            _ => self.the_person_does_something(),
        }
        self.holds();
    }

    /// From now on, only a new answer says how this computer is.
    fn forgets(&mut self, name: &'static str) {
        let heard = Heard {
            after: self.home.phone.last_question,
            is_current: false,
            since: self.home.phone.now,
        };
        self.heard.insert(name, heard);
    }

    fn nobody_has_told(&mut self) {
        NAMES.iter().for_each(|name| self.forgets(name));
    }

    fn comes(&mut self, name: &'static str) {
        self.forgets(name);
        self.home.at(name).is_looked_for = false;
        self.home.comes(name);
    }

    fn unpairs(&mut self, name: &'static str) {
        self.back.retain(|back| !matches!(back, Back::Said(..)));
        self.home.goes(name);
        self.unpaired.insert(name);
        self.home.at(name).is_paired = false;
        self.home.at(name).kept = None;
        self.home.phone.kept.remove(&key(name));
        self.home.facts();
        if self.home.at(name).is_at_work() {
            self.lost.insert(name);
        }
    }

    fn an_update_goes_on(&mut self, name: &'static str) {
        let now = self.home.phone.now;
        let how = match self.dice.below(10) {
            0 => Ends::Worse,
            1 => Ends::Failed,
            2 => Ends::NothingChanged,
            _ => Ends::Well,
        };
        let its = self.home.at(name);
        if its.is_at_work() && its.update.as_ref().is_some_and(|one| one.shows_at <= now) {
            its.ends(how);
            self.past.remove(name);
            self.lost.remove(name);
        }
    }

    fn goes_on(&mut self, span: Millis) {
        let phone = &mut self.home.phone;
        let until = phone.now + span;
        while let Some(at) = phone.rules.wake_at().filter(|at| *at <= until) {
            assert!(at > phone.now, "it names a moment that has passed");
            phone.now = at;
            phone.hears(Event::Tick);
        }
        phone.now = until;
        phone.hears(Event::Tick);
    }

    fn a_question_arrives(&mut self) {
        let waiting: Vec<_> = (self.home.phone.out.iter())
            .filter(|(id, ..)| {
                let mut back = self.back.iter();
                !back.any(|back| matches!(back, Back::Said(one, _) if one == id))
            })
            .cloned()
            .collect();
        if waiting.is_empty() {
            return;
        }
        let (id, computer, what) = waiting[self.dice.below(waiting.len())].clone();
        let now = self.home.phone.now;
        let main = self.home.says_main();
        let its = self.service(&computer);
        let answer = match what {
            What::Itself => Ok(its.says(now)),
            What::Standing => Ok(its.says_who_counts()),
            What::Main => Ok(main),
            What::Notes(_) => Err("no_update"),
        };
        let answer = match self.dice.below(12) {
            0 => Err("not_ready"),
            _ => answer,
        };
        self.back.push(Back::Said(id, answer));
    }

    fn a_change_arrives(&mut self) {
        let waiting: Vec<_> = (self.home.phone.changes.iter())
            .filter(|(id, ..)| {
                let mut back = self.back.iter();
                !back.any(|back| matches!(back, Back::Became(one, _) if one == id))
            })
            .cloned()
            .collect();
        if waiting.is_empty() {
            return;
        }
        let (id, computer, sent, is_refused) = waiting[self.dice.below(waiting.len())].clone();
        if is_refused {
            return (self.home).change_ends(id, Became::NotStored { is_full: true });
        }
        let time = self.home.phone.time();
        let now = self.home.phone.now;
        let session = self.home.phone.rules.may_leave(id, time);
        if session.is_none() || session != self.service(&computer).session {
            return self.home.change_ends(id, Became::NotSent);
        }
        assert!(self.is_in_front, "nothing leaves from the back");
        // A computer that has taken the start already answers the same one the same way.
        let refuses = !self.service(&computer).is_at_work() && self.dice.once_in(25);
        let takes = [0, 0, 5 * SECOND, 55 * SECOND][self.dice.below(4)];
        let answer = match &sent {
            _ if refuses => Err(["not_ready", "not_detached", "no_room"][self.dice.below(3)]),
            Sent::Accept { signed, plan } => {
                let (signs, issued) = self.home.phone.signed[signed].clone();
                let id = *signed;
                assert!(has_confirmed(&self.home.phone, computer.as_str(), plan));
                let its = self.service(&computer);
                let answer = its.accepts((id, &signs, issued), plan, now);
                assert_ne!(answer, Err("bad_approval"));
                answer
            }
            Sent::Start { plan } => self.begins(&computer, plan, takes),
        };
        self.back.push(Back::Became(id, answer));
    }

    /// **No two at a time,** unless the person has said so, and only what they have signed.
    fn begins(
        &mut self,
        computer: &ComputerKey,
        plan: &str,
        takes: Millis,
    ) -> Result<Vec<u8>, &'static str> {
        let phone = &self.home.phone;
        assert_eq!(
            start_of(phone, computer.as_str()).as_deref(),
            Some("under_way")
        );
        assert!(
            (self.confirmed.get(computer)).is_some_and(|plans| plans.contains(plan)),
            "nobody has signed that"
        );
        // Once a computer of the run was unpaired, nothing new begins. Only a start that may have been lost goes out once more, and for that one nobody
        // has to know how the others are.
        let mut unpaired = self.unpaired.iter();
        let is_followed = unpaired.any(|name| start_of(phone, name).is_some());
        for other in &self.home.all {
            // It was unpaired right after its start, and paired again before the phone could learn from it that it has begun: what it has said before that
            // counts for a while.
            let is_hidden =
                self.lost.contains(other.name) && !other.shows_work(phone.now - 3 * MINUTE);
            assert!(
                key(other.name) == *computer
                    || !other.is_at_work_for_me()
                    || self.past.contains(other.name)
                    || is_hidden,
                "{} is at work, and {computer} begins",
                other.name
            );
            // What a computer of the run has said before the phone lay in the pocket doesn't count.
            let heard = self.heard[other.name];
            let is_in_the_run = start_of(phone, other.name).is_some();
            assert!(
                !is_in_the_run
                    || is_followed
                    || other.session.is_none()
                    || heard.is_current
                    || phone.now - heard.since >= 3 * MINUTE,
                "nobody knows how {} is now, and {computer} begins",
                other.name
            );
        }
        let now = phone.now;
        let its = self.service(computer);
        let before = its.begun;
        let answer = its.starts(plan, now, takes);
        let has_begun = its.begun > before;
        self.runs += u32::from(has_begun);
        answer
    }

    fn something_comes_back(&mut self) {
        if self.back.is_empty() {
            return;
        }
        let at = self.dice.below(self.back.len());
        let is_lost = self.dice.once_in(8);
        let comes_twice = self.dice.once_in(10);
        match self.back.swap_remove(at) {
            Back::Said(id, answer) => {
                let out = self.home.phone.out.iter().find(|(one, ..)| *one == id);
                let asked = out.map(|(_, computer, what)| (computer.clone(), what.clone()));
                self.home.phone.out.retain(|(one, ..)| *one != id);
                let came = match &answer {
                    _ if is_lost => Came::Nothing,
                    Ok(body) => Came::Answer(body),
                    Err(code) => Came::Refused(code),
                };
                if let (Some((computer, What::Itself)), Came::Answer(body)) = (asked, came) {
                    let body: serde_json::Value = serde_json::from_slice(body).expect("it's JSON");
                    let plan = body["computer"]["updates"]["report"]["plan_digest"].as_str();
                    let name = NAMES.iter().find(|name| key(name) == computer);
                    let heard = name.and_then(|name| self.heard.get_mut(name));
                    let heard = heard.expect("it's one of them");
                    if id.0 > heard.after {
                        (heard.is_current, heard.since) = (true, self.home.phone.now);
                    }
                    self.plans
                        .insert(computer, plan.unwrap_or_default().to_owned());
                }
                self.home.phone.hears(Event::Ended(id, came));
                if comes_twice {
                    self.home.phone.hears(Event::Ended(id, came));
                }
            }
            Back::Became(id, answer) => {
                let became = match &answer {
                    _ if is_lost => Became::NotKnown,
                    Ok(body) => Became::Done(body),
                    Err(code) => Became::Refused(code),
                };
                self.home.change_ends(id, became);
                if comes_twice {
                    self.home.change_ends(id, became);
                }
            }
        }
    }

    /// Without a word. What has left the phone goes on.
    fn the_app_ends(&mut self) {
        self.back.clear();
        let is_kept = !self.dice.once_in(3);
        if self.dice.once_in(2) {
            for name in NAMES {
                let now = REAL + self.home.phone.now;
                let its = self.home.at(name);
                if its.session.take().is_some() {
                    (its.is_looked_for, its.gone_at) = (true, now);
                }
            }
        }
        self.home.ends_and_begins(is_kept);
        self.nobody_has_told();
        // The phone remembers only who is paired. Whoever was paired again is there like all others.
        let still_unpaired = self.home.all.iter().filter(|one| !one.is_paired);
        let still_unpaired: BTreeSet<_> = still_unpaired.map(|one| one.name).collect();
        self.unpaired.retain(|name| still_unpaired.contains(name));
        // The numbers of the questions begin anew, too.
        self.heard.values_mut().for_each(|heard| heard.after = 0);
        self.shown.clear();
        (self.is_open, self.is_in_front) = (false, true);
    }

    fn the_person_does_something(&mut self) {
        if !self.is_in_front {
            return;
        }
        if let Some((id, signs, issued, _)) = self.home.phone.signs.first().cloned() {
            self.home.phone.signs.remove(0);
            let signed = match self.dice.below(6) {
                0 => Signed::Cancelled,
                1 => Signed::NotPossible,
                _ => Signed::Yes,
            };
            if signed == Signed::Yes {
                for one in &signs {
                    let plans = self.confirmed.entry(one.computer.clone()).or_default();
                    plans.insert(one.plan.clone());
                }
                let names = signs.iter().map(|one| one.computer.clone());
                let names: Vec<_> = names.collect();
                self.home.phone.signed.insert(id, (signs, issued));
                self.home.phone.hears(Event::Signed(id, signed));
                return self.was_confirmed(&names);
            }
            return self.home.phone.hears(Event::Signed(id, signed));
        }
        if !self.is_open || self.dice.once_in(10) {
            self.is_open = true;
            self.home.phone.hears(Event::Opened);
            return self.home.phone.hears(Event::Comes(At::Updates));
        }
        let Some(page) = self.home.phone.page().updates else {
            return;
        };
        let what = match (&page.sheet, &page.for_all) {
            (Some(sheet), _) => match self.dice.below(8) {
                0 => OnUpdate::Cancels(sheet.id),
                1 | 2 => OnUpdate::Ticks {
                    sheet: sheet.id,
                    computer: key(NAMES[self.dice.below(3)]),
                    is_ticked: self.dice.once_in(2),
                },
                // The finger came down a while ago.
                3 if !self.shown.is_empty() => OnUpdate::Presses {
                    sheet: sheet.id,
                    stamp: *self
                        .shown
                        .keys()
                        .nth(self.dice.below(self.shown.len()))
                        .expect("it's there"),
                },
                _ => OnUpdate::Presses {
                    sheet: sheet.id,
                    stamp: sheet.stamp,
                },
            },
            (
                None,
                UpdatesAll::AsksToGoOn {
                    about, then, stamp, ..
                },
            ) => {
                let its = NAMES.iter().find(|name| key(name) == *about);
                self.past.insert(its.expect("it's paired"));
                OnUpdate::GoesOn {
                    about: about.clone(),
                    then: then.clone(),
                    stamp: *stamp,
                }
            }
            (None, UpdatesAll::Offered { .. } | UpdatesAll::AsksAgain { .. }) => OnUpdate::Opens,
            (None, UpdatesAll::Nothing | UpdatesAll::GoesOn { .. }) => return,
        };
        let pressed = match &what {
            OnUpdate::Presses { stamp, .. } => Some(*stamp),
            _ => None,
        };
        let before = self.home.phone.signs.len();
        self.home.does(what);
        if self.home.phone.signs.len() > before {
            let (_, signs, issued, _) = &self.home.phone.signs[before];
            let signs: Shown = (signs.iter())
                .map(|one| (one.computer.clone(), one.plan.clone()))
                .collect();
            let stamp = pressed.expect("only a press leads to a check");
            assert_eq!(Some(&signs), self.shown.get(&stamp));
            assert_eq!(*issued, REAL + self.home.phone.now);
        }
    }

    /// A new run can begin beside a computer that's still at work only when nobody can learn anything of that one any more.
    fn was_confirmed(&mut self, names: &[ComputerKey]) {
        let phone = &self.home.phone;
        for one in &self.home.all {
            let is_forgotten = start_of(phone, one.name).is_none() && phone.run.is_some();
            if one.is_at_work_for_me() && is_forgotten && !self.past.contains(one.name) {
                // Nothing stands there for one that was confirmed while the storage was full.
                let confirmed_at = self.confirmed_at.get(one.name);
                let is_old = confirmed_at.is_some_and(|at| phone.now - at >= 180 * MINUTE);
                let is_lost = self.lost.contains(one.name);
                assert!(is_lost || is_old, "the run has forgotten {}", one.name);
                self.past.insert(one.name);
            }
        }
        for name in NAMES {
            if names.contains(&key(name)) && start_of(phone, name).is_some() {
                self.confirmed_at.insert(name, phone.now);
                self.unpaired.remove(name);
            }
        }
    }

    /// What is true after each step.
    fn holds(&mut self) {
        holds_no_secret(&self.home.phone);
        let page = self.home.phone.page();
        let Some(sheet) = page.updates.and_then(|page| page.sheet) else {
            return;
        };
        let ticked = sheet.computers.iter().filter(|one| one.is_ticked);
        let shows: Shown = ticked
            .map(|one| {
                assert!(one.can_be_ticked || sheet.is_checking);
                (one.computer.clone(), self.plans[&one.computer].clone())
            })
            .collect();
        if sheet.is_checking {
            return;
        }
        // The same number never stands for something else.
        let first = self.shown.entry(sheet.stamp).or_insert(shows.clone());
        assert_eq!(*first, shows);
    }

    /// Everybody is there and answers, and the person says yes to everything. Then every computer is updated in the end.
    fn comes_to_rest(&mut self) {
        self.back.clear();
        self.home.silent.clear();
        self.home.phone.is_full = false;
        for name in NAMES {
            self.home.at(name).is_looked_for = false;
            self.home.at(name).is_paired = true;
            self.home.at(name).standing = "counts";
            self.home.goes(name);
            // Also one that has refused to begin and keeps its yes: nothing would go on there.
            if !self.home.at(name).is_at_work() {
                self.home.at(name).finds_updates(77);
            }
            self.home.comes(name);
        }
        self.is_in_front = true;
        self.home.phone.hears(Event::InFront(true));
        self.home.opens();
        // A permission request can outlive the signed bytes. Give it time to expire and then confirm again.
        for _ in 0..35 {
            self.home.waits(20 * SECOND);
            let now = self.home.phone.now;
            for name in NAMES {
                let its = self.home.at(name);
                if its.is_at_work() && its.update.as_ref().is_some_and(|one| one.shows_at <= now) {
                    its.ends(Ends::Well);
                }
            }
            self.home.phone.hears(Event::Pulled);
            self.home.answers_all();
            let page = self.home.page();
            match page.for_all {
                UpdatesAll::AsksToGoOn {
                    about, then, stamp, ..
                } => {
                    self.home.does(OnUpdate::GoesOn { about, then, stamp });
                }
                UpdatesAll::Offered { .. } | UpdatesAll::AsksAgain { .. } => {
                    if let Some(sheet) = page.sheet {
                        self.home.does(OnUpdate::Cancels(sheet.id));
                    }
                    self.home.phone.signs.clear();
                    self.home.confirms();
                }
                UpdatesAll::Nothing | UpdatesAll::GoesOn { .. } => {}
            }
            self.home.answers_all();
        }
        let page = self.home.page();
        assert!(
            !matches!(page.for_all, UpdatesAll::GoesOn { .. }),
            "{:?}",
            self.home.lines()
        );
        // For one alone there's no button.
        let left = self.home.all.iter().filter(|one| one.updates > 0).count();
        assert!(left <= 1, "{:?}", self.home.lines());
        assert_eq!(self.home.phone.run, None);
        assert_eq!(ME.len(), 32);
    }
}

#[test]
fn no_life_updates_two_at_once_or_what_nobody_has_signed() {
    let mut runs = 0;
    let mut permission_questions = 0;
    let lives = std::env::var("ALFONSO_UPDATE_LIVES")
        .map_or(280, |count| count.parse().expect("number of lives"));
    for seed in 0..lives {
        let life = std::panic::catch_unwind(|| {
            let mut life = Life::new(seed);
            for _ in 0..500 {
                life.step();
            }
            life.comes_to_rest();
            life.home.phone.said.clear();
            let asked = life
                .home
                .all
                .iter()
                .map(|one| one.allowance_questions)
                .sum::<u32>();
            (life.runs, asked)
        });
        match life {
            Ok((its, asked)) => {
                runs += its;
                permission_questions += asked;
            }
            Err(_) => panic!("life {seed} has broken a promise, see above for its last steps"),
        }
    }
    assert!(runs > 300, "only {runs} updates have begun");
    assert!(permission_questions > 0, "no computer asked for permission");
}
