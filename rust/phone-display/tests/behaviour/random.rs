//! Everything at once: random worlds, with the promises looked at after every event. What the promises are stands in
//! [`Phone::event`](crate::phone::Phone::event).

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, OnceLock};

use phone_display::*;
use phone_merge::ComputerKey;
use serde_json::{Value, json};

use crate::phone::{Computer, Fate, Phone, Store, chat, studio, want};
use crate::support::{Random, Set, aft, cases, magic_context, providers, view};

/// What has happened in at least one world. One in which something never happens proves nothing about it.
type Seen = BTreeSet<&'static str>;

/// The recorded sets as one.
fn everything() -> &'static Set {
    static ALL: OnceLock<Set> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Set::default();
        for set in [aft(), providers(), magic_context(), crate::notices::set()] {
            all.views.extend(set.views);
            all.templates.extend(set.templates);
            all.calls.extend(set.calls);
        }
        all
    })
}

/// A call on its way from its first word to its end.
#[derive(Clone)]
struct Living {
    name: String,
    pin: Option<String>,
    whole: Call,
    now: Call,
}

impl Living {
    /// One more thing about it becomes known, or is lost again.
    fn lives(&mut self, random: &mut Random) {
        let whole = &self.whole;
        match random.below(9) {
            0 | 1 => self.now.runs = true,
            2 => self.now.start = Some(Arc::new(json!({ "path": "src", "exitCode": 0 }))),
            3 | 4 => self.now.record.clone_from(&whole.record),
            5 | 6 => {
                self.now.end.clone_from(&whole.end);
                self.now.runs = false;
            }
            7 => self.now.completion.clone_from(&whole.completion),
            _ => match random.below(6) {
                0 => self.now.record = None,
                1 => self.now.runs = false,
                2 => self.now.end = Some(End::Unanswered("stopped".into())),
                3 => self.now.end = Some(End::Answered { failed: true }),
                4 => self.now.record = Some(Arc::new(json!({ "outcome": "held" }))),
                _ => self.now.plain_below = random.below(4) as u8,
            },
        }
    }
}

struct World {
    phone: Phone,
    calls: Vec<Living>,
    first: usize,
    random: Random,
}

impl World {
    fn new(seed: u64) -> Self {
        let mut random = Random::new(seed);
        let all = everything();
        let calls = (0..40).map(|nth| {
            let (key, pin, whole) = &all.calls[random.below(all.calls.len())];
            let now = Call {
                is_notice: whole.is_notice,
                input: whole.input.clone(),
                shortened: whole.shortened.clone(),
                ..Call::default()
            };
            Living {
                name: format!("{nth} {key}"),
                pin: pin.clone(),
                whole: whole.clone(),
                now: if random.once_in(2) {
                    whole.clone()
                } else {
                    now
                },
            }
        });
        let calls = calls.collect();
        let computer = Computer {
            views: all.views.clone(),
            templates: all.templates.clone(),
        };
        let computers = [studio(), ComputerKey::from("key-of-laptop")];
        let computers = computers.map(|key| (key, computer.clone())).into();
        let mut world = Self {
            phone: Phone::new(computers, Store::default()),
            calls,
            first: 30,
            random,
        };
        world.opens();
        world
    }

    fn opens(&mut self) {
        let pins: Vec<&str> = (self.calls.iter())
            .filter_map(|call| call.pin.as_deref())
            .collect();
        self.phone.opens(&pins);
        self.shows();
    }

    fn shows(&mut self) {
        let first = self.first;
        let wants = self.calls.iter().enumerate().map(|(nth, call)| {
            let on_screen = (first..first + 8).contains(&nth);
            want(&call.name, call.pin.as_deref(), call.now.clone(), on_screen)
        });
        self.phone.shows_rows(wants.collect());
    }

