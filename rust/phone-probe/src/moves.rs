//! Moving a Fonso to another computer, as a script does it: look which one can take it, start, follow the steps, and stop.

use phone_all::{JourneyPage, OnJourney};
use phone_core::FonsoId;
use phone_journey::{
    Busy, Card, CardState, List, OutOfReach, Page, Refusal as No, Says, Stamp, StartState, Step,
    StepNote, Stop, StopFailed, Stuck, Target, WhyStopped,
};
use serde_json::{Value, json};

use crate::lines::{self, End, MoveDo, MoveOf, Refusal};
use crate::phone::Phone;
use crate::shown::{age, code};

/// One of the things that a script does with a move.
pub struct Moving {
    of: MoveOf,
    has_begun: bool,
    /// The sheet was asked for.
    has_asked: bool,
    has_picked: bool,
    /// The tap that starts the move, by what was on the screen.
    started: Option<Stamp>,
    /// The tap that stops one, with the trouble that stood there before. The second is true once the page has said that it's under way.
    stopped: Option<(Option<StopFailed>, bool)>,
    /// A move was on the page.
    has_seen: bool,
    told: Option<Value>,
}

impl Moving {
    pub fn new(of: MoveOf) -> Self {
        Self {
            of,
            has_begun: false,
            has_asked: false,
            has_picked: false,
            started: None,
            stopped: None,
            has_seen: false,
            told: None,
        }
    }

    pub fn goes_on(&mut self, phone: &mut Phone, id: u64) -> Option<End> {
        let fonso = phone.pages.fonso_named(&self.of.fonso)?.fonso.clone();
        let is_open = phone.journey().is_some_and(|(its, _)| *its == fonso);
        if !self.has_begun {
            self.has_begun = true;
            // A list is read anew each time, and an old refusal is no word about a new start. Whoever looks at a move goes on with the page
            // that is there, because it knows what was seen of it.
            let is_new = matches!(self.of.what, MoveDo::List | MoveDo::Start { .. });
            if is_new || !is_open {
                phone.opens_the_journey(fonso);
                return None;
            }
        } else if !is_open {
            let message = "another page was opened before it was over";
            return Some(Err(Refusal::new("closed", message)));
        }
        let (fonso, page) = phone.journey()?;
        let page = page?.clone();
        let shown = shown(fonso, &page);
        if !matches!(self.of.what, MoveDo::List) && self.told.as_ref() != Some(&shown) {
            lines::tell(id, json!({ "move": shown }));
            self.told = Some(shown.clone());
        }
        let its = &*page.its;
        let next = match self.of.what.clone() {
            MoveDo::List => self.lists(its),
            MoveDo::Start { to } => self.starts(its, &to),
            MoveDo::Follow => self.follows(its),
            MoveDo::Stop => self.stops(its),
        };
        match next {
            Next::Waits => None,
            Next::Does(all) => {
                for did in all {
                    phone.does_in_the_journey(did);
                }
                None
            }
            Next::Ends => Some(Ok(shown)),
            Next::Fails(why, message) => Some(Err(Refusal::new(why, message).with("page", shown))),
        }
    }

    fn lists(&mut self, page: &Page) -> Next {
        if page.card.as_ref().is_some_and(moves) {
            return Next::Fails("moves_already".into(), "the Fonso is moving");
        }
        if !self.has_asked {
            if !page.row.is_some_and(|row| row.can_open) {
                return Next::Waits;
            }
            self.has_asked = true;
            return Next::Does(vec![OnJourney::OpenSheet]);
        }
        match page.sheet.as_ref().map(|sheet| &sheet.list) {
            None | Some(List::Reading) => Next::Waits,
            Some(List::Are(_)) => Next::Ends,
            Some(why) => Next::Fails(code(why), "there's no list of computers"),
        }
    }

