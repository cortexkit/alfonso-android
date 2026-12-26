//! What a driver promises to the work loop, as one suite for all of them: for the toy driver of these tests, and for the one
//! that talks to real computers, whose tests in `phone-net` include this file. So the toy can't promise more than the real
//! one keeps.
//!
//! The promises stand at `phone_core::Driver`. [`Listener`] is a work loop that knows nothing but them: it remembers what it
//! has ordered and complains about every report that it couldn't have got from an honest driver.

use std::collections::{HashMap, HashSet};

use phone_core::{
    Call, ComputerKey, LinkId, Millis, Order, ReadingId, Report, SessionId, Told, WatchId,
};
use phone_devices::Event as News;
use phone_join::Event;

/// A driver with computers that the suite can disturb. The computers are counted from 0 and are all paired.
pub trait Stage {
    fn new(computers: usize) -> Self;
    fn key(&self, at: usize) -> ComputerKey;
    fn link(&mut self) -> LinkId;
    fn watch(&mut self) -> WatchId;
    fn reading(&mut self) -> ReadingId;

    fn order(&mut self, order: Order);
    /// Lets this much time pass and everything happen that comes of it. Returns what the driver has told since.
    fn run(&mut self, time: Millis) -> Vec<Report>;
    /// Drops the driver and lets ten seconds pass. Returns everything that has come since the drop.
    fn drop_driver(&mut self) -> Vec<Told>;

    /// The connection to this computer breaks.
    fn breaks(&mut self, at: usize);
    /// This computer announces a restart and is gone.
    fn restarts(&mut self, at: usize);
    /// It's there again.
    fn comes_back(&mut self, at: usize);
    /// The names on this computer have changed, and its watches say so.
    fn names_change(&mut self, at: usize);
    /// The service that lists the questions never answers, on every computer.
    fn questions_hang(&mut self);
}

fn call(operation: &'static str) -> Call {
    let service = match operation {
        "ask.list_pending_for_user" => "prefrontal",
        _ => "entorhinal",
    };
    Call {
        service,
        operation,
        params: "{}".to_owned(),
    }
}

/// A reading that is always answered.
const NAMES: &str = "agent.fleet_identity";
/// The one that can hang.
const QUESTIONS: &str = "ask.list_pending_for_user";
const WATCH: &str = "agent.fleet_identity_watch";
/// All operations of this suite: the readings and the watch.
#[allow(dead_code)] // The toy computer knows them already.
pub const OPERATIONS: [&str; 3] = [NAMES, QUESTIONS, WATCH];

/// What the work loop knows of one link.
#[derive(Default)]
struct Known {
    session: Option<SessionId>,
    /// The session in which the computer has announced a restart that wasn't told yet.
    restarted: Option<SessionId>,
    checks: u32,
    watch: Option<WatchId>,
}

struct Listener<S> {
    stage: S,
    /// The driver has said how the phone stands with its account.
    has_said_how_it_stands: bool,
    links: HashMap<LinkId, Known>,
    /// The link to each computer.
    at: Vec<Option<LinkId>>,
    sessions: HashSet<SessionId>,
    /// Readings that owe an end, with their link.
    open: HashMap<ReadingId, LinkId>,
    /// Nothing may ever be said about these.
    silent: HashSet<ReadingId>,
    /// The loop has given these up. A report can have crossed that.
    given_up: HashSet<ReadingId>,
    closed: HashSet<WatchId>,
    ended: usize,
}

impl<S: Stage> Listener<S> {
    fn new(computers: usize) -> Self {
        let mut stage = S::new(computers);
        stage.order(Order::Account(true));
        Self {
            stage,
            has_said_how_it_stands: false,
            links: HashMap::new(),
            at: vec![None; computers],
            sessions: HashSet::new(),
            open: HashMap::new(),
            silent: HashSet::new(),
            given_up: HashSet::new(),
            closed: HashSet::new(),
            ended: 0,
        }
    }

