//! Three computers and two phones whose owner presses at once, with answers that get lost or come late, computers that go away in
//! the middle, and installs that fail at any point.
//!
//! After every step: no more installs were sent than presses, "ready" is only there after the computer has said it, a bar never
//! goes back within one download, and nothing is read when nobody looks.

use std::collections::BTreeMap;

use crate::support::*;

const COMPUTERS: [&str; 3] = ["studio", "laptop", "attic"];
/// Their names in the list of a computer, and the sign-in that needs each.
const PROGRAMS: [(&str, Option<&str>); 3] = [
    ("claude-code", Some(CLAUDE)),
    ("opencode", None),
    ("pi", None),
];
const OPENCODE: usize = 1;
const PI: usize = 2;

/// How a program really stands on a computer.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Truth {
    Missing,
    Installing { received: u64 },
    Finishing,
    Ready,
    Failed,
}

#[derive(Clone, Copy)]
struct Installed {
    truth: Truth,
    /// Counts the downloads. The whole length of each is another one, so that a page tells which one it's about.
    download: u64,
    /// The version of a copy the person installed, independently of CortexKit.
    own: Option<u64>,
}

impl Installed {
    fn total(self) -> u64 {
        1_000_000 + self.download
    }

    fn starts(&mut self) {
        self.download += 1;
        self.truth = Truth::Installing { received: 0 };
    }

    fn row(self, program: usize) -> Value {
        let (name, sign_in) = PROGRAMS[program];
        let sign_ins: Vec<_> = sign_in.into_iter().collect();
        let can_install = program != PI || self.own.is_some();
        let mut row = json!({"harness": name, "sign_ins": sign_ins, "can_install": can_install});
        if can_install {
            row["download_bytes"] = json!(9);
        }
        if let Some(version) = self.own {
            row["source"] = json!("person");
            row["path"] = json!(format!("/personal/{name}"));
            row["version"] = json!(if program == PI {
                format!("1.11.{version}")
            } else {
                format!("2.6.{version}")
            });
            row["label"] = json!("verified");
        }
        let state = match self.truth {
            Truth::Missing => json!({"state": "not_installed"}),
            Truth::Ready => json!({"state": "ready"}),
            Truth::Failed => json!({"state": "failed", "reason_code": "download_failed"}),
            Truth::Finishing | Truth::Installing { received: 0 } if program == PI => {
                json!({"state": "installing"})
            }
            Truth::Finishing => unreachable!("only Pi has a step after downloading"),
            // Before the first byte the length isn't known.
            Truth::Installing { received: 0 } => {
                json!({"state": "installing", "received_bytes": 0})
            }
            Truth::Installing { received } => {
                json!({"state": "installing", "received_bytes": received, "total_bytes": self.total()})
            }
        };
        with(row, state)
    }
}

/// A call under way.
struct Flight {
    phone: usize,
    computer: usize,
    asked: usize,
    what: What,
    /// What the computer has answered, once it has got the call.
    answer: Option<Said>,
}

#[derive(Clone, Copy)]
enum What {
    Read(ReadId),
    Install(InstallId, usize),
}

