//! The object that holds everything: the page that is open, the last list of its computer, the sheet, and the approvals that are on
//! their way at all computers.

use std::sync::Arc;

use phone_approval::{Part, PathStep};
use phone_merge::ComputerKey;

use crate::{
    events::{AskId, Call, CallId, Came, Computer, End, Event, Order, Session},
    limits,
    list::{Folder, Found, List, Stands, Target},
    page::{
        Kind, NotNow, Page, Row, Sheet, SheetId, SheetState, State, Tapped, TappedState, Trouble,
        Why,
    },
};

/// Which folders of the computers Fonsos may work in.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug, Default)]
pub struct Folders {
    lanes: Vec<Lane>,
    open: Option<ComputerKey>,
    sheet: Option<HeldSheet>,
    /// See [`Page::was_changed`].
    was_changed: bool,
    /// The last number that was given to a reading, an approval or a sheet.
    number: u64,
}

/// One paired computer.
#[derive(Debug)]
struct Lane {
    computer: Computer,
    /// Only while its page is open: an old "Approved" might not be true any more.
    list: Option<List>,
    /// The readings under way.
    asked: Vec<AskId>,
    /// The newest reading that has ended.
    heard: u64,
    /// The newest one that has brought a list.
    listed: u64,
    failed: Option<Trouble>,
    taps: Vec<Tap>,
}

/// An approval that the person has given, until its page has shown what became of it.
#[derive(Debug)]
struct Tap {
    target: Target,
    name: Arc<[Part]>,
    steps: Arc<[PathStep]>,
    state: TapState,
    /// The request on its way names the path of a workspace's folder, too.
    names_path: bool,
}

#[derive(Debug)]
enum TapState {
    /// It's out, and the computer may be asking for the person.
    Sent(CallId),
    /// It has ended. Only a list that was asked for later than `after` says how the folder stands.
    Ended { after: u64, how: How },
    /// A list has been read since.
    Over(Why),
}

/// What the end of an approval says by itself.
#[derive(Clone, Copy, Debug)]
enum How {
    /// The computer says that it has approved exactly this folder.
    Confirmed,
    NotKnown,
    Not(Why),
}

#[derive(Debug)]
struct HeldSheet {
    id: SheetId,
    target: Target,
    name: Arc<[Part]>,
    steps: Arc<[PathStep]>,
    /// Only a list that was asked for after the tap can say that it's still the same folder. The tap has this number.
    since: u64,
    /// Why it can only be closed.
    end: Option<SheetState>,
}

impl Folders {
    /// One without computers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes what has happened, and says what has to be done. The [page](Self::page) can be another one afterwards.
    #[must_use = "the orders have to be done"]
    pub fn handle(&mut self, event: Event<'_>) -> Vec<Order> {
        let order = match event {
            Event::Computers(computers) => self.set_computers(computers),
            Event::Open(computer) => {
                self.close();
                self.open = Some(computer);
                self.ask()
            }
            Event::Look => self.ask(),
            Event::Close => {
                self.close();
                None
            }
            Event::Press(row) => self.press(&row),
            Event::Approve(sheet) => self.approve(sheet),
            Event::Dismiss => {
                self.sheet = None;
                None
            }
            Event::Heard(id, came) => {
                self.heard(id, came);
                None
            }
            Event::Ended(id, end) => self.ended(id, end),
        };
        order.into_iter().collect()
    }

    fn set_computers(&mut self, computers: Vec<Computer>) -> Option<Order> {
        let number = |lane: Option<&Lane>| {
            let session = lane?.computer.session?;
            session.lists.then_some(session.number)
        };
        let before = number(self.open_lane());
        let mut old = std::mem::take(&mut self.lanes);
        for computer in computers {
            let known = old.iter().position(|it| it.computer.key == computer.key);
            let lane = match known {
                Some(at) => {
                    let mut lane = old.swap_remove(at);
                    lane.computer = computer;
                    lane
                }
                None => Lane::new(computer),
            };
            self.lanes.push(lane);
        }
        if self.open.is_some() && self.open_lane().is_none() {
            self.close();
        }
        let now = number(self.open_lane());
        // The list of a session that has ended says nothing about what happened since.
        (now.is_some() && now != before)
            .then(|| self.ask())
            .flatten()
    }