    fn connect(&mut self, at: usize) {
        let link = self.stage.link();
        let computer = self.stage.key(at);
        self.stage.order(Order::Connect { link, computer });
        self.links.insert(link, Known::default());
        self.at[at] = Some(link);
    }

    fn disconnect(&mut self, at: usize) {
        if let Some(link) = self.at[at].take() {
            self.stage.order(Order::Disconnect(link));
            self.give_up(link);
            self.links.remove(&link);
        }
    }

    /// Everything in the session of this link is over.
    fn give_up(&mut self, link: LinkId) {
        let over: Vec<_> = (self.open.iter())
            .filter(|(_, its)| **its == link)
            .map(|(reading, _)| *reading)
            .collect();
        for reading in over {
            self.open.remove(&reading);
            self.given_up.insert(reading);
        }
        if let Some(known) = self.links.get_mut(&link) {
            known.session = None;
            self.closed.extend(known.watch.take());
        }
    }

    fn session(&self, at: usize) -> Option<(LinkId, SessionId)> {
        let link = self.at[at]?;
        Some((link, self.links[&link].session?))
    }

    fn read(&mut self, at: usize, operation: &'static str, calls: usize) -> Option<ReadingId> {
        let (link, session) = self.session(at)?;
        let reading = self.read_in(session, operation, calls);
        self.open.insert(reading, link);
        Some(reading)
    }

    fn read_in(&mut self, session: SessionId, operation: &'static str, calls: usize) -> ReadingId {
        let reading = self.stage.reading();
        self.stage.order(Order::Read {
            reading,
            session,
            calls: vec![call(operation); calls],
            patience: 20_000,
        });
        reading
    }

    fn watch(&mut self, at: usize) {
        let Some((link, session)) = self.session(at) else {
            return;
        };
        if self.links[&link].watch.is_some() {
            return;
        }
        let watch = self.stage.watch();
        self.stage.order(Order::OpenWatch {
            watch,
            session,
            call: call(WATCH),
        });
        self.links.get_mut(&link).expect("it's there").watch = Some(watch);
    }

    fn close_watch(&mut self, at: usize) {
        let known = self.at[at].and_then(|link| self.links.get_mut(&link));
        if let Some(watch) = known.and_then(|known| known.watch.take()) {
            self.stage.order(Order::CloseWatch(watch));
            self.closed.insert(watch);
        }
    }

    fn check(&mut self, at: usize) {
        if let Some(link) = self.at[at] {
            self.stage.order(Order::Check(link));
            self.links.get_mut(&link).expect("it's there").checks += 1;
        }
    }

    fn restart(&mut self, at: usize) {
        self.run(0);
        // Only in a session is it certain which one the announcement belongs to.
        if let Some((link, session)) = self.session(at) {
            self.stage.restarts(at);
            let known = self.links.get_mut(&link).expect("it's there");
            known.restarted = Some(session);
        }
    }

    fn run(&mut self, time: Millis) -> Vec<Report> {
        let mut reports = self.stage.run(time);
        for report in &reports {
            self.hear(report);
        }
        // It comes in each session and again some seconds later, and says nothing about what was ordered.
        reports.retain(|report| !matches!(report, Report::Offers(..)));
        reports
    }