#[derive(Clone)]
enum Said {
    Rows([Installed; PROGRAMS.len()]),
    Refused(&'static str),
}

/// What a phone was told, kept in the simplest way there is.
#[derive(Default)]
struct Told {
    /// The step in which the computer's last "ready" came, if nothing newer has ended it.
    ready: BTreeMap<(usize, usize), usize>,
    refused: BTreeMap<(usize, usize), usize>,
    /// The last bar of each program: the whole length, and how much was there.
    bars: BTreeMap<(usize, usize), (u64, u64)>,
}

#[derive(Default)]
struct Counts {
    installs: usize,
    joined: usize,
    lost: usize,
    ready: usize,
    grown: usize,
    failed: usize,
    not_confirmed: usize,
    unnumbered_setups: usize,
}

struct World {
    computers: [[Installed; PROGRAMS.len()]; 3],
    phones: [Phone; 2],
    is_up: [[bool; 3]; 2],
    is_front: [bool; 2],
    in_sight: [Vec<Shown>; 2],
    told: [Told; 2],
    flights: Vec<Flight>,
    presses: [usize; 2],
    arrived: usize,
    step: usize,
}

fn computer(name: &ComputerKey) -> usize {
    let mut names = COMPUTERS.iter();
    names.position(|one| key(one) == *name).expect("ours")
}

fn program(program: &Program) -> usize {
    PROGRAMS
        .iter()
        .position(|(name, _)| Program::named(name) == *program)
        .expect("ours")
}

fn card(computer: usize, program: usize) -> CardId {
    CardId(format!("{computer}{program}").into())
}

impl World {
    fn new() -> Self {
        let nothing = Installed {
            truth: Truth::Missing,
            download: 0,
            own: None,
        };
        let mut world = Self {
            computers: [[nothing; PROGRAMS.len()]; 3],
            phones: [Phone::new(), Phone::new()],
            is_up: [[true; 3]; 2],
            is_front: [true; 2],
            in_sight: Default::default(),
            told: Default::default(),
            flights: Vec::new(),
            presses: [0; 2],
            arrived: 0,
            step: 0,
        };
        world.computers[0][PI].own = Some(0);
        world.computers[1][OPENCODE].own = Some(0);
        for phone in 0..2 {
            world.tell(phone, Event::Paired(COMPUTERS.map(key).to_vec()));
            for name in COMPUTERS {
                world.tell(phone, Event::SessionUp(key(name)));
                world.tell(phone, Event::Offers(key(name), OPEN));
            }
        }
        world
    }

    fn tell(&mut self, who: usize, event: Event) {
        let is_press = matches!(
            event,
            Event::Press(_, Button::Install | Button::SetUp | Button::TryAgain)
        );
        let phone = &mut self.phones[who];
        let choice = phone.programs.sheet().map(|sheet| {
            (
                sheet.id,
                sheet.computer.clone(),
                sheet.program.clone(),
                sheet.buttons,
            )
        });
        let press = match event {
            Event::Press(page, button) => Some((page, button)),
            _ => None,
        };
        let before = phone.installs.len();
        phone.tell(event);
        let new = phone.installs[before..].to_vec();
        assert!(new.len() <= usize::from(is_press), "one press, one install");
        self.presses[who] += usize::from(is_press);
        for (id, name, params) in new {
            let params: Value = serde_json::from_str(&params).expect("JSON");
            let name_of = params["harness"].as_str().expect("a name");
            let (page, computer, shown, buttons) = choice.as_ref().expect("a sheet");
            let (pressed_page, button) = press.expect("a press");
            assert_eq!(pressed_page, *page);
            assert!(buttons.contains(&button));
            assert_eq!(name, *computer);
            assert_eq!(Program::named(name_of), *shown);
            let what = What::Install(id, program(&Program::named(name_of)));
            self.goes(who, &name, what);
        }
        for (id, name) in std::mem::take(&mut self.phones[who].readings) {
            assert!(self.is_seen(who, &name), "nobody looks at {name:?}");
            assert!(self.is_up[who][computer(&name)]);
            let is_same = |flight: &Flight| {
                flight.phone == who
                    && flight.computer == computer(&name)
                    && matches!(flight.what, What::Read(_))
            };
            assert!(!self.flights.iter().any(is_same), "one at a time");
            self.goes(who, &name, What::Read(id));
        }
    }

    fn goes(&mut self, phone: usize, name: &ComputerKey, what: What) {
        self.flights.push(Flight {
            phone,
            computer: computer(name),
            asked: self.step,
            what,
            answer: None,
        });
    }

    fn is_seen(&self, who: usize, name: &ComputerKey) -> bool {
        let sheet = self.phones[who].programs.sheet();
        let is_there = |shown: &Shown| match shown {
            Shown::SignIn { computer, .. } => computer == name,
            Shown::Card(CardId(card)) => {
                let on = COMPUTERS[usize::from(card.as_bytes()[0] - b'0')];
                key(on) == *name
                    && self.phones[who]
                        .programs
                        .card(&CardId(card.clone()))
                        .is_some()
            }
        };
        self.is_front[who]
            && (sheet.is_some_and(|sheet| sheet.computer == *name)
                || self.in_sight[who].iter().any(is_there))
    }

