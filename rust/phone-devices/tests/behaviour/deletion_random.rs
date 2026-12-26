//! A random world around the deletion of the account: it's asked for and cancelled on other devices and here, the notices and the
//! answers come late, twice, in the wrong order or not at all, and the app ends at any point.
//!
//! The world knows what the account has really said to this phone. **As long as nobody has said that a deletion is over, it's on the
//! page.** That is looked at after every single event.

use std::collections::{BTreeMap, BTreeSet};

use cortexkit_fed_client::approvals::ApprovalError;
use phone_devices::{
    Action, CallId, Cancelled, DeletionError, DeletionStands, DeletionView, Event, KeptDeletion,
    Mark, Member, Millis, Notice, Private, ReadId, Row, SignIn,
};
use serde_json::json;

use crate::deletion::{cancelled, deletion, deletion_id, view};
use crate::notices::{deletes, over};
use crate::support::{HOUR, MINUTE, OWN, Phone, Random, SECOND, cases, listed, ulid, with};

/// How a deletion really stands at the account.
#[derive(Clone, Debug)]
struct Truth {
    version: u64,
    later: Millis,
    is_over: bool,
}

/// Something on its way.
#[derive(Clone, Debug)]
enum Way {
    /// A reading reaches the account.
    Asks(ReadId),
    /// The wish to cancel reaches the account.
    Cancels(CallId),
    /// A notice, with the number of the deletion that it's about.
    Notice(Notice, u64),
    /// An answer. Behind it, the deletions that the account knew as over when it said so.
    Read(
        ReadId,
        Result<Option<DeletionView>, DeletionError>,
        BTreeSet<u64>,
    ),
    Answer(CallId, Result<DeletionView, DeletionError>),
    Renewed(bool),
}

struct World {
    phone: Phone,
    random: Random,
    truths: BTreeMap<u64, Truth>,
    ways: Vec<(Millis, Way)>,
    notice: u64,
    /// The deletions of which this run of the app has heard, and those of which it has heard that they are over.
    told: BTreeSet<u64>,
    told_over: BTreeSet<u64>,
    kept: Option<KeptDeletion>,
    seen: Vec<Mark>,
    /// Taps on "Cancel deletion", and how often it was sent.
    taps: u32,
    sent: u32,
    is_well: bool,
    reached: BTreeSet<&'static str>,
    log: Vec<String>,
}

fn number_of(id: &str) -> u64 {
    (1..100)
        .find(|number| ulid(*number) == id)
        .expect("one of ours")
}

impl World {
    fn new(case: u64) -> Self {
        let mut world = Self {
            phone: Phone::new(),
            random: Random::new(case),
            truths: BTreeMap::new(),
            ways: Vec::new(),
            notice: 200,
            told: BTreeSet::new(),
            told_over: BTreeSet::new(),
            kept: None,
            seen: Vec::new(),
            taps: 0,
            sent: 0,
            is_well: false,
            reached: BTreeSet::new(),
            log: Vec::new(),
        };
        world.starts();
        world
    }

    fn starts(&mut self) {
        // What the store has is all that this run knows.
        self.told = (self.kept.iter())
            .map(|kept| number_of(&kept.view.deletion_id))
            .collect();
        self.told_over.clear();
        self.does(Event::SignedIn(Member {
            own_device: OWN.to_owned(),
            registration: None,
            seen: self.seen.clone(),
            deletion: self.kept.clone().map(Box::new),
        }));
        self.does(Event::Front);
    }

    fn app_ends(&mut self) {
        self.log.push("the app ends".to_owned());
        self.phone.devices = phone_devices::Devices::new(self.phone.now);
        // What had left the phone may still arrive. Nobody hears what comes of it.
        for (_, way) in std::mem::take(&mut self.ways) {
            match way {
                Way::Cancels(_) if self.random.one_in(2) => {
                    self.account_cancels();
                }
                Way::Notice(..) if self.random.one_in(2) => self.later(way),
                _ => {}
            }
        }
        self.starts();
    }