    fn close(&mut self) {
        if let Some(lane) = self.open_lane_mut() {
            lane.list = None;
            lane.failed = None;
            // The person has read them.
            lane.taps
                .retain(|tap| !matches!(tap.state, TapState::Over(_)));
        }
        self.open = None;
        self.sheet = None;
        self.was_changed = false;
    }

    /// Asks the computer of the open page for its list. Without a session nothing is asked: the next one brings the list.
    fn ask(&mut self) -> Option<Order> {
        self.number += 1;
        let id = AskId(self.number);
        let lane = self.open_lane_mut()?;
        lane.computer.session.filter(|session| session.lists)?;
        if lane.asked.len() == limits::OPEN_ASKS {
            lane.asked.remove(0);
        }
        lane.asked.push(id);
        Some(Order::Ask {
            id,
            computer: lane.computer.key.clone(),
        })
    }

    fn heard(&mut self, id: AskId, came: Came<'_>) {
        let is_open = |lane: &Lane, open: &Option<ComputerKey>| {
            open.as_ref().is_some_and(|key| *key == lane.computer.key)
        };
        let Some(lane) = (self.lanes.iter_mut()).find(|lane| lane.asked.contains(&id)) else {
            return;
        };
        lane.asked.retain(|asked| *asked != id);
        if id.0 < lane.heard || !is_open(lane, &self.open) {
            // Something newer is known already, or nobody looks.
            return;
        }
        lane.heard = id.0;
        let list = match came {
            Came::Answer(body) => List::read(body).ok_or(Trouble::Unreadable),
            Came::Refused(_) => Err(Trouble::Refused),
            Came::NoAnswer => Err(Trouble::NoAnswer),
        };
        match list {
            Err(trouble) => lane.failed = Some(trouble),
            Ok(list) => {
                lane.failed = None;
                lane.listed = id.0;
                lane.taps.retain_mut(|tap| tap.settle(&list, id));
                lane.list = Some(list);
                self.look_at_sheet();
            }
        }
    }

    /// Whether the folder on the sheet is still the one that the list has.
    fn look_at_sheet(&mut self) {
        let Some(sheet) = self.sheet.as_ref().filter(|sheet| sheet.end.is_none()) else {
            return;
        };
        let Some(list) = self.open_lane().and_then(|lane| lane.list.as_ref()) else {
            return;
        };
        let end = match list.find(&sheet.target) {
            // Somebody has approved it on another device, and its row says so.
            Found::Approved => {
                self.sheet = None;
                return;
            }
            Found::Unapproved(folder) if folder.name == sheet.name => return,
            Found::Unapproved(folder) => {
                // It has another name now, so it's another question.
                let name = folder.name.clone();
                self.number += 1;
                let id = SheetId(self.number);
                let sheet = self.sheet.as_mut().expect("it was there");
                (sheet.id, sheet.name) = (id, name);
                return;
            }
            Found::Changed => SheetState::Changed,
            Found::NotClear => SheetState::CannotVerify,
        };
        let sheet = self.sheet.as_mut().expect("it was there");
        sheet.end = Some(end);
    }

    /// Opens the sheet with what stands on the row, and reads the list once more meanwhile.
    fn press(&mut self, row: &crate::RowKey) -> Option<Order> {
        self.sheet = None;
        self.was_changed = false;
        self.number += 1;
        let id = SheetId(self.number);
        let lane = self.open_lane_mut()?;
        // What the person has read about earlier taps goes away.
        lane.taps
            .retain(|tap| !matches!(tap.state, TapState::Over(_)));
        let folders = lane.list.as_ref().map(|list| &list.folders);
        let Some(folder) = folders.and_then(|all| all.iter().find(|folder| folder.key == *row))
        else {
            self.was_changed = true;
            return self.ask();
        };
        let Stands::Unapproved(target) = &folder.stands else {
            return None;
        };
        if lane.state(folder).0 != State::ToApprove {
            return None;
        }
        self.sheet = Some(HeldSheet {
            id,
            target: target.clone(),
            name: folder.name.clone(),
            steps: folder.steps.clone(),
            since: id.0,
            end: None,
        });
        self.ask()
    }