    /// The computer gets a call.
    fn arrives(&mut self, index: usize, random: &mut Random, counts: &mut Counts) {
        let flight = &mut self.flights[index];
        let programs = &mut self.computers[flight.computer];
        let said = match flight.what {
            What::Read(_) => Said::Rows(*programs),
            What::Install(_, program) => {
                self.arrived += 1;
                if random.once_in(8) {
                    Said::Refused("operator_confirmation_declined")
                } else if program == PI && programs[program].own.is_none() {
                    Said::Refused("harness_not_installed")
                } else {
                    match programs[program].truth {
                        Truth::Installing { .. } | Truth::Finishing => counts.joined += 1,
                        Truth::Ready => {}
                        Truth::Missing | Truth::Failed => programs[program].starts(),
                    }
                    Said::Rows(*programs)
                }
            }
        };
        flight.answer = Some(said);
    }

    /// The phone hears the end of a call.
    fn ends(&mut self, index: usize, is_lost: bool, counts: &mut Counts) {
        let flight = self.flights.swap_remove(index);
        let (who, on) = (flight.phone, flight.computer);
        self.step += 1;
        let answer = flight.answer.filter(|_| !is_lost);
        let told = &mut self.told[who];
        let mut hears = |program: usize, truth: Truth, is_reading: bool| {
            let at = (on, program);
            if truth == Truth::Ready {
                if told
                    .refused
                    .get(&at)
                    .is_none_or(|refused| flight.asked >= *refused)
                {
                    told.ready.insert(at, self.step);
                }
            } else if is_reading
                && told
                    .ready
                    .get(&at)
                    .is_some_and(|ready| flight.asked >= *ready)
            {
                told.ready.remove(&at);
            }
        };
        let event = match (flight.what, answer) {
            (What::Read(id), None) => Event::Read(id, Came::Nothing),
            (What::Read(id), Some(Said::Refused(code))) => {
                Event::Read(id, Came::Refused(code.into()))
            }
            (What::Read(id), Some(Said::Rows(rows))) => {
                for (program, installed) in rows.iter().enumerate() {
                    hears(program, installed.truth, true);
                }
                let rows = std::array::from_fn::<_, { PROGRAMS.len() }, _>(|program| {
                    rows[program].row(program)
                });
                Event::Read(id, Came::Answer(status(&rows)))
            }
            (What::Install(id, _), None) => {
                counts.lost += 1;
                Event::Ended(id, End::NotKnown)
            }
            (What::Install(id, _), Some(Said::Refused(code))) => Event::Ended(id, refused(code)),
            (What::Install(id, program), Some(Said::Rows(rows))) => {
                hears(program, rows[program].truth, false);
                Event::Ended(id, row(rows[program].row(program)))
            }
        };
        self.tell(who, event);
    }