    fn later(&mut self, way: Way) {
        let delay = match self.is_well {
            true => 100,
            false => *self.random.of(&[50, 200, 900, 4 * SECOND, 25 * SECOND]),
        };
        self.ways.push((self.phone.now.steady + delay, way));
    }

    fn is_lost(&mut self) -> bool {
        !self.is_well && self.random.one_in(4)
    }

    // ---- The account ----

    fn pending(&self) -> Option<u64> {
        let mut all = self.truths.iter();
        all.find(|(_, its)| !its.is_over).map(|(number, _)| *number)
    }

    fn view(&self, number: u64) -> DeletionView {
        let its = &self.truths[&number];
        let value = with(deletion(number), |view| {
            view["state_version"] = json!(its.version.to_string());
            let at: Millis = view["execute_after_ms"].as_str().unwrap().parse().unwrap();
            view["execute_after_ms"] = json!((at + its.later).to_string());
        });
        match its.is_over {
            true => cancelled(value, its.version, "requested"),
            false => view(value),
        }
    }

    fn tells(&mut self, notice: Notice, number: u64) {
        // A notice without a receipt comes again.
        for _ in 0..=self.random.below(2) {
            if !self.is_lost() {
                self.later(Way::Notice(notice.clone(), number));
            }
        }
    }

    fn account_cancels(&mut self) -> Option<u64> {
        let number = self.pending()?;
        let its = self.truths.get_mut(&number).unwrap();
        its.is_over = true;
        its.version += 1;
        let version = its.version;
        self.notice += 1;
        let notice = over(self.notice, &deletion_id(number), "cancelled", version);
        self.tells(notice, number);
        Some(number)
    }

    /// Something happens on another device, or in the account itself.
    fn account_moves(&mut self) {
        match (self.pending(), self.random.below(3)) {
            (None, _) => {
                let number = self.truths.len() as u64 + 1;
                let truth = Truth {
                    version: 1,
                    later: 0,
                    is_over: false,
                };
                self.truths.insert(number, truth);
                self.notice += 1;
                let notice = deletes(self.notice, &self.view(number));
                self.tells(notice, number);
            }
            (Some(number), 0) => {
                // Nothing holds it back any more, so it begins later. No notice says so.
                let its = self.truths.get_mut(&number).unwrap();
                its.version += 1;
                its.later += HOUR;
            }
            (Some(_), _) => {
                self.account_cancels();
            }
        }
        self.log.push(format!("the account has {:?}", self.truths));
    }

    fn goes(&mut self, way: Way) {
        match way {
            Way::Asks(number) => {
                let end = if self.is_lost() {
                    Err(match self.random.below(3) {
                        0 => DeletionError::Refused { status: 401 },
                        _ => DeletionError::Transport,
                    })
                } else {
                    // The last one that was cancelled is named for a while.
                    let named = self.pending().or(self.truths.keys().last().copied());
                    let named =
                        named.filter(|named| !self.truths[named].is_over || !self.random.one_in(3));
                    Ok(named.map(|named| self.view(named)))
                };
                let over = self.truths.iter().filter(|(_, its)| its.is_over);
                let over = over.map(|(number, _)| *number).collect();
                self.later(Way::Read(number, end, over));
            }
            Way::Cancels(call) => {
                let arrives = !self.is_lost();
                let end = if arrives && self.random.one_in(8) && !self.is_well {
                    Err(DeletionError::Refused { status: 401 })
                } else if arrives {
                    match self.account_cancels() {
                        Some(number) => Ok(self.view(number)),
                        None => Err(DeletionError::DeletionNotFound),
                    }
                } else {
                    Err(DeletionError::Transport)
                };
                let end = if self.is_lost() {
                    Err(DeletionError::Transport)
                } else {
                    end
                };
                // Sometimes no answer comes at all.
                if self.is_well || !self.random.one_in(10) {
                    self.later(Way::Answer(call, end));
                }
            }
            Way::Notice(notice, number) => {
                let mark = notice.mark();
                let is_known =
                    |seen: &Mark| seen.notice_id == mark.notice_id && seen.version >= mark.version;
                if !self.seen.iter().any(is_known) {
                    let is_over = notice == over_again(&notice, number);
                    if is_over {
                        self.told_over.insert(number);
                    }
                    self.told.insert(number);
                }
                self.does(Event::Notice(notice));
            }
            Way::Read(number, end, over) => {
                let is_ok = end.is_ok();
                if let Ok(Some(view)) = &end {
                    self.told.insert(number_of(&view.deletion_id));
                }
                if is_ok {
                    self.told_over.extend(over);
                }
                let lists = match self.is_lost() {
                    true => Err(ApprovalError::Transport),
                    false => Ok(listed(&[])),
                };
                self.does(Event::Read(number, Private(lists), Box::new(end)));
            }
            Way::Answer(call, end) => {
                if let Ok(view) = &end {
                    self.told_over.insert(number_of(&view.deletion_id));
                }
                self.does(Event::DeletionAnswered(call, end));
            }
            Way::Renewed(is_new) => self.does(Event::Renewed(is_new)),
        }
    }

