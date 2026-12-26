//! What waits leaves the phone while the app is closed. Android starts it for that, with nobody in front of it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use phone_core::chat_outbox::State;
use phone_core::phone_changes::Owed;
use phone_core::phone_notes::Writes;
use phone_core::{ComputerKey, End, Kind, Millis, OnCall, OnMessage, Signal, Stage, Waits};

use crate::calling::{on_a_call, talks_on, with_calls};
use crate::changing::Manner;
use crate::computer::Service;
use crate::noting::at_a_document;
use crate::support::{HOUR, MINUTE, SECOND, cases};
use crate::truth::key_of;
use crate::world::{Conduct, World, at_rest};
use crate::writing::{ends_well, moves, writing};

const KIB: u64 = 1024;

/// Everything that a job may change on a computer.
const LEAVES: [&str; 13] = [
    // A message and its files, and taking one back that waits there.
    "session.enqueue_user_message",
    "session.chat_take_back",
    // A wake belongs to the message, not to a tap that might get repeated.
    "dnd.clear",
    "upload.begin",
    "upload.chunk",
    "upload.finish",
    "upload.abort",
    "upload.place",
    "upload.status",
    "rooms.post",
    "review.create",
    "review.round",
    "realtime.call_ended",
];

impl World {
    fn what_waits(&self) -> Option<&Waits> {
        self.screens.app.as_ref()?.waits.as_ref()
    }

    /// The computers of what waits.
    fn wait_for(&self) -> Vec<ComputerKey> {
        let waits = self
            .what_waits()
            .into_iter()
            .flat_map(|waits| &waits.computers);
        waits.map(|(computer, _)| computer.clone()).collect()
    }

    /// The person puts the phone away, and Android ends the app after a while.
    fn is_swiped_away(&mut self) {
        self.go_back();
        self.run(MINUTE);
        self.end_core();
        self.front = false;
    }

    /// Android begins a job. Gives the command.
    fn job_begins(&mut self) -> u64 {
        if !self.has_a_core() {
            self.front = false;
            self.open();
        }
        self.forget_the_past();
        self.sequences.clear();
        self.job_since = Some(self.now());
        self.command(Kind::SendWhatWaits)
    }

    fn has_ended(&self, job: u64) -> bool {
        self.screens.ends.contains_key(&job)
    }

    /// Android begins a job and lets it work to its end, or takes the time back after `cut`. Gives how long it took.
    fn a_job(&mut self, cut: Option<Millis>) -> Millis {
        let began = self.now();
        let job = self.job_begins();
        while !self.has_ended(job) {
            let took = self.now() - began;
            assert!(took <= 4 * MINUTE + SECOND, "it works for too long");
            if cut.is_some_and(|cut| cut <= took) {
                self.signal(Signal::WorkEnds);
                self.run(0);
                assert!(self.has_ended(job), "Android has taken its time back");
                break;
            }
            while !self.screens.smaller.is_empty() {
                self.makes_smaller();
            }
            self.run(500);
        }
        assert_eq!(self.screens.ends[&job], End::Done);
        self.run(0);
        self.job_since = None;
        self.check_that_nothing_else_has_left();
        assert!(!self.account, "the connections are closed");
        self.now() - began
    }

    /// A tap, a yes and a signature are over for the person, and nobody looks at a list.
    fn check_that_nothing_else_has_left(&self) {
        let changes = self.tally.operations.keys();
        let others: Vec<_> = changes
            .filter(|it| !LEAVES.contains(&it.as_str()))
            .collect();
        assert!(others.is_empty(), "{others:?} have left in a job");
        assert!(self.tally.watches.is_empty(), "{:?}", self.tally.watches);
        for operation in self.tally.looks.keys() {
            let is_its = operation == "session.details" || operation.starts_with("review.");
            assert!(is_its, "{operation} was asked in a job");
        }
        let mut seen = BTreeSet::new();
        for (service, session) in &self.read_in {
            let lists = [Service::Fleet, Service::Places];
            assert!(lists.contains(service), "{service:?} was read in a job");
            assert!(seen.insert((*service, *session)), "{service:?} twice");
        }
    }

    fn arrived(&self) -> usize {
        self.writer.views.arrived.len()
    }