    fn starts(&mut self, page: &Page, to: &str) -> Next {
        if let Some(stamp) = self.started {
            return started(page, stamp);
        }
        let targets = match self.lists(page) {
            Next::Ends => page.sheet.as_ref(),
            other => return other,
        };
        let Some((List::Are(targets), picked)) = targets.map(|its| (&its.list, &its.picked)) else {
            return Next::Waits;
        };
        let is_it = |its: &&Target| {
            let name = its.name.as_ref().map(|name| &*name.name);
            *its.member == *to || name == Some(to)
        };
        let Some(target) = targets.iter().find(is_it) else {
            return Next::Fails(
                "no_such_computer".into(),
                "the list has none with this name",
            );
        };
        if !target.says.can_be_chosen() {
            return Next::Fails("cannot_take_it".into(), "the page doesn't let it be chosen");
        }
        if !std::mem::replace(&mut self.has_picked, true) {
            return Next::Does(vec![OnJourney::Pick(target.member.clone())]);
        }
        let picked = picked.as_ref().filter(|its| its.can_start);
        let Some(picked) = picked.filter(|its| its.member == target.member) else {
            return Next::Waits;
        };
        self.started = Some(picked.stamp);
        Next::Does(vec![OnJourney::Start(picked.stamp)])
    }

    fn follows(&mut self, page: &Page) -> Next {
        let Some(card) = &page.card else {
            if self.has_seen {
                return Next::Fails("no_move".into(), "it isn't on the page any more");
            }
            return Next::Waits;
        };
        self.has_seen = true;
        match &card.state {
            CardState::Moved { .. } | CardState::Stopped { .. } => Next::Ends,
            state if is_stuck(state) => Next::Fails("stuck".into(), "it waits for a repair"),
            _ => Next::Waits,
        }
    }

    fn stops(&mut self, page: &Page) -> Next {
        let Some(card) = &page.card else {
            return self.follows(page);
        };
        self.has_seen = true;
        if let CardState::Moved { .. } = card.state {
            return Next::Fails("too_late".into(), "the other computer has it");
        }
        let CardState::Moves { stop, stuck, .. } = &card.state else {
            return self.follows(page);
        };
        let Some((before, has_left)) = &mut self.stopped else {
            return match stop {
                _ if stuck.is_some() => self.follows(page),
                Stop::Offered => {
                    self.stopped = Some((page.stop.clone(), false));
                    Next::Does(vec![OnJourney::Stop(card.cut.clone())])
                }
                Stop::TooLate => {
                    Next::Fails("too_late".into(), "the other computer is taking it over")
                }
                // Somebody has asked for it already, or nobody knows at the moment.
                Stop::Underway | Stop::Nothing => Next::Waits,
            };
        };
        *has_left |= *stop == Stop::Underway;
        match &page.stop {
            Some(failed) if *has_left || before.is_none() => {
                Next::Fails(code(&failed.why), "the move goes on")
            }
            _ if *stop == Stop::TooLate => {
                Next::Fails("too_late".into(), "the other computer is taking it over")
            }
            _ if stuck.is_some() => self.follows(page),
            _ => Next::Waits,
        }
    }
}