    fn person(&mut self, who: usize, random: &mut Random) {
        let (on, about) = (random.below(3), random.below(PROGRAMS.len()));
        match random.below(10) {
            0 | 1 => {
                let mut shown = Vec::new();
                for (on, name) in COMPUTERS.iter().enumerate() {
                    for (about, (_, sign_in)) in PROGRAMS.iter().enumerate() {
                        if random.once_in(8) {
                            shown.push(Shown::Card(card(on, about)));
                        }
                        if let Some(sign_in) = sign_in.filter(|_| random.once_in(8)) {
                            shown.push(Shown::SignIn {
                                computer: key(name),
                                sign_in: sign_in.into(),
                            });
                        }
                    }
                }
                self.in_sight[who].clone_from(&shown);
                self.tell(who, Event::InSight(shown));
            }
            2 => {
                self.is_front[who] = !self.is_front[who] || random.once_in(3);
                self.tell(who, Event::Front(self.is_front[who]));
            }
            3 | 4 if self.phones[who].programs.sheet().is_none() => {
                let open = Event::Open {
                    computer: key(COMPUTERS[on]),
                    program: Program::named(PROGRAMS[about].0),
                };
                self.tell(who, open);
            }
            3..=8 => {
                let Some(sheet) = self.phones[who].programs.sheet() else {
                    return;
                };
                let button = sheet.buttons[random.below(sheet.buttons.len())];
                let is_close =
                    !matches!(button, Button::Install | Button::SetUp | Button::TryAgain);
                if is_close && !random.once_in(6) {
                    return;
                }
                let page = sheet.id;
                let computers = [who, 1 - who];
                for phone in computers {
                    // Often it's a double tap, and often the other phone is held in the other hand.
                    if phone != who && random.once_in(2) {
                        continue;
                    }
                    let page = match phone == who {
                        true => page,
                        false => match self.phones[phone].programs.sheet() {
                            Some(sheet) => sheet.id,
                            None => continue,
                        },
                    };
                    self.tell(phone, Event::Press(page, button));
                    if random.once_in(3) {
                        self.tell(phone, Event::Press(page, button));
                    }
                }
            }
            _ => {
                // A message is refused, and the computer says by that how it stands.
                if self.is_up[who][on] && self.computers[on][about].truth != Truth::Ready {
                    self.step += 1;
                    let told = &mut self.told[who];
                    told.refused.insert((on, about), self.step);
                    told.ready.remove(&(on, about));
                    self.tell(
                        who,
                        Event::Refused {
                            card: card(on, about),
                            computer: key(COMPUTERS[on]),
                            harness: PROGRAMS[about].0.into(),
                            is_broken: false,
                        },
                    );
                }
            }
        }
    }

    /// The downloads go on, end and fail, and somebody at the computer installs or removes something.
    fn computer(&mut self, random: &mut Random, counts: &mut Counts) {
        let about = random.below(PROGRAMS.len());
        let program = &mut self.computers[random.below(3)][about];
        match program.truth {
            Truth::Installing { .. } if random.once_in(12) => {
                counts.failed += 1;
                program.truth = Truth::Failed;
            }
            Truth::Installing { received } if received >= program.total() => {
                program.truth = if about == PI {
                    Truth::Finishing
                } else {
                    Truth::Ready
                };
            }
            Truth::Installing { received } => {
                let more = random.below(400_000) as u64;
                program.truth = Truth::Installing {
                    received: (received + more).min(program.total()),
                };
            }
            Truth::Finishing => program.truth = Truth::Ready,
            Truth::Ready if random.once_in(6) => program.truth = Truth::Missing,
            Truth::Missing | Truth::Failed if about != 0 && random.once_in(6) => {
                program.own = match (program.own, random.once_in(2)) {
                    (Some(_), true) => None,
                    (previous, _) => Some(previous.map_or(0, |previous| previous + 1)),
                };
                program.truth = Truth::Missing;
            }
            Truth::Missing | Truth::Failed
                if (about != PI || program.own.is_some()) && random.once_in(20) =>
            {
                program.starts()
            }
            _ => {}
        }
    }