    fn goes_to(&mut self, fonso: usize, at: usize) {
        let id = self.writer.fonsos[fonso].clone();
        self.change_truth(|truth| {
            let fonso = truth.fonsos.get_mut(&id).expect("it stays");
            fonso.at = at;
            fonso.epoch += 1;
        });
    }

    fn links_were_made(&self) -> u32 {
        self.tally.links
    }
}

/// The person writes in the subway and puts the phone away. The app is gone when the network is back.
fn wrote_in_the_subway(computers: usize, case: u64) -> World {
    let mut world = writing(computers, 1, case);
    world.lose_network();
    world.sends(0, "I'm late".into(), Vec::new());
    world.run(SECOND);
    world.is_swiped_away();
    world.change_network(0);
    world
}

#[test]
fn a_message_wakes_a_fonso_from_the_closed_app() {
    let mut world = writing(1, 1, 13);
    let key = (0, world.writer.fonsos[0].clone());
    world.lose_network();
    world.run(SECOND);
    world.sends(0, "I'm late".into(), Vec::new());
    world.run(SECOND);
    assert!(world.writer.handoffs.is_empty());
    world.is_swiped_away();
    world.change_truth(|truth| {
        truth.asked.asleep.insert(key.clone(), vec!["person"]);
    });
    world.change_network(0);
    world.a_job(None);
    assert_eq!(world.arrived(), 1);
    assert!(
        world.truth.asked.asleep[&key].is_empty(),
        "{:?}; {:?}",
        world.writer.handoffs,
        world.read_in
    );
    assert_eq!(world.tally.operations.get("dnd.clear"), Some(&1));
}

/// Whoever is in a hurry swipes the app away at once, and then nobody is there who could tell what waits when the half minute is over.
#[test]
fn what_waits_is_told_before_android_can_end_the_app() {
    let mut world = writing(1, 1, 13);
    world.lose_network();
    world.sends(0, "I'm late".into(), Vec::new());
    world.run(SECOND);
    assert_eq!(world.what_waits(), None, "not in front");
    let left = world.real();
    world.go_back();
    world.run(SECOND);
    let waits = world.what_waits().cloned().expect("a job is needed");
    assert_eq!(waits.computers.len(), 1);
    let after = waits.computers[0].1 - left;
    assert_eq!(after, 30 * SECOND, "until then the core does it itself");
    world.end_core();
    world.front = false;
    world.change_network(0);
    world.run(30 * SECOND);
    world.a_job(None);
    assert_eq!((world.arrived(), world.what_waits()), (1, None));

    // What leaves in the half minute needs no job any more.
    world.go_front();
    world.run(MINUTE);
    world.manners.insert(0, Manner::Late(5 * SECOND));
    world.sends(0, "Here I am".into(), Vec::new());
    world.go_back();
    world.run(SECOND);
    assert!(world.what_waits().is_some());
    world.run(10 * SECOND);
    assert_eq!((world.arrived(), world.what_waits()), (2, None));
}

#[test]
fn a_message_from_the_subway_arrives_although_nobody_opens_the_app() {
    let mut world = wrote_in_the_subway(3, 1);
    let took = world.a_job(None);
    assert_eq!(world.arrived(), 1);
    assert_eq!(world.what_waits(), None);
    assert!(took < 5 * SECOND, "{took} ms");
    assert_eq!(world.links_were_made(), 1, "to the one that has the Fonso");
    // Only a computer says where its Fonso is, and nothing else is read.
    assert_eq!(world.read_in.len(), 2);
    world.run(HOUR);
    assert_eq!(world.links_were_made(), 1);
}

/// Kotlin reads what still waits when the reply comes, so it must be there by then. It's fetched before it.
#[test]
fn the_reply_comes_behind_what_still_waits() {
    let mut world = wrote_in_the_subway(1, 2);
    world.open();
    world.run(SECOND);
    assert_eq!(world.wait_for(), [ComputerKey::from(key_of(0).as_str())]);
    let job = world.job_begins();
    while !world.has_ended(job) {
        world.does_one_thing();
        if world.has_ended(job) {
            assert_eq!(world.what_waits(), None);
        }
    }
    assert_eq!(world.arrived(), 1);
}

