//! Moving Fonsos to other computers, in the toy world.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use phone_all::{Journey, JourneyPage, OnJourney, OpenJourney};
use phone_feature::world::{Dice, Said, Toy, computer, fonso, run};
use phone_feature::{
    Call, Change, Computer, ComputerId, ComputerKey, Event, Facts, Failure, Feature, FonsoId,
    LONGEST_CHECK, Offers, OnTheWay, Order, Random, TapEnd, WhereNow,
};
use phone_journey::{CardState, List, OutOfReach, Page, Says, StartState, Stop};
use serde_json::{Value, json};

use crate::by_hand::{PAGE, Phone, facts};

/// A computer of the person that this phone isn't paired with.
const STRANGE: &str = "ffffffffffffffffffffffffffffffff";

fn key(number: usize) -> ComputerKey {
    format!("{number:064x}").into()
}

/// What the computers call each other. It's made as in the toy world.
fn machine(key: &ComputerKey) -> Arc<str> {
    key.as_str()[32..].into()
}

#[derive(Clone, Debug)]
struct Move {
    cut: String,
    key: String,
    fonso: String,
    from: ComputerKey,
    to: String,
    step: &'static str,
    is_stopping: bool,
}

impl Move {
    fn is_over(&self) -> bool {
        matches!(self.step, "released" | "aborted")
    }

    fn record(&self) -> Value {
        json!({
            "cut_id": self.cut, "agent_id": self.fonso, "side": "source", "step": self.step, "peer": self.to,
            "peer_name": "another one", "request_key": self.key, "hold": null, "detail": null, "reason": null,
            "abort_requested": self.is_stopping.then(|| json!({"reason": "operator"})),
        })
    }
}

type Reached = Rc<RefCell<BTreeMap<&'static str, usize>>>;

struct Computers {
    moves: Vec<Move>,
    /// Where the world has each Fonso. It says so whenever it makes the facts.
    on: RefCell<BTreeMap<FonsoId, ComputerKey>>,
    is_busy: bool,
    /// The person has turned to another tab, and then nothing is read.
    is_behind: bool,
    reached: Reached,
}

impl Computers {
    fn new(reached: &Reached) -> Self {
        Self {
            moves: Vec::new(),
            on: RefCell::default(),
            is_busy: false,
            is_behind: false,
            reached: reached.clone(),
        }
    }

    fn reaches(&self, what: &'static str) {
        *self.reached.borrow_mut().entry(what).or_default() += 1;
    }

    fn open(&self, fonso: &str) -> Option<&Move> {
        let mut all = self.moves.iter();
        all.find(|its| its.fonso == *fonso && !its.is_over())
    }

    fn starts(&mut self, at: &ComputerKey, params: &Value) -> Result<String, &'static str> {
        let text = |name: &str| params[name].as_str().expect("it's there").to_owned();
        let (fonso, key) = (text("agent_id"), text("request_key"));
        assert_eq!(key.len(), 32, "it's made by chance");
        if let Some(known) = self.moves.iter().find(|its| its.key == key) {
            return Ok(known.cut.clone());
        }
        if self.is_busy {
            return Err("agent_busy");
        }
        if self.on.borrow().get(&fonso.as_str().into()) != Some(at) {
            return Err("not_holder");
        }
        if self.open(&fonso).is_some() {
            return Err("move_in_progress");
        }
        let cut = format!("{:032x}", self.moves.len() + 1);
        self.moves.push(Move {
            cut: cut.clone(),
            key,
            fonso,
            from: at.clone(),
            to: text("to"),
            step: "preparing",
            is_stopping: false,
        });
        Ok(cut)
    }

    fn aborts(&mut self, at: &ComputerKey, params: &Value) -> Result<Value, &'static str> {
        let cut = params["cut_id"].as_str().expect("a move").to_owned();
        let mut all = self.moves.iter_mut();
        let its = all.find(|its| its.cut == cut && its.from == *at);
        let its = its.ok_or("unknown_move")?;
        if matches!(its.step, "releasing" | "released") {
            return Err("invalid_state");
        }
        its.is_stopping = !its.is_over();
        Ok(its.record())
    }
}