    // ---- The phone ----

    fn does(&mut self, event: Event) {
        self.log
            .push(format!("{} {event:?}", self.phone.now.steady));
        for action in self.phone.does(event) {
            self.log.push(format!("    {action:?}"));
            match action {
                Action::Read(number) => self.later(Way::Asks(number)),
                Action::Renew => {
                    let is_new = !self.is_lost();
                    self.later(Way::Renewed(is_new));
                }
                Action::CancelDeletion(call) => {
                    self.sent += 1;
                    self.later(Way::Cancels(call));
                }
                Action::KeepDeletion(kept) => self.kept = kept.map(|kept| *kept),
                Action::Confirm(mark) => self.seen.push(mark),
                Action::ClearAlerts => {
                    assert!(self.phone.devices.section().nothing_waits);
                }
                Action::LookAtKey | Action::Show(_) => {}
                other => panic!("{other:?}"),
            }
        }
        self.check();
    }

    fn check(&mut self) {
        let section = self.phone.devices.section();
        let its = self.phone.devices.deletion();
        // Each wish goes out once, and once more with a new token.
        assert!(self.sent <= 2 * self.taps, "it was sent by itself");
        // The account has only one at a time, so whoever has told of a later one has said that all before it are over.
        let waits = self.told.last().copied();
        let waits = waits.filter(|number| !self.told_over.contains(number));
        let shown = its.as_ref().map(|its| number_of(&its.id.id));
        let is_shown = section.rows.contains(&Row::Deletion);
        if let Some(number) = waits {
            assert_eq!(shown, Some(number), "nobody has said that it's over");
            assert!(is_shown && section.count == 1 && !section.nothing_waits);
            let kept = self.kept.as_ref().expect("the store has it");
            assert_eq!(number_of(&kept.view.deletion_id), number);
        }
        let Some(its) = its else {
            return;
        };
        assert_eq!(its.sign_in, SignIn::Email);
        if let DeletionStands::Cancelled(by) = its.stands {
            let number = shown.unwrap();
            assert!(self.truths[&number].is_over, "it isn't true");
            assert!(!is_shown);
            self.reached.insert(match by {
                Cancelled::ByThisPhone => "here",
                Cancelled::Already => "already",
                Cancelled::Elsewhere => "elsewhere",
                Cancelled::OnlyAdmin => unreachable!("not in this world"),
            });
            if by != Cancelled::Elsewhere {
                assert!(self.taps > 0, "the person hasn't done anything");
            }
        }
        if its.stands == DeletionStands::Unsure {
            self.reached.insert("unsure");
        }
        if its.starts.is_none() {
            self.reached.insert("without a time");
        }
    }