#[test]
fn a_fonso_that_has_moved_meanwhile_gets_it_in_its_new_place() {
    let mut world = wrote_in_the_subway(3, 3);
    world.goes_to(0, 2);
    world.a_job(None);
    assert_eq!(world.arrived(), 1);
    assert_eq!(world.what_waits(), None);
    assert_eq!(world.links_were_made(), 2, "from the one to the other");
    assert_eq!(world.read_in.len(), 4);
}

/// The lists are right when they are read, and wrong when the message comes.
#[test]
fn a_fonso_that_moves_in_the_middle_of_a_job_gets_it_in_the_next_one() {
    let mut world = wrote_in_the_subway(2, 4);
    world.delay = SECOND;
    let job = world.job_begins();
    let prompts = |world: &World| world.flying.values().count();
    while prompts(&world) == 0 {
        world.run(100);
    }
    world.goes_to(0, 1);
    while !world.has_ended(job) {
        world.run(500);
    }
    world.job_since = None;
    assert_eq!(world.arrived(), 0);
    let waits = world.what_waits().cloned();
    assert!(waits.is_some());
    world.a_job(None);
    assert_eq!(world.arrived(), 1);
    assert_eq!(world.what_waits(), None);
}

/// It could do nothing, so nothing is new, and Android's own growing pauses go on.
#[test]
fn a_computer_that_is_off_ends_the_job_after_forty_seconds_and_is_no_news() {
    let mut world = wrote_in_the_subway(2, 5);
    world.vanish(0, 0);
    let took = world.a_job(None);
    assert!((40 * SECOND..45 * SECOND).contains(&took), "{took} ms");
    let waits = world.what_waits().cloned().expect("it still waits");
    assert_eq!(waits.computers.len(), 1);
    for _ in 0..3 {
        world.run(10 * MINUTE);
        world.a_job(None);
        assert_eq!(world.what_waits(), Some(&waits), "not even another time");
    }
    world.come_back(0);
    world.a_job(None);
    assert_eq!((world.arrived(), world.what_waits()), (1, None));
}

/// The computer is there and says nothing to anything. The library knows only after half a minute that a message is lost.
#[test]
fn no_job_works_longer_than_four_minutes() {
    let mut world = wrote_in_the_subway(1, 6);
    world.manners.insert(0, Manner::Vanishes);
    let took = world.a_job(None);
    assert!(
        (4 * MINUTE..=4 * MINUTE + SECOND).contains(&took),
        "{took} ms"
    );
    assert!(world.what_waits().is_some());
    world.manners.clear();
    world.a_job(None);
    assert_eq!((world.arrived(), world.what_waits()), (1, None));
}

/// A list that doesn't come in the ordinary time is no reason to stay awake. Until then nothing goes to its computer, and what needs no
/// list goes behind it.
#[test]
fn a_computer_that_does_not_say_where_the_fonso_is_ends_the_job() {
    let mut world = writing(1, 1, 7);
    world.vanish(0, 0);
    world.sends(0, "I'm late".into(), Vec::new());
    world.post(0, "rm_1");
    world.run(SECOND);
    world.is_swiped_away();
    world.come_back(0);
    world.behave(0, Service::Places, Conduct::Hangs);
    let began = world.now();
    let job = world.job_begins();
    world.run(18 * SECOND);
    assert_eq!(world.read_in.len(), 2);
    assert!(world.tally.operations.is_empty(), "not before the lists");
    while !world.has_ended(job) {
        world.run(500);
    }
    world.job_since = None;
    let took = world.now() - began;
    assert!((20 * SECOND..25 * SECOND).contains(&took), "{took} ms");
    assert_eq!(world.truth.asked.posts.len(), 1);
    assert_eq!((world.arrived(), world.read_in.len()), (0, 2));
    assert_eq!(world.wait_for().len(), 1);
}

#[test]
fn android_can_take_its_time_back_in_the_middle_of_a_photo() {
    let mut world = writing(1, 1, 8);
    world.delay = SECOND;
    let photo = world.attaches(0, 900 * KIB, true);
    world.run(3 * SECOND);
    world.vanish(0, 0);
    world.sends(0, "Look".into(), vec![photo]);
    world.run(SECOND);
    world.is_swiped_away();
    world.come_back(0);
    let took = world.a_job(Some(12 * SECOND));
    assert!(took < 13 * SECOND);
    assert!(!world.tally.pieces.is_empty(), "it was in the middle");
    assert!(world.what_waits().is_some());
    // The process can live on, or not.
    world.end_core();
    world.a_job(None);
    assert!(
        !world.tally.operations.contains_key("upload.begin"),
        "it goes on"
    );
    assert_eq!((world.arrived(), world.what_waits()), (1, None));
}