fn params(call: &Call) -> Value {
    assert_eq!(call.service, "entorhinal");
    serde_json::from_str(&call.params).expect("it's JSON")
}

impl Toy for Computers {
    type Feature = Journey;

    fn opens(&mut self, facts: &Facts, dice: &mut Dice) -> Option<OpenJourney> {
        let fonso = dice.one_of(&facts.fonsos)?.id.clone();
        self.is_behind = false;
        Some(OpenJourney { fonso })
    }

    fn does(&mut self, page: &JourneyPage, dice: &mut Dice) -> Option<OnJourney> {
        let page = &*page.its;
        let picked = page.sheet.as_ref().and_then(|its| its.picked.as_ref());
        let other = match dice.below(8) {
            0 => OnJourney::InFront(false),
            1 | 2 => OnJourney::InFront(true),
            3 => OnJourney::CloseSheet,
            4 => OnJourney::ReadAgain,
            5 => {
                let List::Are(targets) = &page.sheet.as_ref()?.list else {
                    return None;
                };
                OnJourney::Pick(dice.one_of(targets)?.member.clone())
            }
            _ => match (&page.card, picked) {
                (Some(card), _) => OnJourney::Stop(card.cut.clone()),
                (None, Some(picked)) => OnJourney::Start(picked.stamp),
                (None, None) => OnJourney::OpenSheet,
            },
        };
        if let OnJourney::InFront(is_in_front) = other {
            self.is_behind = !is_in_front;
        }
        Some(other)
    }

    fn answers(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params = params(call);
        let body = match call.operation {
            "agent.archive_targets" => {
                let target = |member: &str| json!({"box": member, "name": "another one", "can_take": true, "reasons": []});
                let mut all: Vec<_> = (1..=3).map(|nth| target(&machine(&key(nth)))).collect();
                all.push(target(STRANGE));
                json!({ "targets": all })
            }
            "agent.moves" => {
                let its = self.moves.iter().rev().filter(|its| its.from == *computer);
                json!({ "moves": its.map(Move::record).collect::<Vec<_>>() })
            }
            "agent.move_status" => {
                let cut = params["cut_id"].as_str().expect("a move");
                let mut its = self.moves.iter();
                match its.find(|its| its.cut == cut && its.from == *computer) {
                    Some(its) => its.record(),
                    None => return Said::Refused("unknown_move"),
                }
            }
            other => panic!("nobody asks for {other}"),
        };
        Said::Body(json!({ "result": body }).to_string().into())
    }

    fn frame(&mut self, _: &ComputerKey, call: &Call) -> Option<Vec<u8>> {
        panic!("nobody watches {}", call.operation)
    }

    fn changes(&mut self, computer: &ComputerKey, call: &Call) -> Said {
        let params = params(call);
        let result = match call.operation {
            "agent.move" => {
                let cut = self.starts(computer, &params);
                cut.map(|cut| json!({"cut_id": cut, "step": "preparing"}))
            }
            "agent.move_abort" => self.aborts(computer, &params),
            other => panic!("nobody changes {other}"),
        };
        match result {
            Ok(result) => {
                self.reaches(call.operation);
                Said::Body(json!({ "result": result }).to_string().into())
            }
            Err(code) => Said::Refused(code),
        }
    }

    fn moves(&mut self, dice: &mut Dice) {
        self.is_busy = dice.once_in(6);
        let on = self.on.borrow();
        for its in self.moves.iter_mut().filter(|its| !its.is_over()) {
            let holder = on.get(&its.fonso.as_str().into()).map(machine);
            let has_arrived = holder.as_deref() == Some(&*its.to);
            let is_there = holder == Some(machine(&its.from));
            its.step = match its.step {
                // It has gone elsewhere in this world, which knows nothing of the rules for moves.
                _ if !has_arrived && !is_there => "aborted",
                "releasing" => "released",
                _ if has_arrived => "releasing",
                _ if its.is_stopping => "aborted",
                "preparing" => "sealed",
                _ => "published",
            };
        }
    }