    fn hear(&mut self, report: &Report) {
        // It's the first report, and there's only one.
        let is_it = matches!(report, Report::Standing(_));
        assert_ne!(self.has_said_how_it_stands, is_it, "{report:?}");
        match report {
            Report::Standing(_) => self.has_said_how_it_stands = true,
            // Nobody orders these. They come with a connection to the account's service and with its lists.
            Report::Joining(Event::ListThere)
            | Report::AccountComputers(_)
            | Report::OwnName(_)
            | Report::Devices(News::Connected | News::Names(_)) => {}
            Report::SessionUp(link, session) => {
                assert!(self.sessions.insert(*session), "{report:?}: used twice");
                if let Some(known) = self.links.get_mut(link) {
                    assert_eq!(known.session, None, "{report:?}: the last one hasn't ended");
                    known.session = Some(*session);
                    known.restarted = None;
                }
            }
            Report::SessionDown(link) => {
                let known = self.links.get(link).map(|known| known.session);
                assert_ne!(known, Some(None), "{report:?}: there was none");
                self.give_up(*link);
            }
            Report::Restarting(link) => {
                if let Some(known) = self.links.get_mut(link) {
                    let its = known.restarted.take();
                    assert!(its.is_some(), "{report:?}: told twice or too late");
                }
            }
            Report::LinkAlive(link) => {
                if let Some(known) = self.links.get_mut(link) {
                    assert!(known.session.is_some(), "{report:?}: without a session");
                    assert!(known.checks > 0, "{report:?}: nobody has asked");
                    known.checks -= 1;
                }
            }
            Report::Notice(watch, _) => self.watch_is_known(*watch, report),
            Report::WatchEnded(watch, _) => {
                self.watch_is_known(*watch, report);
                for known in self.links.values_mut() {
                    if known.watch == Some(*watch) {
                        known.watch = None;
                    }
                }
            }
            Report::Answered(reading, bodies) => {
                assert!(!bodies.is_empty());
                self.reading_ends(*reading, report);
            }
            Report::TooSlow(reading) => self.reading_ends(*reading, report),
            Report::Offers(session, _) => {
                assert!(self.sessions.contains(session), "{report:?}: too early");
            }
            Report::Membership(_) => {}
            // Nothing here leads to one. A session that dies is told alone, and never as a failure of its readings.
            other => panic!("{other:?}"),
        }
    }

    fn watch_is_known(&self, watch: WatchId, report: &Report) {
        let is_open = self.links.values().any(|known| known.watch == Some(watch));
        assert!(is_open || self.closed.contains(&watch), "{report:?}");
    }

    fn reading_ends(&mut self, reading: ReadingId, report: &Report) {
        assert!(!self.silent.contains(&reading), "{report:?}: for nobody");
        let was_open = self.open.remove(&reading).is_some();
        // Once, also when it was given up and its report has crossed that.
        assert!(
            was_open || self.given_up.remove(&reading),
            "{report:?}: once more"
        );
        self.silent.insert(reading);
        self.ended += usize::from(was_open);
    }
}

pub fn a_session_has_a_number_of_its_own_and_an_old_one_gets_nothing<S: Stage>() {
    let mut listener = Listener::<S>::new(2);
    listener.connect(0);
    listener.connect(1);
    listener.run(5_000);
    let mut old = Vec::new();
    for _ in 0..3 {
        let (_, session) = listener.session(0).expect("there is one");
        assert!(listener.session(1).is_some());
        old.push(session);
        listener.stage.breaks(0);
        listener.run(100);
        // The loop knows that it's over, and one of its orders was on the way.
        for session in &old {
            let reading = listener.read_in(*session, NAMES, 1);
            listener.silent.insert(reading);
        }
        listener.run(5_000);
    }
}

pub fn every_reading_ends_once<S: Stage>() {
    let mut listener = Listener::<S>::new(1);
    listener.stage.questions_hang();
    listener.connect(0);
    listener.run(5_000);
    let reading = listener.read(0, NAMES, 3).expect("there's a session");
    let told = listener.run(1_000);
    assert!(
        matches!(&told[..], [Report::Answered(its, bodies)] if *its == reading && bodies.len() == 3),
        "{told:?}"
    );
    let reading = listener.read(0, QUESTIONS, 1).expect("there's a session");
    assert_eq!(listener.run(19_000), []);
    assert_eq!(listener.run(2_000), [Report::TooSlow(reading)]);
    // The end of the session is the end of this one.
    listener.read(0, QUESTIONS, 1);
    listener.run(100);
    let (link, _) = listener.session(0).expect("there's a session");
    listener.stage.breaks(0);
    assert_eq!(listener.run(100), [Report::SessionDown(link)]);
    listener.run(60_000);
}