/// What the person has tapped is over for them, and what is only owed can wait. In front it leaves over the session of the job.
#[test]
fn whatever_else_there_is_waits_for_the_person() {
    let mut world = writing(1, 1, 9);
    world.vanish(0, 0);
    world.owe(0, Owed::NoticeRead { notice: 7 });
    world.post(0, "rm_1");
    world.sends(0, "I'm late".into(), Vec::new());
    world.run(SECOND);
    world.is_swiped_away();
    world.come_back(0);
    world.a_job(None);
    assert_eq!(world.arrived(), 1);
    assert_eq!(world.truth.asked.posts.len(), 1);

    world.manners.insert(0, Manner::Vanishes);
    world.go_front();
    world.run(MINUTE);
    world.manners.clear();
    assert!(world.tally.operations.contains_key("notice.read"));
}

/// The person comes in the middle of a job. Its connection is as good as any, and everything goes over it now.
#[test]
fn a_person_who_comes_back_ends_the_job_and_finds_the_computer_connected() {
    let mut world = writing(1, 1, 10);
    world.vanish(0, 0);
    world.owe(0, Owed::NoticeRead { notice: 7 });
    world.sends(0, "I'm late".into(), Vec::new());
    world.run(SECOND);
    world.is_swiped_away();
    world.come_back(0);
    world.manners.insert(0, Manner::Slow(20 * SECOND));
    let job = world.job_begins();
    world.run(5 * SECOND);
    assert!(!world.has_ended(job));
    assert!(!world.tally.operations.contains_key("notice.read"));
    world.job_since = None;
    world.go_front();
    world.run(0);
    assert!(world.has_ended(job));
    assert_eq!(world.what_waits(), None);
    world.run(MINUTE);
    assert!(world.tally.operations.contains_key("notice.read"));
    assert_eq!(world.links_were_made(), 1, "it's still the same");
    assert_eq!(world.arrived(), 1);
    world.check_pages();
}

/// It begins where the half minute ends, and it's no second way beside it.
#[test]
fn a_job_that_comes_in_the_half_minute_does_the_same_work() {
    let mut world = writing(1, 1, 11);
    world.manners.insert(0, Manner::Slow(50 * SECOND));
    world.sends(0, "I'm late".into(), Vec::new());
    world.go_back();
    world.run(5 * SECOND);
    let job = world.job_begins();
    world.run(24 * SECOND);
    assert!(!world.has_ended(job));
    assert_eq!(world.links_were_made(), 0, "they are all there");
    world.run(MINUTE);
    assert!(world.has_ended(job));
    world.job_since = None;
    assert_eq!((world.arrived(), world.what_waits()), (1, None));
    assert_eq!(world.links_were_made(), 0, "it never went");
    assert!(!world.account);

    // Without anything that waits it's over at once.
    world.manners.clear();
    world.go_front();
    world.run(MINUTE);
    world.go_back();
    world.run(SECOND);
    let job = world.job_begins();
    world.run(0);
    assert!(world.has_ended(job));
    assert!(world.account, "the half minute stays as it is");
    world.job_since = None;
}

#[test]
fn a_set_of_notes_arrives_in_a_job() {
    let (mut world, _) = at_a_document();
    world.vanish(0, 0);
    world.writes_a_note(Writes::Comment, phone_core::Selected::Whole);
    world.sends_the_notes();
    world.run(SECOND);
    world.is_swiped_away();
    world.come_back(0);
    world.a_job(None);
    assert_eq!(world.truth.arrived(&world.person.items[0].word), 1);
    assert_eq!(world.what_waits(), None);
}