    fn where_now(&self, fonso: &FonsoId, on: &ComputerKey) -> WhereNow {
        self.on.borrow_mut().insert(fonso.clone(), on.clone());
        let moves = self.open(fonso.as_str()).map(|its| OnTheWay {
            cut: its.cut.as_str().into(),
            from: Some(machine(&its.from)),
            to: Some(its.to.as_str().into()),
            to_name: None,
        });
        WhereNow {
            on: Some(machine(on)),
            moves,
        }
    }

    fn holds(&self, page: Option<&JourneyPage>, facts: &Facts) -> Result<(), String> {
        let Some(page) = page else {
            return Ok(());
        };
        let page = &*page.its;
        if let Some(sheet) = &page.sheet
            && let List::Are(targets) = &sheet.list
        {
            for its in targets.iter() {
                let is_paired = (facts.computers.iter())
                    .any(|computer| computer.machine.as_ref() == Some(&its.member));
                let costs = its.costs.out_of_reach;
                if costs != (!is_paired).then_some(OutOfReach::NotPaired) {
                    return Err(format!("{its:?} is paired: {is_paired}"));
                }
            }
        }
        if let Some(card) = &page.card
            && let CardState::Moves { stop, .. } = &card.state
            && matches!(stop, Stop::Offered | Stop::TooLate)
        {
            let its = self.moves.iter().find(|its| *its.cut == *card.cut);
            let its = its.ok_or("nobody has this move")?;
            let now = facts.fonso(&page.fonso).map(|its| its.now.clone());
            let on = now.and_then(|its| its.on);
            if (*stop == Stop::Offered) != (on == Some(machine(&its.from))) {
                return Err(format!("{stop:?}, and it's on {on:?}: {its:?}"));
            }
            let from = facts.computer_with_key(&its.from);
            if from.is_none_or(|its| its.session.is_none()) {
                return Err(format!("{stop:?} without a session with its computer"));
            }
            if *stop == Stop::Offered {
                self.reaches("offers the stop");
            }
        }
        Ok(())
    }

    fn is_right(
        &self,
        what: &OpenJourney,
        page: &JourneyPage,
        facts: &Facts,
    ) -> Result<(), String> {
        let (name, page) = (&page.name, &*page.its);
        let fonso = facts.fonso(&what.fonso).ok_or("nobody knows it")?;
        if (&page.fonso, name) != (&what.fonso, &fonso.name) {
            return Err("another Fonso".to_owned());
        }
        if self.is_behind {
            return Ok(());
        }
        if let Some(start) = &page.start
            && matches!(start.state, StartState::Underway | StartState::InDoubt)
        {
            return Err(format!("{start:?}"));
        }
        match self.open(what.fonso.as_str()) {
            Some(its) => {
                let can_ask = facts.computer_with_key(&its.from).is_some();
                let card = page.card.as_ref().ok_or("it moves")?;
                let CardState::Moves { steps, .. } = &card.state else {
                    return Err(format!("it still moves: {card:?}"));
                };
                if *card.cut != *its.cut || page.row.is_some() || page.sheet.is_some() {
                    return Err(format!("{page:?}"));
                }
                if steps.is_empty() == can_ask {
                    return Err(format!("{card:?}, and its computer is there: {can_ask}"));
                }
                self.reaches("a card");
            }
            None => {
                let can_open = page.row.map(|its| its.can_open);
                if can_open != fonso.on.map(|_| true) {
                    return Err(format!("{can_open:?}, and it's on {:?}", fonso.on));
                }
                self.reaches("a row");
                if let Some(sheet) = &page.sheet {
                    match &sheet.list {
                        List::Are(targets) if targets.len() == 3 => self.reaches("a list"),
                        List::Failed => self.reaches("no list"),
                        list => return Err(format!("{list:?}")),
                    }
                }
            }
        }
        Ok(())
    }
}

