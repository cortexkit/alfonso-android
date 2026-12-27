//! One Fonso, as far as it's in memory: what was read of it, what is on its way, and the page made of that.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_programs::Program;
use phone_wire::{Activity, FleetRow};
use serde_json::json;

use crate::applying::{Applying, PENDING};
use crate::desk::Desk;
use crate::details::{self, Details};
use crate::events::{Came, End, Fonso, Order, Place, ReadId, TapId, WatchId};
use crate::json::Unexpected;
use crate::limits::{PURPOSES, READING};
use crate::moves::{self, Harness};
use crate::moving::{Moving, STATUS, STATUS_WATCH, TARGETS};
use crate::page::{Known, Page, SetupTab};
use crate::plan;
use crate::quiet::QuietKind;
use crate::quieting::Quieting;
use crate::slot::{Slot, Wish};
use crate::team::{Team, team};
use crate::zone::Zone;

pub(crate) const DETAILS: &str = "agent.details";

#[derive(Debug)]
pub(crate) struct Held {
    pub fonso: FonsoId,
    /// The computer that it runs on, as long as somebody knows it.
    pub computer: Option<ComputerKey>,
    /// The one that everything here was read from.
    from: Option<ComputerKey>,
    pub row: Option<Arc<FleetRow>>,
    /// A computer says that it's on its way to another computer. It can do one move at a time.
    pub is_leaving: bool,
    details: Slot<Details>,
    // Setup can keep showing old details after a move, but their titles still belong to the computer that answered.
    details_from: Option<ComputerKey>,
    purposes: Purposes,
    pub plan: Applying,
    pub moving: Moving,
    pub quiet: [Quieting; 2],
}

/// What the other Fonsos of the project are for.
#[derive(Debug, Default)]
struct Purposes {
    known: HashMap<FonsoId, Option<Arc<str>>>,
    /// Those that were asked for since the page was opened.
    asked: HashSet<FonsoId>,
    flight: Option<(ReadId, FonsoId, Millis)>,
}

/// The question for a Fonso's details. Their long lists aren't needed, and one row is the least that a computer sends.
fn details_call(fonso: &FonsoId) -> (&'static str, String) {
    let params = json!({ "agentId": fonso.as_str(), "limit": 1 });
    (DETAILS, params.to_string())
}

/// When the readings of a page are due, in this order: the details, the plan, the harnesses, the state of a move.
type Dues = [Option<Millis>; 4];

impl Held {
    pub fn new(fonso: FonsoId) -> Self {
        Self {
            fonso,
            computer: None,
            from: None,
            row: None,
            is_leaving: false,
            details: Slot::default(),
            details_from: None,
            purposes: Purposes::default(),
            plan: Applying::default(),
            moving: Moving::default(),
            quiet: [QuietKind::DoNotDisturb, QuietKind::Sleep].map(Quieting::new),
        }
    }

    pub fn has_tapped(&self) -> bool {
        self.plan.has_tapped()
            || self.moving.has_tapped()
            || self.quiet.iter().any(Quieting::has_tapped)
    }

    // What the list of Fonsos says

    pub fn list_says(&mut self, fonsos: &[Fonso], desk: &mut Desk) {
        let its = fonsos.iter().find(|its| its.id == self.fonso);
        self.is_leaving = its.is_some_and(|its| its.is_leaving);
        let row = its.and_then(|its| its.row.clone());
        if self.row != row {
            self.row = row;
            for quiet in &mut self.quiet {
                quiet.list_says(self.row.as_deref());
            }
            self.moving.list_says(self.row.as_deref());
            self.wants(Wish::Soon);
        }
        let computer = its.and_then(|its| its.on.clone());
        if self.computer != computer {
            self.lets_go(desk);
            self.computer = computer;
            if self.computer.is_some() && self.from != self.computer {
                // Nothing that another computer has said about the plan or a move counts here, and neither does a tap that went
                // there. What the Fonso is for and whom it works with stays until this one says it.
                self.plan = Applying::default();
                self.moving = Moving::default();
                self.moving.list_says(self.row.as_deref());
                self.from = self.computer.clone();
            }
            self.begins_anew();
        }
    }

    fn wants(&mut self, wish: Wish) {
        self.details.wants(wish);
        self.plan.slot.wants(wish);
        self.moving.targets.wants(wish);
        self.moving.status.wants(wish);
    }

    // The session and the page

