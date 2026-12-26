//! What the toy world does with something small that a computer is owed: it stands in the facts at once, the computer hears it once when it's
//! there, also after a new start, and a refusal takes it back.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use phone_feature::world::{Dice, Promise, Said, Toy, run, run_one};
use phone_feature::{
    Call, ComputerId, ComputerKey, Event, Facts, Feature, Millis, Now, Order, Owed, PageNumber,
    Random, SawNotices,
};

/// Every notice that is put away here, and whether its computer has heard it.
type Away = BTreeSet<(ComputerKey, i64, bool)>;

/// Puts notices away.
struct Notices {
    page: Option<PageNumber>,
    is_broken: bool,
}

impl Feature for Notices {
    const NAME: &'static str = "notices";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = ();
    type Input = (ComputerId, i64);
    type Page = (Away, usize);

    fn new(_: Random) -> Self {
        Self {
            page: None,
            is_broken: false,
        }
    }

    fn hears(
        &mut self,
        event: Event<(), (ComputerId, i64)>,
        facts: &Arc<Facts>,
        now: Now,
    ) -> Vec<Order<(), (Away, usize)>> {
        let mut orders = Vec::new();
        match event {
            Event::Opened(page, ()) => self.page = Some(page),
            Event::Closed(_) => self.page = None,
            Event::Input(_, (computer, notice)) => {
                orders.push(Order::Owes(computer, Owed::NoticeDismissed { notice }));
                if facts.in_front {
                    orders.push(Order::SawNotices(SawNotices {
                        computer,
                        asked: now.steady,
                        settled: vec![notice],
                        waiting: Vec::new(),
                        back_to: None,
                    }));
                }
                if self.is_broken {
                    let room = "a room".to_owned();
                    orders.push(Order::Owes(computer, Owed::RoomRead { room, through: 1 }));
                }
            }
            _ => {}
        }
        if let Some(page) = self.page {
            let away = facts.owed.iter().map(|its| {
                let Owed::NoticeDismissed { notice } = its.what else {
                    panic!("nothing else is owed: {its:?}");
                };
                (its.computer.clone(), notice, its.is_heard)
            });
            orders.push(Order::Shows(page, (away.collect(), facts.not_owed.len())));
        }
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}

/// How often each of them has happened.
#[derive(Default)]
struct Seen {
    waiting: Cell<u32>,
    heard: Cell<u32>,
    refused: Cell<u32>,
}

#[derive(Default)]
struct Computers {
    last: i64,
    heard: Vec<(ComputerKey, i64)>,
    is_broken: bool,
    seen: Rc<Seen>,
}

impl Toy for Computers {
    type Feature = Notices;

    fn begins(&self, _: Random) -> Notices {
        Notices {
            page: None,
            is_broken: self.is_broken,
        }
    }

    fn opens(&mut self, _: &Facts, _: &mut Dice) -> Option<()> {
        Some(())
    }

    fn does(
        &mut self,
        (away, refused): &(Away, usize),
        dice: &mut Dice,
    ) -> Option<(ComputerId, i64)> {
        let count = |cell: &Cell<u32>, is_so: bool| cell.set(cell.get() + u32::from(is_so));
        count(&self.seen.waiting, away.iter().any(|its| !its.2));
        count(&self.seen.refused, *refused > 0);
        self.last += 1;
        Some((ComputerId(dice.below(3) as u32 + 1), self.last))
    }

    fn answers(&mut self, _: &ComputerKey, _: &Call) -> Said {
        Said::Refused("not_known")
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, _: &ComputerKey, _: &Call) -> Said {
        Said::Refused("not_known")
    }

    fn hears_of(&mut self, computer: &ComputerKey, what: &Owed) -> Said {
        let Owed::NoticeDismissed { notice } = what else {
            return Said::Refused("not_known");
        };
        let its = (computer.clone(), *notice);
        assert!(!self.heard.contains(&its), "it hears each once");
        self.heard.push(its);
        self.seen.heard.set(self.seen.heard.get() + 1);
        Said::Body(b"{}".to_vec())
    }

    fn moves(&mut self, _: &mut Dice) {}

    fn is_right(&self, (): &(), (away, _): &(Away, usize), _: &Facts) -> Result<(), String> {
        let has_heard =
            |its: &(ComputerKey, i64, bool)| its.2 && self.heard.contains(&(its.0.clone(), its.1));
        match away.iter().all(has_heard) {
            true => Ok(()),
            false => Err(format!(
                "a computer that is there hasn't heard all of {away:?}"
            )),
        }
    }
}

#[test]
fn what_is_owed_reaches_its_computer_once_and_stands_in_the_facts() {
    let seen = Rc::new(Seen::default());
    let computers = |_: &mut Dice| Computers {
        seen: seen.clone(),
        ..Computers::default()
    };
    run(computers, 0..300);
    let counts = [&seen.waiting, &seen.heard, &seen.refused].map(|count| count.get());
    assert!(counts.iter().all(|count| *count > 50), "{counts:?}");
}

#[test]
fn a_feature_owes_only_what_it_may() {
    let computers = |_: &mut Dice| Computers {
        is_broken: true,
        ..Computers::default()
    };
    let broken = (0..300).find_map(|seed| run_one(computers, seed).err());
    let broken = broken.expect("somebody has noticed it");
    assert_eq!(broken.promise, Promise::ItOwesOnlyWhatItMay);
}