/// An open call costs money, and its computer has never heard that it's over.
#[test]
fn the_end_of_a_call_arrives_in_a_job() {
    let (mut world, ids) = with_calls(1, 1, false, 12);
    let call = on_a_call(&mut world, &ids[0]);
    world.go_back();
    talks_on(&mut world, 60);
    world.vanish(0, 0);
    world.about_the_call(call, OnCall::HangUp);
    world.run(MINUTE);
    assert_eq!(world.wait_for().len(), 1);
    world.come_back(0);
    world.a_job(None);
    assert_eq!(world.what_waits(), None);
    world.no_call_is_open();
}

#[test]
fn where_nothing_can_leave_a_job_is_over_at_once() {
    let is_over = |world: &mut World| {
        let job = world.job_begins();
        world.run(0);
        assert!(world.has_ended(job));
        world.job_since = None;
        assert_eq!(world.tally.links, 0);
    };
    // In front.
    let mut world = at_rest(1);
    is_over(&mut world);
    assert!(world.account);
    // Nothing waits.
    world.is_swiped_away();
    is_over(&mut world);
    // Signed out.
    world.end_core();
    world.membership = phone_core::Membership::default();
    is_over(&mut world);
    // The keys can't be opened.
    let mut world = wrote_in_the_subway(1, 13);
    world.screens.keystore = crate::screens::Keystore::Fails;
    let took = world.a_job(None);
    assert!(took < 5 * SECOND, "{took} ms");
    let stage = world.screens.app.as_ref().map(|app| app.stage.clone());
    assert!(matches!(stage, Some(Stage::CantOpen { .. })));
    assert_eq!(world.arrived(), 0);
}

/// What the person does while they look, for a moment.
fn the_person_looks_in(world: &mut World) {
    world.stop(false);
    if world.has_a_core() {
        world.go_front();
    } else {
        world.go_front_unopened();
        world.open();
    }
    let span = world.random.between(0, 10 * SECOND);
    world.run(span);
    for _ in 0..1 + world.random.below(4) {
        let to = world.random.below(world.writer.fonsos.len());
        let at = world.random.below(world.computers.len());
        match world.random.below(12) {
            0..6 => world.writes_a_letter(to),
            6 => world.does_something_with_a_letter(),
            7 => world.makes_smaller(),
            8 | 9 => {
                world.post(at, "rm_1");
            }
            10 => {
                let notice = 1 + world.random.below(1_000) as i64;
                world.owe(at, Owed::NoticeRead { notice });
            }
            _ => something_in_the_world(world),
        }
        let span = world.random.between(0, 3 * SECOND);
        world.run(span);
    }
    world.go_back();
}

/// What the computers and the network do while nobody looks.
fn something_in_the_world(world: &mut World) {
    let at = world.random.below(world.computers.len());
    let to = world.random.below(world.writer.fonsos.len());
    match world.random.below(12) {
        0 | 1 => world.vanish(at, 0),
        2..5 => world.come_back(at),
        5..8 => moves(world, to),
        8 => world.manners.retain(|_, _| false),
        9 => {
            let manner = match world.random.below(6) {
                0 => Manner::Vanishes,
                1 | 2 => Manner::LosesTheAnswer,
                3 => Manner::Refuses("provider_unavailable"),
                4 => Manner::Slow(world.random.between(0, 15 * SECOND)),
                _ => Manner::Late(world.random.between(0, 15 * SECOND)),
            };
            world.manners.insert(at, manner);
        }
        10 => world.delay = world.random.between(1, 2 * SECOND),
        _ => world.break_session(at, 0),
    }
}