pub fn what_is_given_up_ends_in_silence<S: Stage>() {
    let mut listener = Listener::<S>::new(1);
    listener.stage.questions_hang();
    listener.connect(0);
    listener.run(5_000);
    let reading = listener.read(0, QUESTIONS, 1).expect("there's a session");
    listener.watch(0);
    listener.run(1_000);
    listener.stage.order(Order::ForgetReading(reading));
    listener.open.remove(&reading);
    listener.silent.insert(reading);
    listener.close_watch(0);
    listener.run(1_000);
    listener.stage.names_change(0);
    assert_eq!(listener.run(60_000), []);
    listener.disconnect(0);
    listener.run(1_000);
    assert_eq!(listener.run(60_000), []);
}

pub fn a_check_is_answered_while_there_is_a_session<S: Stage>() {
    let mut listener = Listener::<S>::new(1);
    listener.connect(0);
    listener.run(5_000);
    let (link, _) = listener.session(0).expect("there's a session");
    listener.check(0);
    assert_eq!(listener.run(3_000), [Report::LinkAlive(link)]);
}

pub fn after_the_drop_there_is_nothing_but_the_end<S: Stage>() {
    for at_once in [true, false] {
        let mut listener = Listener::<S>::new(2);
        listener.stage.questions_hang();
        listener.connect(0);
        listener.connect(1);
        if !at_once {
            listener.run(5_000);
            listener.watch(0);
            listener.read(0, QUESTIONS, 1);
            listener.run(1_000);
            listener.stage.names_change(0);
            listener.stage.breaks(1);
        }
        assert_eq!(listener.stage.drop_driver(), [Told::DriverGone]);
    }
}

/// Numbers by chance that are the same in each run.
struct Chance(u64);

impl Chance {
    fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }
}

pub fn an_hour_by_chance_breaks_no_promise<S: Stage>() {
    for seed in 0..2 {
        let mut chance = Chance(seed);
        let mut listener = Listener::<S>::new(3);
        listener.stage.questions_hang();
        for at in 0..3 {
            listener.connect(at);
        }
        for _ in 0..400 {
            let at = chance.below(3);
            match chance.below(16) {
                0..=3 => {
                    listener.read(at, NAMES, 1 + chance.below(3));
                }
                4 => {
                    listener.read(at, QUESTIONS, 1);
                }
                5 | 6 => listener.watch(at),
                7 => listener.close_watch(at),
                8 => listener.check(at),
                9 | 10 => listener.stage.names_change(at),
                11 => listener.stage.breaks(at),
                12 => listener.restart(at),
                13 => listener.stage.comes_back(at),
                14 => {
                    // The next link to the same computer comes at once.
                    listener.disconnect(at);
                    listener.connect(at);
                }
                _ => {
                    let open = listener.open.keys().min().copied();
                    if let Some(reading) = open {
                        listener.stage.order(Order::ForgetReading(reading));
                        listener.open.remove(&reading);
                        listener.given_up.insert(reading);
                    }
                }
            }
            let time = [0, 10, 300, 2_000][chance.below(4)];
            listener.run(time);
        }
        for at in 0..3 {
            listener.stage.comes_back(at);
        }
        listener.run(100_000);
        assert!(listener.open.is_empty(), "{:?}", listener.open);
        for at in 0..3 {
            assert!(listener.session(at).is_some(), "{at} has no session");
        }
        assert!(listener.ended > 20, "{} readings ended", listener.ended);
        assert_eq!(listener.stage.drop_driver(), [Told::DriverGone]);
    }
}

/// Makes a test of each promise for one stage.
macro_rules! promises {
    ($stage:ty) => {
        promises!($stage:
            a_session_has_a_number_of_its_own_and_an_old_one_gets_nothing
            every_reading_ends_once
            what_is_given_up_ends_in_silence
            a_check_is_answered_while_there_is_a_session
            after_the_drop_there_is_nothing_but_the_end
            an_hour_by_chance_breaks_no_promise
        );
    };
    ($stage:ty: $($promise:ident)*) => {
        $(
            #[test]
            fn $promise() {
                $crate::promises::$promise::<$stage>();
            }
        )*
    };
}
pub(crate) use promises;