    fn check(&mut self, counts: &mut Counts) {
        let presses: usize = self.presses.iter().sum();
        let sent: usize = self.phones.iter().map(|phone| phone.installs.len()).sum();
        assert!(sent <= presses && self.arrived <= sent);
        for who in 0..2 {
            let phone = &self.phones[who];
            assert_eq!(phone.notes, 0);
            let mut shown: Vec<((usize, usize), Option<Bar>, bool)> = Vec::new();
            if let Some(sheet) = phone.programs.sheet() {
                let at = (computer(&sheet.computer), program(&sheet.program));
                let bar = match sheet.page {
                    Page::Runs(bar) => Some(bar),
                    _ => None,
                };
                counts.not_confirmed += usize::from(sheet.page == Page::NotConfirmed);
                if bar == Some(Bar::Starting) && at.1 == PI {
                    assert!(matches!(sheet.kind, InstallKind::SetUp { .. }));
                    counts.unnumbered_setups += 1;
                }
                shown.push((at, bar, sheet.page == Page::Ready));
            }
            for (on, name) in COMPUTERS.iter().enumerate() {
                for (about, (_, sign_in)) in PROGRAMS.iter().enumerate() {
                    let card = phone.programs.card(&card(on, about));
                    let is_offered = card.as_ref().is_some_and(|card| card.send_again);
                    let needs = sign_in.map_or_else(Needs::default, |sign_in| {
                        phone.programs.needs(&key(name), sign_in)
                    });
                    let lines = card.into_iter().map(|card| card.line).chain(needs.lines);
                    for line in lines {
                        let bar = match line.says {
                            Says::Installing(bar) => Some(bar),
                            _ => None,
                        };
                        let is_ready = line.says == Says::Ready;
                        shown.push(((on, about), bar, is_ready || is_offered));
                    }
                }
            }
            let told = &mut self.told[who];
            for (at, bar, is_ready) in shown {
                if is_ready {
                    counts.ready += 1;
                    assert!(
                        told.ready.contains_key(&at),
                        "nobody has said that {at:?} is ready"
                    );
                }
                match bar {
                    None => {}
                    Some(Bar::Starting) => {
                        if at.1 == PI {
                            // Pi reports no byte counts while asking the set-up copy for its models.
                            continue;
                        }
                        let same = self.computers[at.0][at.1].total();
                        let before = told.bars.get(&at);
                        assert!(
                            before.is_none_or(|(total, _)| *total != same),
                            "back to the start"
                        );
                    }
                    Some(Bar::Loading { received, total }) => {
                        let total = total.expect("a length");
                        let before = told.bars.insert(at, (total, received));
                        if let Some((same, before)) = before.filter(|before| before.0 == total) {
                            assert!(received >= before, "back in the same download {same}");
                            counts.grown += usize::from(received > before);
                        }
                    }
                    Some(Bar::Checking) => {}
                }
            }
        }
    }

    /// Everything that is under way ends well.
    fn settles(&mut self, random: &mut Random, counts: &mut Counts) {
        while !self.flights.is_empty() {
            if self.flights[0].answer.is_none() {
                self.arrives(0, random, counts);
            }
            self.ends(0, false, counts);
            self.check(counts);
        }
    }
}

#[test]
fn a_copy_changed_after_the_read_is_decided_by_the_computer() {
    let mut counts = Counts::default();
    for (about, before, after, button, version) in [
        (PI, Some(0), None, Button::SetUp, None),
        (PI, Some(0), Some(1), Button::SetUp, Some("1.11.1")),
        (OPENCODE, None, Some(0), Button::Install, Some("2.6.0")),
    ] {
        let random = &mut Random(0);
        let mut world = World::new();
        world.computers[0][about].own = before;
        world.tell(
            0,
            Event::Open {
                computer: key(COMPUTERS[0]),
                program: Program::named(PROGRAMS[about].0),
            },
        );
        world.settles(random, &mut counts);
        let sheet = world.phones[0].sheet();
        assert_eq!(sheet.buttons, [Button::NotNow, button]);
        let page = sheet.id;

        // The person changes the copy on the computer without the phone reading the change.
        world.computers[0][about].own = after;
        let reads = world.phones[0].reads;
        world.tell(0, Event::Press(page, button));
        world.tell(0, Event::Press(page, button));
        assert_eq!(
            (world.phones[0].installs.len(), world.phones[0].reads),
            (1, reads)
        );
        world.arrives(0, random, &mut counts);
        world.ends(0, false, &mut counts);

        let sheet = world.phones[0].sheet();
        if let Some(version) = version {
            assert_eq!(sheet.page, Page::Runs(Bar::Starting));
            assert_eq!(
                sheet.kind,
                InstallKind::SetUp {
                    version: Some(version.into())
                }
            );
            if about == PI {
                world.settles(random, &mut counts);
                let total = world.computers[0][about].total();
                for (truth, page) in [
                    (
                        Truth::Installing { received: total },
                        Page::Runs(Bar::Checking),
                    ),
                    (Truth::Finishing, Page::Runs(Bar::Starting)),
                    (Truth::Ready, Page::Ready),
                ] {
                    world.computers[0][about].truth = truth;
                    world.phones[0].now += 1_000;
                    world.tell(0, Event::Tick);
                    world.settles(random, &mut counts);
                    assert_eq!(*world.phones[0].page(), page);
                }
            }
        } else {
            assert_eq!(sheet.page, Page::Refused(Refusal::NotInstalled));
            assert_eq!(sheet.buttons, [Button::Close]);
            world.settles(random, &mut counts);
            assert_eq!(*world.phones[0].page(), Page::NoInstall(NoInstall::NoPi));
            assert_eq!(world.computers[0][about].download, 0);
        }
        assert_eq!(world.phones[0].installs.len(), 1);
    }
}

#[test]
fn whatever_happens_one_press_is_one_install_and_ready_is_what_the_computer_said() {
    let mut counts = Counts::default();
    for case in 0..400_u64 {
        let random = &mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93));
        let mut world = World::new();
        for _ in 0..300 {
            world.step += 1;
            for who in 0..2 {
                if random.once_in(3) {
                    world.person(who, random);
                    world.check(&mut counts);
                }
                if random.once_in(20) {
                    let on = random.below(3);
                    let is_up = !world.is_up[who][on];
                    world.is_up[who][on] = is_up;
                    let name = key(COMPUTERS[on]);
                    let event = match is_up {
                        true => Event::SessionUp(name),
                        false => Event::SessionDown(name),
                    };
                    world.tell(who, event);
                }
                world.phones[who].now += 400;
                let now = world.phones[who].now;
                if world.phones[who]
                    .programs
                    .wake_at()
                    .is_some_and(|at| at <= now)
                {
                    world.tell(who, Event::Tick);
                }
            }
            for _ in 0..2 {
                world.computer(random, &mut counts);
            }
            if !world.flights.is_empty() {
                let index = random.below(world.flights.len());
                if world.flights[index].answer.is_none() {
                    // What has no session doesn't arrive, and what has left can arrive after it.
                    let Flight {
                        phone, computer, ..
                    } = world.flights[index];
                    if world.is_up[phone][computer] || random.once_in(4) {
                        world.arrives(index, random, &mut counts);
                    }
                }
            }
            if !world.flights.is_empty() && random.once_in(2) {
                let index = random.below(world.flights.len());
                let is_there = world.flights[index].answer.is_some();
                if is_there || random.once_in(6) {
                    world.ends(index, random.once_in(5), &mut counts);
                }
            }
            world.check(&mut counts);
        }