    fn anything(&mut self, seen: &mut Seen) {
        let phone = &mut self.phone;
        match self.random.below(30) {
            0..10 => {
                let place = self.random.below(self.calls.len());
                self.calls[place].lives(&mut self.random);
                self.shows();
            }
            10..14 => {
                self.first = self.random.below(self.calls.len() - 8);
                self.shows();
            }
            14 => {
                seen.insert("opened again");
                self.opens();
            }
            15 | 16 => phone.event(Event::Answers(studio())),
            17 => {
                seen.insert("silent");
                phone.away.retain(|(_, computer, _)| *computer != studio());
                phone.event(Event::Silent(studio()));
            }
            18 => {
                // The maker makes a card better, or it goes.
                let all = everything();
                let pins: Vec<&String> = all.views.keys().collect();
                let pin = self.random.one_of(&pins);
                let rows: Vec<&Value> = (all.views.values())
                    .filter_map(|view| view.get("row"))
                    .collect();
                let row = self.random.one_of(&rows).as_str();
                let revision = 10 + self.random.below(20) as u64;
                let better = view(revision, row, None);
                let gone = self.random.once_in(4);
                let answer = if gone { json!("unknown") } else { better };
                seen.insert("better");
                for computer in phone.computers.values_mut() {
                    computer.views.insert(pin.clone(), answer.clone());
                }
            }
            19 => {
                let digests: Vec<String> = phone.store.templates.keys().cloned().collect();
                if !digests.is_empty() {
                    let digest = &digests[self.random.below(digests.len())];
                    seen.insert("damaged");
                    phone.store.templates.insert(digest.clone(), b"{}".to_vec());
                }
            }
            20 => phone.store.is_full = !phone.store.is_full,
            21 => {
                seen.insert("moved");
                let laptop = ComputerKey::from("key-of-laptop");
                phone.event(Event::Answers(laptop.clone()));
                phone.event(Event::Moved(chat(), laptop));
            }
            22 => {
                seen.insert("started anew");
                phone.starts_again();
                self.opens();
            }
            23 | 24 => {
                let call = &self.calls[self.random.below(self.calls.len())];
                let page = PageCall {
                    name: call.name.as_str().into(),
                    pin: call.pin.as_deref().map(Pin::from),
                    call: Arc::new(call.now.clone()),
                    ..crate::stranger::page_call(json!({}))
                };
                phone.event(Event::Page(chat(), Some(page.into())));
                if matches!(phone.screen().page, Some(Page::Card(_))) {
                    seen.insert("page");
                }
            }
            25 => phone.event(Event::Page(chat(), None)),
            _ => {
                let time = self.random.one_of(&[1, 20, 49, 50, 1_000, 60_000]);
                phone.waits(time);
            }
        }
    }

    /// Some of what is on its way arrives, in any order, or is lost.
    fn arrives(&mut self, seen: &mut Seen) {
        for _ in 0..self.random.below(4) {
            if self.phone.away.is_empty() {
                return;
            }
            let place = self.random.below(self.phone.away.len());
            let fate = match self.random.below(8) {
                0 => Fate::Nothing,
                1 => Fate::Nonsense,
                _ => Fate::Good,
            };
            if fate != Fate::Good {
                seen.insert("lost");
            }
            self.phone.answer(place, fate);
        }
        if self.random.once_in(2) {
            self.phone.reads();
        }
    }
}

#[test]
fn whatever_happens_the_promises_hold() {
    let all = Mutex::new(Seen::new());
    cases("whatever_happens", 60, |case| {
        let mut seen = Seen::new();
        let mut world = World::new(case);
        for _ in 0..120 {
            world.anything(&mut seen);
            world.arrives(&mut seen);
            let screen = world.phone.screen();
            if screen.rows.values().any(|row| row.card.is_some()) {
                seen.insert("card");
            }
        }
        // Once everything is good again, everything that can have a card has one.
        world.phone.store.is_full = false;
        world.phone.event(Event::Answers(studio()));
        let laptop = ComputerKey::from("key-of-laptop");
        world.phone.event(Event::Answers(laptop));
        for call in &mut world.calls {
            call.now = call.whole.clone();
        }
        world.opens();
        world.phone.comes_to_rest();
        for want in &world.phone.screen().wants {
            if !want.on_screen {
                continue;
            }
            let view = (want.pin.as_ref()).map(|pin| {
                let computer = &world.phone.computers[&studio()];
                computer.views[&**pin].clone()
            });
            // One that a random maker has made better may not fit to its call.
            let is_recorded = (want.pin.as_ref())
                .is_some_and(|pin| view.as_ref() == everything().views.get(&**pin));
            let has_row = view.is_some_and(|view| view.get("row").is_some());
            let can = want.call.is_notice || want.call.end.is_some() || want.call.runs;
            if is_recorded && has_row && can {
                let row = world.phone.row(&want.name);
                assert!(row.card.is_some(), "{} is plain", want.name);
            }
        }
        all.lock().expect("no other thread panicked").extend(seen);
    });
    if std::env::var("PHONE_DISPLAY_CASE").is_err() {
        let seen = all.into_inner().expect("no thread panicked");
        let expected = [
            "better",
            "card",
            "damaged",
            "lost",
            "moved",
            "opened again",
            "page",
            "silent",
            "started anew",
        ];
        assert_eq!(seen, expected.into());
    }
}