    fn approve(&mut self, id: SheetId) -> Option<Order> {
        let state = self.sheet_state()?;
        let sheet = (self.sheet).take_if(|sheet| sheet.id == id && state == SheetState::Ready)?;
        self.number += 1;
        let id = CallId(self.number);
        let lane = self.open_lane_mut()?;
        let call = Call {
            id,
            computer: lane.computer.key.clone(),
            kind: sheet.target.kind,
            params: sheet.target.params(true),
        };
        let names_path = sheet.target.kind == Kind::Workspace;
        lane.taps.retain(|tap| tap.target != sheet.target);
        lane.taps.push(Tap {
            target: sheet.target,
            name: sheet.name,
            steps: sheet.steps,
            state: TapState::Sent(id),
            names_path,
        });
        Some(Order::Approve(call))
    }

    fn ended(&mut self, id: CallId, end: End<'_>) -> Option<Order> {
        let after = self.number;
        let is_it = |tap: &Tap| matches!(tap.state, TapState::Sent(sent) if sent == id);
        let lane = (self.lanes.iter_mut()).find(|lane| lane.taps.iter().any(is_it))?;
        let tap = (lane.taps.iter_mut()).find(|tap| is_it(tap))?;
        let how = match end {
            End::NotSent => {
                tap.state = TapState::Over(Why::NotSent);
                return None;
            }
            // Even this doesn't make it "Approved". It may be another folder by now, and the list knows.
            End::Answer(body) if tap.target.is_confirmed_by(body) => How::Confirmed,
            End::Answer(_) | End::NotKnown => How::NotKnown,
            // An older computer doesn't know that member, and it has said so before it asked for the person. So the same yes goes
            // there once more without it.
            End::Refused("invalid_params") if tap.names_path => {
                tap.names_path = false;
                self.number += 1;
                let id = CallId(self.number);
                tap.state = TapState::Sent(id);
                return Some(Order::Approve(Call {
                    id,
                    computer: lane.computer.key.clone(),
                    kind: tap.target.kind,
                    params: tap.target.params(false),
                }));
            }
            End::Refused(code) => How::Not(refusal(code)),
        };
        tap.state = TapState::Ended { after, how };
        let is_open = self.open.as_ref() == Some(&lane.computer.key);
        // The next opening of the page reads the list.
        is_open.then(|| self.ask()).flatten()
    }

    fn open_lane(&self) -> Option<&Lane> {
        let open = self.open.as_ref()?;
        self.lanes.iter().find(|lane| lane.computer.key == *open)
    }

    fn open_lane_mut(&mut self) -> Option<&mut Lane> {
        let open = self.open.as_ref()?;
        (self.lanes.iter_mut()).find(|lane| lane.computer.key == *open)
    }

    fn sheet_state(&self) -> Option<SheetState> {
        let sheet = self.sheet.as_ref()?;
        let lane = self.open_lane()?;
        Some(match (sheet.end, lane.computer.session) {
            (Some(end), _) => end,
            (None, None) => SheetState::Away,
            (None, Some(session)) if !session.approves(sheet.target.kind) => SheetState::NotOffered,
            _ if lane.listed > sheet.since => SheetState::Ready,
            _ if lane.reads_after(sheet.since) => SheetState::Reading,
            _ => SheetState::NotRead,
        })
    }

    /// The page, or `None` if none is open.
    pub fn page(&self) -> Option<Page> {
        let lane = self.open_lane()?;
        let rows = |kind| {
            let folders = lane.list.iter().flat_map(|list| &list.folders);
            let folders = folders.filter(move |folder: &&Folder| folder.kind == kind);
            folders.map(|folder| lane.row(folder)).collect()
        };
        let trouble = match lane.computer.session {
            None => Some(Trouble::Away),
            Some(session) if !session.lists => Some(Trouble::NotOffered),
            Some(_) => lane.failed,
        };
        Some(Page {
            computer: lane.computer.key.clone(),
            workspaces: rows(Kind::Workspace),
            projects: rows(Kind::Project),
            nothing: lane.list.as_ref().is_some_and(List::is_empty),
            is_reading: lane.reads_after(lane.heard),
            trouble,
            unreadable: lane.list.as_ref().map_or(0, |list| list.unreadable),
            tapped: lane.tapped(),
            was_changed: self.was_changed,
            sheet: self
                .sheet
                .as_ref()
                .zip(self.sheet_state())
                .map(|(it, state)| Sheet {
                    id: it.id,
                    kind: it.target.kind,
                    name: it.name.clone(),
                    path: it.steps.clone(),
                    state,
                }),
        })
    }
}