    /// There's a new session with its computer, or none any more.
    pub fn begins_anew(&mut self) {
        self.details.begins_anew();
        self.plan.slot.begins_anew();
        self.moving.targets.begins_anew();
        self.moving.status.begins_anew();
        self.moving.session_ends();
    }

    /// Lets go of everything that is on its way from a computer. A tap goes on.
    fn lets_go(&mut self, desk: &mut Desk) {
        desk.forget(&mut self.details);
        desk.forget(&mut self.plan.slot);
        desk.forget(&mut self.moving.targets);
        desk.forget(&mut self.moving.status);
        if let Some((id, fonso, _)) = self.purposes.flight.take() {
            desk.orders.push(Order::Forget(id));
            self.purposes.asked.remove(&fonso);
        }
        self.moving.stops_watching(desk);
        self.moving.forgets_models(desk);
    }

    /// The page is opened.
    pub fn is_opened(&mut self) {
        self.purposes.asked.clear();
        self.wants(Wish::Now);
    }

    /// Another tab of the open page is chosen.
    pub fn turns_to(&mut self, place: Place, desk: &mut Desk) {
        if place != Place::Setup {
            self.closes_the_sheets(desk);
        }
        self.lets_go(desk);
        self.wants(Wish::Soon);
    }

    fn closes_the_sheets(&mut self, desk: &mut Desk) {
        self.plan.closes();
        self.moving.closes(desk);
    }

    /// Nobody looks at it any more.
    pub fn is_left(&mut self, desk: &mut Desk) {
        self.closes_the_sheets(desk);
        self.lets_go(desk);
        self.moving.is_left(desk);
        for quiet in &mut self.quiet {
            quiet.is_left();
        }
    }

    pub fn is_read_anew(&mut self) {
        self.purposes.asked.clear();
        self.wants(Wish::Now);
    }

    // What is read when

    fn dues(&self, place: Place) -> Dues {
        let row = self.row.as_deref();
        let moving = &self.moving;
        match place {
            Place::Team => [self.details.due(None), None, None, None],
            Place::Setup => [
                self.details.due(None),
                self.plan.slot.due(None),
                (moving.targets.due(None)).filter(|_| !moving.is_open(row)),
                moving.status_due(row, false),
            ],
            Place::Panel => [self.details.due(None), self.plan.slot.due(None), None, None],
            // Only for the model in the head of the page.
            Place::Context => {
                let due = self.details.due(None);
                [
                    due.filter(|_| self.details.value.is_none()),
                    None,
                    None,
                    None,
                ]
            }
            Place::Chat => {
                let is_listed = row.is_some_and(|row| row.switch.is_some());
                let due = moving.status_due(row, true);
                [None, None, None, due.filter(|_| is_listed)]
            }
        }
    }

    fn wants_a_watch(&self, place: Place) -> bool {
        let row = self.row.as_deref();
        match place {
            Place::Setup => self.moving.is_open(row),
            // The list says it for every chat, so no watch is opened only to hear that nothing moves.
            Place::Chat => row.is_some_and(|row| row.switch.is_some()),
            Place::Team | Place::Context | Place::Panel => false,
        }
    }

    /// Reads everything that is due.
    pub fn reads(&mut self, place: Place, fonsos: &[Fonso], desk: &mut Desk) {
        let Some(computer) = self
            .computer
            .clone()
            .filter(|its| desk.here.contains_key(its))
        else {
            return;
        };
        // A watch that opens now makes a reading of the move needless, unless something waits for one.
        let wants_a_watch = self.wants_a_watch(place);
        self.moving
            .watches(wants_a_watch, &self.fonso, &computer, desk);
        let [details, plan, targets, status] = self.dues(place);
        let agent = json!({ "agent_id": self.fonso.as_str() }).to_string();
        let id = json!({ "agentId": self.fonso.as_str() }).to_string();
        desk.fill(
            &mut self.details,
            details,
            &computer,
            details_call(&self.fonso),
        );
        if desk.fill(&mut self.plan.slot, plan, &computer, (PENDING, agent)) {
            self.plan.is_asked(self.row.as_deref());
        } else if self.plan.slot.is_not_offered {
            self.plan.cannot_be_read();
        }
        desk.fill(
            &mut self.moving.targets,
            targets,
            &computer,
            (TARGETS, id.clone()),
        );
        if desk.fill(&mut self.moving.status, status, &computer, (STATUS, id)) {
            self.moving.status_is_asked();
        }
        if self.moving.status.is_not_offered {
            self.moving.status_cannot_be_read(desk);
        }
        if place == Place::Team {
            self.reads_a_purpose(fonsos, desk);
        }
    }