/// A person who writes now and then and never waits, and jobs in between. The app is ended at any point, stopped, or lives on. Everything
/// arrives once and in the chat that its Fonso has, although at the end nobody opens the app any more.
#[test]
fn whatever_happens_in_the_back_each_message_arrives_once_and_nothing_else_leaves() {
    let seen = Mutex::new(BTreeMap::<&str, u32>::new());
    cases("whatever_happens_in_the_back", 60, |case| {
        let mut world = writing(3, 3, 40_000 + case);
        let saw = |what: &'static str, is_so: bool| {
            let mut seen = seen.lock().expect("nobody panics with it");
            *seen.entry(what).or_default() += u32::from(is_so);
        };
        for _ in 0..8 {
            the_person_looks_in(&mut world);
            let in_the_half_minute = world.random.once_in(5);
            if !in_the_half_minute {
                world.run(35 * SECOND);
            }
            if world.random.once_in(2) {
                let steps = world.random.below(10);
                world.half_settle(steps);
                let open: Vec<u64> = world.screens.open.keys().copied().collect();
                world.writer.given_again.extend(open);
                world.end_core();
                world.front = false;
            } else if in_the_half_minute {
                world.run(35 * SECOND);
            } else if world.random.once_in(2) {
                world.stop(true);
            }
            for _ in 0..1 + world.random.below(4) {
                for _ in 0..world.random.below(4) {
                    something_in_the_world(&mut world);
                }
                let span = world.random.between(0, HOUR);
                world.run(span);
                if world.is_stopped() {
                    world.stop(false);
                    world.run(2 * SECOND);
                }
                let before = world.arrived();
                let was_cold = !world.has_a_core();
                if world.random.once_in(6) {
                    // Android ends the process in the middle.
                    world.job_begins();
                    for _ in 0..world.random.below(8) {
                        let span = world.random.between(0, 2 * SECOND);
                        world.run(span);
                    }
                    let steps = world.random.below(10);
                    world.half_settle(steps);
                    world.job_since = None;
                    world.check_that_nothing_else_has_left();
                    world.end_core();
                    saw("ended in the middle", true);
                } else {
                    let cut =
                        (world.random.once_in(4)).then(|| world.random.between(0, 40 * SECOND));
                    // In the middle of it a Fonso can begin to move, or be there.
                    if world.random.once_in(3) {
                        let job = world.job_begins();
                        let span = world.random.between(0, 4 * world.delay + SECOND);
                        world.run(span);
                        if !world.has_ended(job) {
                            something_in_the_world(&mut world);
                            saw("something in the middle", true);
                        }
                    }
                    let took = world.a_job(cut);
                    saw("nobody was reached", took >= 40 * SECOND);
                    saw("cut off", cut.is_some_and(|cut| took >= cut));
                }
                let more = world.arrived() > before;
                saw("arrived in a cold job", more && was_cold);
                saw("arrived in a warm job", more && !was_cold);
            }
        }
        // The world is well again, and only the person isn't there.
        world.manners.clear();
        world.delay = 100;
        for at in 0..world.computers.len() {
            world.come_back(at);
        }
        for to in 0..world.writer.fonsos.len() {
            let id = world.writer.fonsos[to].clone();
            if world.truth.fonsos[&id].is_moving {
                moves(&mut world, to);
            }
            if world.truth.fonsos[&id].at >= world.computers.len() {
                world.goes_to(to, 1);
            }
        }
        let mut jobs = 0;
        loop {
            world.run(5 * MINUTE);
            world.a_job(None);
            jobs += 1;
            if world.what_waits().is_none() {
                break;
            }
            assert!(jobs < 8, "it waits for ever: {:?}", world.what_waits());
        }
        let messages = world.unarrived();
        let waiting = messages
            .iter()
            .filter(|its| matches!(its.message.state, State::Waiting { .. }));
        // What has gone to a moving Fonso and isn't there yet has stopped by now, and the person decides.
        let waiting: Vec<_> = waiting.map(|its| &its.message).collect();
        assert!(waiting.is_empty(), "{waiting:?} and no job knows it");
        ends_well(&mut world, 2 * HOUR);
        world.check_what_was_done();
    });
    let seen = seen.into_inner().expect("nobody panics with it");
    println!("{seen:#?}");
    if std::env::var_os("PHONE_CORE_CASE").is_some() {
        return;
    }
    for what in [
        "ended in the middle",
        "something in the middle",
        "nobody was reached",
        "cut off",
        "arrived in a cold job",
        "arrived in a warm job",
    ] {
        assert!(seen.get(what).is_some_and(|count| *count > 5), "{what}");
    }
}

/// "Edit" of a message that waits at its computer goes along with a session, and makes none.
#[test]
fn a_wish_to_take_a_message_back_makes_no_connection() {
    let mut world = writing(1, 1, 14);
    let message = world.sends(0, "I'm late".into(), Vec::new());
    world.run(5 * SECOND);
    world.vanish(0, 0);
    world.does_with(&message, OnMessage::Delete);
    world.run(SECOND);
    world.is_swiped_away();
    world.come_back(0);
    let took = world.a_job(None);
    assert!(took < SECOND);
    assert_eq!(world.links_were_made(), 0);
}