enum Next {
    Waits,
    Does(Vec<OnJourney>),
    Ends,
    Fails(String, &'static str),
}

/// What has become of the tap on the button.
fn started(page: &Page, stamp: Stamp) -> Next {
    if page.card.as_ref().is_some_and(moves) {
        return Next::Ends;
    }
    match page.start.as_ref().map(|start| &start.state) {
        Some(StartState::Underway | StartState::InDoubt) => Next::Waits,
        Some(StartState::Refused(why)) => Next::Fails(code(why), "the computer has refused it"),
        Some(why) => Next::Fails(code(why), "the move didn't start"),
        None => {
            let picked = page.sheet.as_ref().and_then(|sheet| sheet.picked.as_ref());
            match picked.is_some_and(|its| its.stamp != stamp) {
                true => {
                    let message = "what it costs was another thing in the moment of the tap";
                    Next::Fails("changed".into(), message)
                }
                false => Next::Waits,
            }
        }
    }
}

fn moves(card: &Card) -> bool {
    matches!(
        card.state,
        CardState::Moves { .. } | CardState::StopIsStuck { .. }
    )
}

fn is_stuck(state: &CardState) -> bool {
    match state {
        CardState::Moves { stuck, .. } => stuck.is_some(),
        CardState::StopIsStuck { .. } => true,
        CardState::Moved { .. } | CardState::Stopped { .. } => false,
    }
}

/// The page that is open, for a command that has waited in vain.
pub fn open_page(phone: &Phone) -> Option<Value> {
    let (fonso, page) = phone.journey()?;
    Some(shown(fonso, page?))
}

fn shown(fonso: &FonsoId, page: &JourneyPage) -> Value {
    let its = &*page.its;
    let name = |name: &Option<std::sync::Arc<phone_core::ComputerName>>| {
        name.as_ref().map(|its| its.name.to_string())
    };
    json!({
        "page": "move",
        "fonso": fonso.as_str(),
        "row": its.row.map(|row| if row.can_open { "offered" } else { "rests" }),
        "computers": its.sheet.as_ref().map(|sheet| match &sheet.list {
            List::Are(targets) => targets.iter().map(target).collect(),
            other => Value::from(code(other)),
        }),
        "picked": its.sheet.as_ref().and_then(|sheet| Some(&*sheet.picked.as_ref()?.member)),
        "start": its.start.as_ref().map(|start| match &start.state {
            StartState::Refused(why) => {
                json!({"to": name(&start.to), "is": "refused", "why": code(why), "about": about(why)})
            }
            state => json!({"to": name(&start.to), "is": code(state)}),
        }),
        "stop_failed": its.stop.as_ref().map(|stop| code(&stop.why)),
        "move": its.card.as_ref().map(|card| {
            let mut shown = state(&card.state);
            shown["cut"] = (*card.cut).into();
            shown["from"] = name(&card.from).into();
            shown["to"] = name(&card.to).into();
            shown
        }),
    })
}

fn target(target: &Target) -> Value {
    let (service, last_answer) = match &target.says {
        Says::CannotRead(service) | Says::DoesntRun(service) => (Some(&**service), None),
        Says::NotConnected { last_answer } => (None, *last_answer),
        Says::CanTake { .. } | Says::CannotReadMemory | Says::CannotTakeIt => (None, None),
    };
    let costs = &target.costs;
    json!({
        "member": &*target.member,
        "name": target.name.as_ref().map(|name| &*name.name),
        "says": code(&target.says),
        "service": service,
        "last_answer_ms": age(last_answer),
        "can_be_chosen": target.says.can_be_chosen(),
        "not_connected": costs.is_not_connected,
        "out_of_reach": costs.out_of_reach.map(|why| match why {
            OutOfReach::NotPaired => "not_paired".to_owned(),
            OutOfReach::MaybeNotPaired => "maybe_not_paired".to_owned(),
            OutOfReach::TooOld(older) => format!("too_old:{}", code(&older)),
        }),
        "waits_for": costs.waits_for.iter().map(|its| &**its).collect::<Vec<_>>(),
    })
}

/// What a refusal names: a service, a project, a workspace, or what keeps the Fonso busy.
fn about(why: &No) -> Option<String> {
    let text = match why {
        No::Busy(Busy::With(service)) => service,
        No::Busy(busy) => return Some(code(busy)),
        No::NotReady(its)
        | No::TargetCannotRead(its)
        | No::NoProjectFolder(its)
        | No::NoWorkspaceFolder(its)
        | No::StillArrives(its) => its.as_ref()?,
        _ => return None,
    };
    Some(text.to_string())
}

fn state(state: &CardState) -> Value {
    match state {
        CardState::Moves { steps, stuck, stop } => json!({
            "is": "moves",
            "steps": steps.iter().map(step).collect::<Vec<_>>(),
            "stuck": stuck.as_ref().map(code),
            "service": stuck.as_ref().and_then(|its| match its {
                Stuck::CouldntTakeOver(service) | Stuck::BrokeItsWord(service) => Some(&**service),
                Stuck::WaitsForRepair => None,
            }),
            "stop": code(stop),
        }),
        CardState::StopIsStuck { service } => {
            json!({"is": "stop_is_stuck", "service": service.as_deref()})
        }
        CardState::Moved { losses, .. } => json!({
            "is": "moved",
            "losses": losses.iter()
                .map(|loss| json!({"service": &*loss.service, "what": code(&loss.what)}))
                .collect::<Vec<_>>(),
        }),
        CardState::Stopped { why, .. } => {
            let service = match why {
                WhyStopped::ByService(service, said) => {
                    json!({"service": &**service, "said": code(said)})
                }
                WhyStopped::ByPerson | WhyStopped::CouldntFinish => Value::Null,
            };
            json!({"is": "stopped", "why": code(why), "by": service})
        }
    }
}

fn step(step: &Step) -> Value {
    let service = match &step.note {
        Some(StepNote::GetsReady(service) | StepNote::WaitsFor(service)) => Some(&**service),
        _ => None,
    };
    json!({
        "step": code(&step.what),
        "mark": code(&step.mark),
        "waits": step.note.as_ref().map(code),
        "service": service,
    })
}