#[test]
fn it_keeps_every_promise() {
    let reached = Reached::default();
    run(|_| Computers::new(&reached), 0..1_000);
    let reached = reached.borrow();
    println!("{reached:#?}");
    let count = |what| reached.get(what).copied().unwrap_or_default();
    for what in [
        "agent.move",
        "agent.move_abort",
        "offers the stop",
        "a card",
        "a row",
        "a list",
    ] {
        assert!(count(what) > 10, "{what}: {}", count(what));
    }
    assert!(count("no list") < count("a list"));
}

// Single cases

fn facts_with(computers: &[Computer], moves: Option<OnTheWay>) -> Facts {
    let ada = phone_feature::Fonso {
        now: WhereNow {
            on: Some(machine(&key(1))),
            moves,
        },
        ..fonso("ada", "Ada", Some(ComputerId(1)))
    };
    Facts {
        fonsos: Arc::new([ada]),
        ..facts(computers)
    }
}

fn two() -> [Computer; 2] {
    [
        computer(1, "studio", Some(5)),
        computer(2, "home-pc", Some(6)),
    ]
}

type Orders = Vec<Order<OpenJourney, JourneyPage>>;

/// What was kept, and what a `Find` brings back of it.
#[derive(Default)]
struct Kept(BTreeMap<String, Vec<u8>>);

impl Kept {
    fn brings(&mut self, phone: &mut Phone<Journey>, orders: Orders) -> Orders {
        let mut others = Vec::new();
        for order in orders {
            match order {
                Order::Find(key) => {
                    let found = self.0.get(&key.name).cloned().into();
                    others.extend(phone.hears(Event::Found(key, found)));
                }
                Order::Keep { key, about, value } => {
                    assert_eq!(about, Some(ComputerId(1)));
                    match value {
                        Some(value) => self.0.insert(key.name, value),
                        None => self.0.remove(&key.name),
                    };
                }
                other => others.push(other),
            }
        }
        others
    }
}

fn opened(kept: &mut Kept, facts: Facts) -> (Phone<Journey>, Orders) {
    let mut phone = Phone::new(Journey::new(Random::system()), facts.clone());
    // The first facts have asked for what was kept, and nobody has heard it.
    phone.feature = Journey::new(Random::system());
    let orders = phone.hears(Event::Facts);
    let mut others = kept.brings(&mut phone, orders);
    let fonso = "ada".into();
    let orders = phone.hears(Event::Opened(PAGE, OpenJourney { fonso }));
    others.extend(kept.brings(&mut phone, orders));
    (phone, others)
}

fn page(phone: &Phone<Journey>) -> &Page {
    &phone.page().its
}

/// The sheet is open, and home-pc is chosen.
fn at_the_sheet(kept: &mut Kept, facts: Facts) -> Phone<Journey> {
    let (mut phone, orders) = opened(kept, facts);
    assert_eq!(orders, []);
    let orders = phone.hears(Event::Input(PAGE, OnJourney::OpenSheet));
    let [
        Order::Ask {
            number,
            call,
            session,
            ..
        },
    ] = &orders[..]
    else {
        panic!("{orders:?}");
    };
    assert_eq!((call.operation, *session), ("agent.archive_targets", 5));
    let target = |nth| json!({"box": &*machine(&key(nth)), "name": "x", "can_take": true});
    let list = json!({"targets": [target(1), target(2)]});
    phone.hears(Event::Answered(*number, Ok(list.to_string().into())));
    phone
}

fn starts(kept: &mut Kept, phone: &mut Phone<Journey>) -> Option<phone_feature::Tap> {
    let picked = page(phone).sheet.as_ref()?.picked.clone()?;
    let orders = phone.hears(Event::Input(PAGE, OnJourney::Start(picked.stamp)));
    let keeps = orders
        .iter()
        .position(|its| matches!(its, Order::Keep { .. }));
    let taps = orders.iter().position(|its| matches!(its, Order::Tap(_)));
    assert!(keeps < taps || taps.is_none(), "the line comes first");
    let orders = kept.brings(phone, orders);
    orders.into_iter().find_map(|its| match its {
        Order::Tap(tap) => Some(tap),
        _ => None,
    })
}