        // In the end everybody is there, and each sheet says what is true.
        world.settles(random, &mut counts);
        for who in 0..2 {
            world.is_front[who] = true;
            world.tell(who, Event::Front(true));
            for (on, name) in COMPUTERS.iter().enumerate() {
                world.is_up[who][on] = true;
                world.tell(who, Event::SessionUp(key(name)));
            }
            world.settles(random, &mut counts);
            for (on, name) in COMPUTERS.iter().enumerate() {
                for (about, (program, _)) in PROGRAMS.iter().enumerate() {
                    // The first one settles what was still in doubt.
                    for _ in 0..2 {
                        let open = Event::Open {
                            computer: key(name),
                            program: Program::named(program),
                        };
                        world.tell(who, open);
                        world.settles(random, &mut counts);
                    }
                    let page = world.phones[who].page();
                    let program = world.computers[on][about];
                    let is_right = match program.truth {
                        Truth::Missing if about == PI && program.own.is_none() => {
                            *page == Page::NoInstall(NoInstall::NoPi)
                        }
                        Truth::Missing => matches!(page, Page::Asks { .. }),
                        Truth::Installing { .. } | Truth::Finishing => {
                            matches!(page, Page::Runs(_))
                        }
                        Truth::Ready => *page == Page::Ready,
                        Truth::Failed => matches!(page, Page::Failed { .. }),
                    };
                    let truth = world.computers[on][about].truth;
                    assert!(is_right, "case {case}: {page:?} for {truth:?}");
                }
            }
        }
        counts.installs += world.arrived;
    }
    let Counts {
        installs,
        joined,
        lost,
        ready,
        grown,
        failed,
        not_confirmed,
        unnumbered_setups,
    } = counts;
    assert!(unnumbered_setups > 0);
    let all = [installs, joined, lost, ready, grown, failed, not_confirmed];
    assert!(
        all.iter().all(|count| *count > 200),
        "all of it has to happen: {all:?}"
    );
}