    fn passes(&mut self, span: Millis) {
        let end = self.phone.now.steady + span;
        let mut turns = 0;
        loop {
            turns += 1;
            assert!(turns < 10_000, "it runs in a circle");
            let wake = self.phone.devices.wake_at().filter(|at| *at <= end);
            let way = (self.ways.iter().enumerate())
                .min_by_key(|(place, (at, _))| (*at, *place))
                .map(|(place, (at, _))| (*at, place))
                .filter(|(at, _)| *at <= end);
            match (way, wake) {
                (Some((at, place)), wake) if wake.is_none_or(|wake| at <= wake) => {
                    self.phone.waits((at - self.phone.now.steady).max(0));
                    let (_, way) = self.ways.remove(place);
                    self.goes(way);
                }
                (_, Some(at)) => {
                    self.phone.waits((at - self.phone.now.steady).max(0));
                    self.does(Event::Tick);
                }
                (_, None) => break,
            }
        }
        self.phone.waits(end - self.phone.now.steady);
    }

    fn step(&mut self) {
        match self.random.below(12) {
            0..=2 => self.account_moves(),
            3 | 4 => {
                // The one on the page, or one that was there before.
                let shown = self.phone.devices.deletion().map(|its| its.id);
                let old = self.random.one_in(6).then(|| deletion_id(1));
                if let Some(id) = old.or(shown) {
                    self.taps += 1;
                    self.does(Event::CancelDeletion(id));
                }
            }
            5 => self.does(Event::LookAgain),
            6 => self.does(Event::DeletionSeen),
            7 => self.does(Event::AlertTapped),
            8 => {
                self.does(Event::Back);
                let span = *self.random.of(&[SECOND, MINUTE]);
                self.passes(span);
                self.does(Event::Front);
            }
            9 if self.random.one_in(3) => self.app_ends(),
            _ => self.does(Event::BellOpened),
        }
        let span = *self.random.of(&[10, 300, 2 * SECOND, 12 * SECOND, MINUTE]);
        self.passes(span);
    }

    fn gets_well(&mut self) {
        self.log.push("it gets well".to_owned());
        self.is_well = true;
        self.passes(5 * MINUTE);
        self.does(Event::LookAgain);
        self.passes(MINUTE);
        // The reading can be the first to say that one is over, and that is shown until the person has seen it.
        self.does(Event::DeletionSeen);
        let shown = self.phone.devices.deletion();
        let real = self.pending();
        assert_eq!(shown.as_ref().map(|its| number_of(&its.id.id)), real);
        assert_eq!(self.phone.devices.section().nothing_waits, real.is_none());
        assert_eq!(self.kept.is_some(), real.is_some());
        let Some(shown) = shown else {
            return;
        };
        let view = self.view(real.unwrap());
        let at = shown.starts.expect("the account has said it").at;
        assert_eq!(at.to_string(), view.execute_after_ms);
        // It can still be stopped: nothing has got stuck.
        self.taps += 1;
        self.does(Event::CancelDeletion(shown.id));
        self.passes(MINUTE);
        assert_eq!(self.pending(), None);
        let stands = self.phone.devices.deletion().unwrap().stands;
        assert_eq!(stands, DeletionStands::Cancelled(Cancelled::ByThisPhone));
    }
}

/// The notice of the end of this deletion under the same mark, to tell the two kinds of notices apart.
fn over_again(notice: &Notice, number: u64) -> Notice {
    let mark = notice.mark();
    let id = (200..100_000).find(|id| ulid(*id) == mark.notice_id);
    over(id.unwrap(), &deletion_id(number), "cancelled", mark.version)
}

impl Drop for World {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let from = self.log.len().saturating_sub(60);
            eprintln!("{}", self.log[from..].join("\n"));
        }
    }
}

#[test]
fn a_deletion_that_was_told_stays_until_it_is_over() {
    cases(
        "deletion_random::a_deletion_that_was_told_stays_until_it_is_over",
        500,
        |case| {
            let mut world = World::new(case);
            for _ in 0..60 {
                world.step();
            }
            world.gets_well();
        },
    );
}

/// The world must really reach what it is about.
#[test]
fn the_world_of_the_deletion_is_lively() {
    let mut reached = BTreeSet::new();
    for case in 0..60 {
        let mut world = World::new(case);
        for _ in 0..60 {
            world.step();
        }
        reached.append(&mut world.reached);
    }
    let all = ["already", "elsewhere", "here", "unsure", "without a time"];
    assert_eq!(Vec::from_iter(reached), all);
}