/// The computer asks the person before it answers, so it gets all of the time that there is.
#[test]
fn a_start_leaves_once_and_has_time_for_the_check() {
    let mut kept = Kept::default();
    let mut phone = at_the_sheet(&mut kept, facts_with(&two(), None));
    let tap = starts(&mut kept, &mut phone).expect("it leaves");
    assert_eq!(tap.computer, ComputerId(1));
    assert_eq!(tap.until, Some(phone.now.steady + 30_000));
    let Change::Call { call, check, .. } = tap.change else {
        panic!("a call");
    };
    assert_eq!((call.operation, check), ("agent.move", Some(LONGEST_CHECK)));
    assert_eq!(starts(&mut kept, &mut phone), None);
    let refused = TapEnd::Refused {
        code: "operator_declined".to_owned(),
        detail: None,
        message: None,
    };
    phone.hears(Event::Tapped(tap.number, refused));
    let start = page(&phone).start.as_ref().map(|its| its.state.clone());
    let declined = phone_journey::Refusal::Declined;
    assert_eq!(start, Some(StartState::Refused(declined)));
}

/// The phone was switched off while the computer asked the person.
#[test]
fn a_start_is_looked_for_after_a_new_start_of_the_app() {
    let mut kept = Kept::default();
    let mut phone = at_the_sheet(&mut kept, facts_with(&two(), None));
    let tap = starts(&mut kept, &mut phone).expect("it leaves");
    let Change::Call { call, .. } = tap.change else {
        panic!("a call");
    };
    let request = params(&call)["request_key"].clone();
    assert_eq!(kept.0.len(), 1);

    let (mut phone, orders) = opened(&mut kept, facts_with(&two(), None));
    let start = page(&phone).start.as_ref().map(|its| its.state.clone());
    assert_eq!(start, Some(StartState::InDoubt));
    let [Order::Ask { number, call, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    assert_eq!(call.operation, "agent.moves");
    let its = Move {
        cut: "c".to_owned(),
        key: request.as_str().expect("a key").to_owned(),
        fonso: "ada".to_owned(),
        from: key(1),
        to: machine(&key(2)).to_string(),
        step: "exported",
        is_stopping: false,
    };
    let list = json!({"moves": [its.record()]}).to_string();
    let orders = phone.hears(Event::Answered(*number, Ok(list.into())));
    kept.brings(&mut phone, orders);
    assert!(page(&phone).start.is_none());
    let card = page(&phone).card.as_ref().expect("it moves");
    assert!(matches!(
        card.state,
        CardState::Moves {
            stop: Stop::Offered,
            ..
        }
    ));
    assert!(kept.0.is_empty(), "its end is known");
}

/// One that is paired anew is another computer to the core, which has thrown away what was kept about the old one.
#[test]
fn a_computer_that_was_paired_anew_is_asked_for_its_line_again() {
    let mut kept = Kept::default();
    let (mut phone, _) = opened(&mut kept, facts_with(&two(), None));
    let [studio, home_pc] = two();
    let studio = Computer {
        id: ComputerId(9),
        session: Some(8),
        ..studio
    };
    let orders = phone.learns(facts_with(&[studio.clone(), home_pc], None));
    let finds = |its: &Order<_, _>| match its {
        Order::Find(line) => line.name.ends_with(studio.key.as_str()),
        _ => false,
    };
    assert_eq!(orders.iter().filter(|its| finds(its)).count(), 1);
}

/// In the first seconds of a session the services say one after the other what they offer.
#[test]
fn the_row_waits_until_the_computer_has_said_what_it_offers() {
    let [studio, _] = two();
    let row = |offers: Offers| {
        let studio = Computer {
            offers,
            ..studio.clone()
        };
        let (phone, _) = opened(&mut Kept::default(), facts_with(&[studio], None));
        page(&phone).row.map(|its| its.can_open)
    };
    let all = [
        "archive_targets",
        "move",
        "moves",
        "move_status",
        "move_abort",
    ];
    let offers = |count: usize, is_settled| {
        let names = [
            "agent.archive_targets",
            "agent.move",
            "agent.moves",
            "agent.move_status",
            "agent.move_abort",
        ];
        assert_eq!(names.len(), all.len());
        let its = names.into_iter().take(count);
        Offers::new(its.map(|its| ("entorhinal", its)), is_settled)
    };
    assert_eq!(row(offers(3, false)), None);
    assert_eq!(row(offers(3, true)), None);
    assert_eq!(row(offers(4, false)), Some(true));
    assert_eq!(row(offers(5, true)), Some(true));
}

/// The page goes on below a sheet, such as "Verify it's you", and rests behind another tab and in the back.
#[test]
fn the_state_is_read_while_the_tab_is_in_front() {
    let way = OnTheWay {
        cut: "c".into(),
        from: Some(machine(&key(1))),
        to: Some(machine(&key(2))),
        to_name: None,
    };
    let there = facts_with(&two(), Some(way));
    let (mut phone, orders) = opened(&mut Kept::default(), there.clone());
    let [Order::Ask { number, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    let below = Facts {
        on_top: Some(PAGE + 1),
        ..there.clone()
    };
    assert_eq!(phone.learns(below.clone()), []);
    let orders = phone.hears(Event::Input(PAGE, OnJourney::InFront(false)));
    assert_eq!(orders, [Order::Forget(*number)]);
    let orders = phone.hears(Event::Input(PAGE, OnJourney::InFront(true)));
    let [Order::Ask { number, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    let back = Facts {
        in_front: false,
        ..below
    };
    assert_eq!(phone.learns(back), [Order::Forget(*number)]);
}

/// A list that can't be read is said, and another computer that this phone isn't paired with is named as such.
#[test]
fn the_list_says_what_the_phone_knows() {
    let mut kept = Kept::default();
    let [studio, _] = two();
    let phone = at_the_sheet(&mut kept, facts_with(&[studio], None));
    let sheet = page(&phone).sheet.as_ref().expect("it's open");
    let List::Are(targets) = &sheet.list else {
        panic!("a list");
    };
    assert_eq!(
        targets[0].says,
        Says::CanTake {
            is_paired: Some(false)
        }
    );
    assert_eq!(targets[0].costs.out_of_reach, Some(OutOfReach::NotPaired));

    let (mut phone, _) = opened(&mut kept, facts_with(&two(), None));
    let orders = phone.hears(Event::Input(PAGE, OnJourney::OpenSheet));
    let [Order::Ask { number, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    phone.hears(Event::Answered(*number, Err(Failure::TooSlow)));
    let list = page(&phone).sheet.as_ref().map(|its| its.list.clone());
    assert_eq!(list, Some(List::Failed));
}

/// The lists of Fonsos don't always say on which computer one is, and then its id counts.
#[test]
fn an_id_says_which_computer_is_meant_only_when_one_has_it() {
    let mut kept = Kept::default();
    // The lists put it on no paired computer, and one that answers says by its id where it is.
    let mut nowhere = facts_with(&two(), None);
    let mut fonsos = nowhere.fonsos.to_vec();
    fonsos[0].on = None;
    nowhere.fonsos = fonsos.into();
    let (phone, _) = opened(&mut kept, nowhere.clone());
    assert!(page(&phone).row.is_some());

    // Two with the same id: nobody knows which is meant.
    let [studio, home_pc] = two();
    let twin = Computer {
        machine: studio.machine.clone(),
        ..home_pc
    };
    nowhere.computers = [studio.clone(), twin.clone()].into();
    let (phone, _) = opened(&mut kept, nowhere);
    assert!(page(&phone).row.is_none());

    let mut phone = opened(&mut kept, facts_with(&[studio, twin], None)).0;
    let orders = phone.hears(Event::Input(PAGE, OnJourney::OpenSheet));
    let [Order::Ask { number, .. }] = &orders[..] else {
        panic!("{orders:?}");
    };
    let own = json!({"targets": [{"box": &*machine(&key(1)), "name": "x", "can_take": true}]});
    phone.hears(Event::Answered(*number, Ok(own.to_string().into())));
    let list = page(&phone).sheet.as_ref().map(|its| its.list.clone());
    assert_eq!(list, Some(List::Failed));
}