impl Session {
    fn approves(&self, kind: Kind) -> bool {
        match kind {
            Kind::Workspace => self.approves_workspaces,
            Kind::Project => self.approves_projects,
        }
    }
}

impl Lane {
    fn new(computer: Computer) -> Self {
        Self {
            computer,
            list: None,
            asked: Vec::new(),
            heard: 0,
            listed: 0,
            failed: None,
            taps: Vec::new(),
        }
    }

    /// Whether a reading is under way that was asked for later than this.
    fn reads_after(&self, after: u64) -> bool {
        self.asked.iter().any(|asked| asked.0 > after)
    }

    fn row(&self, folder: &Folder) -> Row {
        let (state, why) = self.state(folder);
        Row {
            key: folder.key.clone(),
            name: folder.name.clone(),
            path: folder.steps.clone(),
            state,
            why,
        }
    }

    fn state(&self, folder: &Folder) -> (State, Option<Why>) {
        let target = match &folder.stands {
            Stands::Approved(_) => return (State::Approved, None),
            Stands::NotClear => return (State::CannotVerify, None),
            Stands::Unapproved(target) => target,
        };
        let offer = match self.computer.session {
            None => State::NotNow(NotNow::Away),
            Some(session) if session.approves(target.kind) => State::ToApprove,
            Some(_) => State::NotNow(NotNow::NotOffered),
        };
        let Some(tap) = self.taps.iter().find(|tap| tap.target == *target) else {
            return (offer, None);
        };
        match tap.state {
            TapState::Sent(_) => (State::Waiting, None),
            TapState::Ended { after, .. } if self.reads_after(after) => (State::Reading, None),
            TapState::Ended { how, .. } => {
                let state = match self.computer.session {
                    None => State::NotNow(NotNow::Away),
                    Some(_) => State::NotNow(NotNow::NotRead),
                };
                let why = match how {
                    How::Confirmed | How::NotKnown => Why::NotConfirmed,
                    How::Not(why) => why,
                };
                (state, Some(why))
            }
            TapState::Over(why) => (offer, Some(why)),
        }
    }

    /// The approvals without a row that could say how they stand.
    fn tapped(&self) -> Vec<Tapped> {
        let Some(list) = &self.list else {
            return Vec::new();
        };
        let has_no_row =
            |tap: &&Tap| matches!(list.find(&tap.target), Found::Changed | Found::NotClear);
        let taps = self.taps.iter().filter(has_no_row);
        taps.map(|tap| Tapped {
            kind: tap.target.kind,
            name: tap.name.clone(),
            path: tap.steps.clone(),
            state: match tap.state {
                TapState::Sent(_) => TappedState::Waiting,
                TapState::Ended { .. } => TappedState::Reading,
                TapState::Over(why) => TappedState::Ended(why),
            },
        })
        .collect()
    }
}

impl Tap {
    /// Lets a list decide what became of it. `false` if there's nothing more to say: the row says it all.
    fn settle(&mut self, list: &List, asked: AskId) -> bool {
        let found = list.find(&self.target);
        let how = match self.state {
            TapState::Sent(_) => return true,
            TapState::Over(_) => return !matches!(found, Found::Approved),
            TapState::Ended { after, .. } if asked.0 <= after => return true,
            TapState::Ended { how, .. } => how,
        };
        let why = match (found, how) {
            (Found::Approved, _) => return false,
            (_, How::Not(why)) => why,
            // The computer has approved it, and somebody there has taken it back since.
            (Found::Unapproved(_), How::Confirmed) => return false,
            (Found::Changed, _) => Why::Changed,
            (Found::Unapproved(_) | Found::NotClear, _) => Why::NotConfirmed,
        };
        self.state = TapState::Over(why);
        true
    }
}

/// What a refusal means for the person.
fn refusal(code: &str) -> Why {
    match code {
        "operator_approval_stale" | "root_replaced" => Why::Changed,
        "operator_declined" => Why::Declined,
        "operator_presence_unavailable" | "operator_confirmation_busy" => Why::NoCheck,
        _ => Why::Refused,
    }
}