    /// One after the other, once the page itself stands.
    fn reads_a_purpose(&mut self, fonsos: &[Fonso], desk: &mut Desk) {
        if self.purposes.flight.is_some() || self.details.known() == Known::NotYet {
            return;
        }
        if self.purposes.asked.len() >= PURPOSES {
            return;
        }
        let team = self.team(fonsos);
        let next = team.strangers(&self.fonso).take(PURPOSES).find_map(|id| {
            if self.purposes.asked.contains(id) {
                return None;
            }
            // Each is asked where it runs, and that can be another computer.
            let on = fonsos.iter().find(|its| its.id == *id)?.on.as_ref()?;
            let is_there = desk.here.contains_key(on) && desk.may_offer(on, DETAILS);
            is_there.then(|| (id.clone(), on.clone()))
        });
        if let Some((fonso, on)) = next {
            let (operation, params) = details_call(&fonso);
            let id = desk.read(&on, operation, params);
            self.purposes.asked.insert(fonso.clone());
            self.purposes.flight = Some((id, fonso, desk.now.steady + READING));
        }
    }

    /// When something is due next, or a wait is over.
    pub fn wake_at(&self, place: Place, desk: &Desk) -> Option<Millis> {
        let quiet = self.quiet.iter().filter_map(Quieting::wake_at);
        if !(self.computer.as_ref()).is_some_and(|its| desk.here.contains_key(its)) {
            return quiet.min();
        }
        let waits = [
            self.details.given_up_at(),
            self.plan.slot.given_up_at(),
            self.moving.targets.given_up_at(),
            self.moving.status.given_up_at(),
            self.moving
                .models_poll_at(place, self.computer.as_ref(), desk),
            self.purposes.flight.as_ref().map(|(.., until)| *until),
        ];
        (self.dues(place).into_iter().chain(waits).flatten())
            .chain(quiet)
            .min()
    }

    pub fn look_at_the_time(&mut self, desk: &mut Desk) {
        desk.look_at_the_time(&mut self.details);
        desk.look_at_the_time(&mut self.plan.slot);
        desk.look_at_the_time(&mut self.moving.targets);
        desk.look_at_the_time(&mut self.moving.status);
        let is_over = |(.., until): &mut (ReadId, FonsoId, Millis)| *until <= desk.now.steady;
        if let Some((id, ..)) = self.purposes.flight.take_if(is_over) {
            desk.orders.push(Order::Forget(id));
        }
        for quiet in &mut self.quiet {
            quiet.look_at_the_time(desk.now.steady);
        }
    }

    // What comes back

    pub fn is_read(&mut self, id: ReadId, came: &Came, desk: &mut Desk) {
        let at = desk.now.real;
        let fonso = self.fonso.as_str();
        if let Some((_, stranger, _)) = self.purposes.flight.take_if(|(its, ..)| *its == id) {
            // A row without a purpose simply has none.
            if let Came::Answer(body) = came {
                match details::read(body) {
                    Ok(details) => {
                        self.purposes.known.insert(stranger, details.purpose);
                    }
                    Err(why) => desk.orders.push(Order::Unreadable(DETAILS, why)),
                }
            }
        } else if self.details.takes(id) {
            if let Some(details) = answer(&mut self.details, came, DETAILS, details::read, desk) {
                self.details_from = self.computer.clone();
                self.details.is_read(details, at);
            }
        } else if self.plan.slot.takes(id) {
            let read = |body: &[u8]| plan::read(body, fonso);
            match answer(&mut self.plan.slot, came, PENDING, read, desk) {
                Some(plan) => self.plan.is_read(plan, at),
                None if self.plan.slot.is_not_offered => self.plan.cannot_be_read(),
                None => {}
            }
        } else if self.moving.targets.takes(id) {
            let targets = &mut self.moving.targets;
            if let Some(read) = answer(targets, came, TARGETS, moves::read_targets, desk) {
                targets.is_read(read, at);
            }
        } else if self.moving.status.takes(id) {
            let read = |body: &[u8]| moves::read_record(body, fonso);
            match answer(&mut self.moving.status, came, STATUS, read, desk) {
                Some(record) => {
                    if self.moving.status_is_read(record, desk) {
                        self.details.wants(Wish::Now);
                    }
                }
                None if self.moving.status.is_not_offered => {
                    self.moving.status_cannot_be_read(desk);
                }
                None => {}
            }
        }
    }

