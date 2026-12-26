//! What the toy world does for a page that shows the rules of Service Connections: it reads them, and carries a removal from the question
//! to its end.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use phone_feature::world::{Dice, Said, Toy, run};
use phone_feature::{
    Call, ComputerKey, Event, Facts, Feature, GoTo, Millis, Now, Order, PageNumber, Random,
    Removable,
};
use phone_wire::services::PLEXUS;

type Rules = Vec<(Arc<str>, Removable)>;

/// Shows them, and leads to the question.
#[derive(Default)]
struct Shows(Option<(PageNumber, ComputerKey)>);

impl Feature for Shows {
    const NAME: &'static str = "rules";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = ComputerKey;
    type Input = Arc<str>;
    type Page = Rules;

    fn new(_: Random) -> Self {
        Self::default()
    }

    fn hears(
        &mut self,
        event: Event<ComputerKey, Arc<str>>,
        facts: &Arc<Facts>,
        _: Now,
    ) -> Vec<Order<ComputerKey, Rules>> {
        let mut orders = Vec::new();
        match event {
            Event::Opened(page, computer) => {
                orders.push(Order::ServiceRules(page, Some(computer.clone())));
                self.0 = Some((page, computer));
            }
            Event::Closed(_) => self.0 = None,
            Event::Input(_, id) => {
                let (_, computer) = self.0.clone().expect("a page is open");
                let module = PLEXUS.into();
                orders.push(Order::GoTo(GoTo::Removal {
                    computer,
                    module,
                    id,
                }));
            }
            _ => {}
        }
        if let Some((page, computer)) = &self.0 {
            let its = facts.service_rules.as_ref();
            let its = its.filter(|its| its.computer == *computer);
            let rules = its.map(|its| its.rules.clone()).unwrap_or_default();
            orders.push(Order::Shows(*page, rules));
        }
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}

const FREE: Removable = Removable::Offered {
    asks_the_person: true,
};

/// How often each of them stood on a page, and how many were removed.
#[derive(Default)]
struct Seen {
    underway: Cell<u32>,
    removed: Cell<u32>,
    gone: Cell<u32>,
}

struct Computers {
    rules: BTreeMap<ComputerKey, Rules>,
    last: u32,
    seen: Rc<Seen>,
}

impl Toy for Computers {
    type Feature = Shows;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<ComputerKey> {
        let its = dice.one_of(&facts.computers)?.key.clone();
        let rules = self.rules.entry(its.clone()).or_default();
        self.last += 1;
        rules.push((format!("rule-{}", self.last).into(), FREE));
        Some(its)
    }

    fn does(&mut self, page: &Rules, dice: &mut Dice) -> Option<Arc<str>> {
        Some(dice.one_of(page)?.0.clone())
    }

    fn answers(&mut self, _: &ComputerKey, _: &Call) -> Said {
        unreachable!("nothing is asked")
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, _: &ComputerKey, _: &Call) -> Said {
        unreachable!("nothing is tapped")
    }

    fn service_rules(&self, computer: &ComputerKey) -> Rules {
        self.rules.get(computer).cloned().unwrap_or_default()
    }

    fn removes(&mut self, computer: &ComputerKey, module: &str, id: &str) {
        assert_eq!(module, PLEXUS);
        let rules = self.rules.get_mut(computer).expect("it has rules");
        let before = rules.len();
        rules.retain(|(its, _)| **its != *id);
        assert_eq!(rules.len() + 1, before, "it's removed once");
        self.seen.gone.set(self.seen.gone.get() + 1);
    }

    fn moves(&mut self, _: &mut Dice) {}

    fn holds(&self, page: Option<&Rules>, _: &Facts) -> Result<(), String> {
        for (_, removable) in page.into_iter().flatten() {
            let count = match removable {
                Removable::Underway => &self.seen.underway,
                Removable::Removed => &self.seen.removed,
                _ => continue,
            };
            count.set(count.get() + 1);
        }
        Ok(())
    }

    fn is_right(&self, computer: &ComputerKey, page: &Rules, facts: &Facts) -> Result<(), String> {
        let is_paired = facts.computer_with_key(computer).is_some();
        let expected = match is_paired {
            true => self.service_rules(computer),
            false => Vec::new(),
        };
        match *page == expected {
            true => Ok(()),
            false => Err(format!("{page:?} and not {expected:?}")),
        }
    }
}

#[test]
fn a_removal_goes_from_the_question_to_the_next_reading() {
    let seen = Rc::new(Seen::default());
    let computers = |_: &mut Dice| Computers {
        rules: BTreeMap::new(),
        last: 0,
        seen: seen.clone(),
    };
    run(computers, 0..500);
    let counts = [&seen.underway, &seen.removed, &seen.gone].map(Cell::get);
    println!("{counts:?}");
    assert!(counts.iter().all(|count| *count > 50), "{counts:?}");
}
