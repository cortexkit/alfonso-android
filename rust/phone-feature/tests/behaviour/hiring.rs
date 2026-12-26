//! Hiring in the toy world: one press hires one Fonso, whatever becomes of the answers and of the app.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use phone_feature::world::{Dice, Promise, Said, Toy, run, run_one};
use phone_feature::{
    Call, ComputerKey, Event, Facts, Feature, Heard, HireRequest, Millis, Now, OpenHire, Order,
    PageNumber, Random, Stage, Standing,
};
use serde_json::{Value, json};

#[derive(Clone, Debug)]
enum OnOffice {
    Hire,
    Again(String),
    Seen(String),
}

/// A page with one button, and what became of each press.
struct Office {
    random: Random,
    page: Option<(PageNumber, ComputerKey)>,
    /// It doesn't wait until the last hires are known.
    is_hasty: bool,
}

type Shown = Option<Arc<[OpenHire]>>;

impl Feature for Office {
    const NAME: &'static str = "office";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = ComputerKey;
    type Input = OnOffice;
    type Page = Shown;

    fn new(random: Random) -> Self {
        Self {
            random,
            page: None,
            is_hasty: false,
        }
    }

    fn hears(
        &mut self,
        event: Event<ComputerKey, OnOffice>,
        facts: &Arc<Facts>,
        _: Now,
    ) -> Vec<Order<ComputerKey, Shown>> {
        let mut orders = Vec::new();
        match event {
            Event::Opened(page, computer) => self.page = Some((page, computer)),
            Event::Closed(_) => self.page = None,
            Event::Input(_, OnOffice::Hire) if facts.hires.is_some() || self.is_hasty => {
                let (_, computer) = self.page.clone().expect("it's open");
                let key = u64::from_be_bytes(self.random.bytes()).to_string();
                orders.push(Order::Hire(HireRequest {
                    params: json!({"request_key": key, "name": "Kestrel"}).to_string(),
                    key,
                    computer,
                    standing: Standing::Free,
                    instead_of: None,
                }));
            }
            Event::Input(_, OnOffice::Again(key)) => orders.push(Order::HireAgain(key)),
            Event::Input(_, OnOffice::Seen(key)) => orders.push(Order::HireSeen(key)),
            _ => {}
        }
        if let Some((page, _)) = self.page {
            orders.push(Order::Shows(page, facts.hires.clone()));
        }
        orders
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}

/// The computers, with the Fonso of each key.
#[derive(Default)]
struct Hired {
    /// What each request was, and how often it has come.
    requests: BTreeMap<String, (ComputerKey, String, u32)>,
    /// With how many Fonsos.
    fonsos: BTreeMap<String, u32>,
    /// The person has read how these have ended.
    seen: BTreeSet<String>,
    wrong: Option<String>,
    is_hasty: bool,
}

impl Toy for Hired {
    type Feature = Office;

    fn begins(&self, random: Random) -> Office {
        Office {
            is_hasty: self.is_hasty,
            ..Office::new(random)
        }
    }

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<ComputerKey> {
        dice.one_of(&facts.computers).map(|its| its.key.clone())
    }

    fn does(&mut self, page: &Shown, dice: &mut Dice) -> Option<OnOffice> {
        let open = page.iter().flat_map(|all| all.iter());
        let rests = open.filter(|its| matches!(its.now.stage, Stage::Rests(_)));
        let rests: Vec<&OpenHire> = rests.collect();
        let Some(one) = dice.one_of(&rests).filter(|_| dice.once_in(2)) else {
            return Some(OnOffice::Hire);
        };
        let key = one.key.to_string();
        if one.now.standing == Standing::Settled {
            self.seen.insert(key.clone());
            return Some(OnOffice::Seen(key));
        }
        Some(match dice.once_in(3) {
            true => OnOffice::Seen(key),
            false => OnOffice::Again(key),
        })
    }

    fn answers(&mut self, _: &ComputerKey, call: &Call) -> Said {
        panic!("nobody asks {call:?}");
    }

    fn frame(&mut self, _: &ComputerKey, _: &Call) -> Option<Vec<u8>> {
        None
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        let key = params["request_key"].as_str().expect("a key").to_owned();
        let new = || (computer.clone(), call.params.clone(), 0);
        let request = self.requests.entry(key.clone()).or_insert_with(new);
        if (&request.0, &request.1) != (computer, &call.params) {
            self.wrong = Some(format!("{key} has come with other bytes"));
        }
        request.2 += 1;
        let agent = format!("agent_{key}");
        // It says the same to a key for ever, but for a hire that has stopped in the middle, which goes on with the next request.
        let answer = match (key.len() + usize::from(key.as_bytes()[0])) % 3 {
            0 => json!({"state": "refused", "code": "folder_not_approved"}),
            1 if request.2 == 1 => {
                self.fonsos.insert(key, 1);
                json!({"state": "failed", "step": "d", "code": "start_failed", "agent_id": agent})
            }
            _ => {
                self.fonsos.entry(key).or_insert(1);
                json!({"state": "started", "agent_id": agent})
            }
        };
        Said::Body(json!({ "result": answer }).to_string().into())
    }

    fn moves(&mut self, _: &mut Dice) {}

    fn holds(&self, _: Option<&Shown>, _: &Facts) -> Result<(), String> {
        self.wrong.clone().map_or(Ok(()), Err)
    }

    /// Whoever was hired stands on the page, or the person has read it before. And for whoever it says was hired, somebody was.
    fn is_right(&self, _: &ComputerKey, page: &Shown, facts: &Facts) -> Result<(), String> {
        let hires = page.as_ref().ok_or("nobody knows the last hires")?;
        for hire in hires.iter() {
            let is_there = self.fonsos.contains_key(&*hire.key);
            match &hire.now.stage {
                Stage::Hiring { .. } => return Err(format!("{hire:?} still goes")),
                Stage::Rests(Heard::Started { .. }) if !is_there => {
                    return Err(format!("nobody was hired with {hire:?}"));
                }
                _ => {}
            }
        }
        for key in self.fonsos.keys() {
            let computer = &self.requests[key].0;
            let is_on_the_page = hires.iter().any(|hire| *hire.key == **key);
            // A computer that was unpaired in between has a new number. Its hires went with the old one.
            let is_old = facts
                .computer_with_key(computer)
                .is_none_or(|its| its.id.0 > 3);
            if !is_on_the_page && !self.seen.contains(key) && !is_old {
                return Err(format!(
                    "somebody was hired with {key}, and nobody knows it"
                ));
            }
        }
        Ok(())
    }
}

#[test]
fn each_press_hires_one_fonso_and_the_page_knows_it() {
    run(|_| Hired::default(), 0..1_000);
}

/// The same hire can be among those of the last start. Under another key the computer would hire twice.
#[test]
fn a_page_that_hires_before_the_last_hires_are_known_is_found() {
    let hasty = |_: &mut Dice| Hired {
        is_hasty: true,
        ..Hired::default()
    };
    let broken = (0..300).find_map(|seed| run_one(hasty, seed).err());
    let promise = broken.expect("somebody notices it").promise;
    assert_eq!(promise, Promise::ItHiresOnlyWhenTheLastOnesAreKnown);
}