    pub fn notice(&mut self, id: WatchId, body: &[u8], desk: &mut Desk) {
        if !self.moving.is_watched_as(id) {
            return;
        }
        match moves::read_record(body, self.fonso.as_str()) {
            Ok(record) => {
                if self.moving.notice(record, desk.now.real) {
                    self.details.wants(Wish::Now);
                }
            }
            Err(why) => {
                desk.orders.push(Order::Unreadable(STATUS_WATCH, why));
                self.moving.watch_cannot_be_read();
            }
        }
    }

    /// Gives whether the tap was one of this Fonso.
    pub fn is_ended(&mut self, id: TapId, end: &End, desk: &mut Desk) -> bool {
        let row = self.row.as_deref();
        self.plan.is_ended(id, end, desk)
            || self.moving.is_ended(id, end, desk)
            || (self.quiet.iter_mut()).any(|its| its.is_ended(id, end, row, desk.now.steady))
    }

    pub fn looks_at_the_sheet(&mut self, desk: &mut Desk) {
        let (row, computer) = (self.row.as_deref(), self.computer.as_ref());
        self.moving
            .looks_at_the_sheet(self.is_leaving, row, computer, desk);
    }

    // What the page shows

    pub(crate) fn persona_details(&self) -> Option<(&ComputerKey, &Details)> {
        Some((self.details_from.as_ref()?, self.details.value.as_ref()?))
    }

    fn team(&self, fonsos: &[Fonso]) -> Team {
        let details = self.details.value.as_ref();
        team(&self.fonso, details, fonsos, &self.purposes.known)
    }

    pub fn page(&self, fonsos: &[Fonso], zone: Option<&Zone>, desk: &Desk) -> Page {
        let row = self.row.as_deref();
        let computer = self.computer.as_ref();
        let is_here = computer.is_some_and(|its| desk.here.contains_key(its));
        let is_working = row.is_some_and(|row| row.activity == Activity::Busy);
        let harness = row.and_then(|row| Some(row.residence.as_ref()?.harness.as_str()));
        let targets = self.moving.targets.value.as_deref();
        // The details can be from before a move, and then their model belongs to the other harness.
        let is_the_same = |details: &&Details| match (&details.harness, harness) {
            (Some(its), Some(harness)) => Program::are_one(its, harness),
            (None, Some(harness)) => {
                details.module.is_some()
                    && details.module.as_deref() == Program::named(harness).module()
            }
            (_, None) => true,
        };
        let model = (self.details.value.as_ref().filter(is_the_same))
            .and_then(|details| details.model.clone());
        Page {
            fonso: self.fonso.clone(),
            computer: self.computer.clone(),
            details: self.details.known(),
            read_at: self.details.read_at,
            is_current: is_here && !self.details.has_failed && self.details.value.is_some(),
            team: self.team(fonsos),
            setup: SetupTab {
                persona: self
                    .details
                    .value
                    .as_ref()
                    .and_then(|details| details.persona.clone()),
                harness: harness.map(|id| Harness::named(id, targets)),
                model,
                plan: self.plan.row(row),
                can_move: self.moving.can_move(self.is_leaving, row, computer, desk),
                targets: self.moving.targets.known(),
                start: self.moving.start(),
                card: self.moving.card(computer, desk),
                quiet: [&self.quiet[0], &self.quiet[1]]
                    .map(|its| its.row(row, zone.is_some(), computer.is_some())),
                plan_sheet: self.plan.sheet(row, computer, is_working, desk),
                move_sheet: self.moving.sheet(row),
            },
        }
    }
}

/// Reads an answer, or notes in its slot why there's none.
fn answer<T, R>(
    slot: &mut Slot<T>,
    came: &Came,
    operation: &'static str,
    read: impl Fn(&[u8]) -> Result<R, Unexpected>,
    desk: &mut Desk,
) -> Option<R> {
    match came {
        Came::Answer(body) => match read(body) {
            Ok(answer) => return Some(answer),
            Err(why) => {
                desk.orders.push(Order::Unreadable(operation, why));
                slot.fails();
            }
        },
        Came::NotOffered => slot.is_not_offered = true,
        Came::Nothing => slot.fails(),
    }
    None
}
