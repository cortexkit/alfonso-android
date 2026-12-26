//! The object that holds everything: the last profile that a computer has said, the reading that is under way, and the one save.

use std::collections::BTreeMap;
use std::sync::Arc;

use phone_merge::ComputerKey;

use crate::{
    events::{AskId, Call, Came, Computer, End, Event, Order, Question, SaveId, Session},
    fields::{Change, Scope, Technical, What},
    page::{Known, Line, Lines, Locked, Page, Place, Saved, SavedEnd, Value},
    read::{Held, Kept, Listed, Said, from_disk, places, profile, to_disk},
};

/// What every Fonso knows about the person.
///
/// There's one for the whole life of the app. See the [crate](crate) for how it's used.
#[derive(Debug)]
pub struct Profile {
    lanes: Vec<Lane>,
    held: Option<Held>,
    /// The computer that has said it last. It's asked first and gets the changes: another one may hear of a change a little later,
    /// and what was just saved would seem to jump back.
    source: Option<ComputerKey>,
    /// The token of what is held may be sent.
    knows_token: bool,
    round: Option<Round>,
    /// Something has happened during a reading or a save that wants another reading afterwards.
    looks_again: bool,
    /// The last reading has reached nobody, so the next session begins one.
    is_owed: bool,
    saving: Option<Saving>,
    saved: Option<Saved>,
    shows_list: bool,
    /// The last number that was given to a reading.
    number: u64,
}

/// One paired computer.
#[derive(Debug)]
struct Lane {
    computer: Computer,
    /// Its workspaces and projects, as it has said them last. `None` until it has done that since the start.
    places: Option<Vec<Listed>>,
    /// The newest question for them that has no answer.
    asked: Option<AskId>,
    /// Its last answer to that question in this session was none.
    misses_places: bool,
    /// The same for the profile. It ends with the next answer of any computer.
    misses_profile: bool,
}

/// One reading: the computers are asked one after the other until one answers.
#[derive(Debug)]
struct Round {
    tried: Vec<ComputerKey>,
    /// The question that is out, whom it's for, and whether it has named a token.
    out: Option<(AskId, ComputerKey, bool)>,
}

#[derive(Debug)]
struct Saving {
    id: SaveId,
    change: Change,
    computer: ComputerKey,
    /// Its answer was lost, and the same computer is asked with this.
    looks: Option<AskId>,
}

impl Profile {
    /// One without computers. `kept` are the bytes of the last [`Order::Keep`], if there are any. Its lines are shown until a computer
    /// answers.
    pub fn new(kept: Option<&[u8]>) -> Self {
        let (held, knows_token) = kept.and_then(from_disk).unzip();
        Self {
            lanes: Vec::new(),
            held,
            source: None,
            knows_token: knows_token.unwrap_or(true),
            round: None,
            looks_again: false,
            is_owed: false,
            saving: None,
            saved: None,
            shows_list: false,
            number: 0,
        }
    }

    /// Takes what has happened, and says what has to be done. The [page](Self::page) can be another one afterwards.
    #[must_use = "the orders have to be done"]
    pub fn handle(&mut self, event: Event<'_>) -> Vec<Order> {
        let mut orders = Vec::new();
        match event {
            Event::Computers(computers) => self.set_computers(computers, &mut orders),
            Event::Look => self.look(&mut orders),
            Event::ListShown(is_shown) => {
                self.shows_list = is_shown;
                if is_shown {
                    for lane in 0..self.lanes.len() {
                        self.ask_for_places(lane, &mut orders);
                    }
                }
            }
            Event::Again => {
                if self.owes_the_profile() {
                    self.look(&mut orders);
                }
                for lane in 0..self.lanes.len() {
                    if self.shows_list && self.lanes[lane].owes_its_places() {
                        self.ask_for_places(lane, &mut orders);
                    }
                }
            }
            Event::Save(id, change) => self.save(id, change, &mut orders),
            Event::Heard(id, came) => self.heard(id, came, &mut orders),
            Event::Ended(id, end) => self.ended(id, end, &mut orders),
        }
        orders
    }

    fn set_computers(&mut self, computers: Vec<Computer>, orders: &mut Vec<Order>) {
        let is_gone =
            |source: &mut ComputerKey| computers.iter().all(|computer| computer.key != *source);
        if self.source.take_if(is_gone).is_some() {
            // Only its next session would have brought what has changed since. Now any other computer has to say it.
            self.is_owed = true;
        }
        let mut old = std::mem::take(&mut self.lanes);
        let mut fresh = Vec::new();
        for (at, computer) in computers.into_iter().enumerate() {
            let known = old.iter().position(|it| it.computer.key == computer.key);
            let mut lane = known.map_or_else(|| Lane::new(&computer), |at| old.swap_remove(at));
            let is_new = |offers: fn(&Session) -> bool| {
                let number =
                    |computer: &Computer| computer.session.filter(offers).map(|it| it.number);
                let now = number(&computer);
                now.is_some() && (known.is_none() || now != number(&lane.computer))
            };
            let (reads, lists) = (is_new(|it| it.reads), is_new(|it| it.lists));
            let is_source = self.source.as_ref() == Some(&computer.key);
            fresh.push((at, reads && (self.is_owed || is_source), lists));
            let number = |computer: &Computer| computer.session.map(|it| it.number);
            if number(&computer) != number(&lane.computer) {
                // What couldn't be read in the last session says nothing about this one.
                (lane.misses_places, lane.misses_profile) = (false, false);
            }
            lane.computer = computer;
            self.lanes.push(lane);
        }
        if self.lanes.is_empty() && self.held.take().is_some() {
            // What is said about the person belongs to the computers. Without any, the phone keeps nothing.
            self.source = None;
            orders.push(Order::Keep(None));
        }
        let has_gone = |saving: &mut Saving| {
            self.lanes
                .iter()
                .all(|it| it.computer.key != saving.computer)
        };
        if let Some(saving) = self.saving.take_if(has_gone) {
            self.has_saved(saving, SavedEnd::NotConfirmed, orders);
        }
        for (at, _, lists) in &fresh {
            if *lists && self.shows_list {
                self.ask_for_places(*at, orders);
            }
        }
        if fresh.iter().any(|(_, reads, _)| *reads) {
            self.look(orders);
        }
    }

    /// Begins a reading, or lets it follow the one that is under way: that one may have been answered already, before what is to be
    /// read has changed.
    fn look(&mut self, orders: &mut Vec<Order>) {
        if self.saving.is_some() || self.round.is_some() {
            self.looks_again = true;
            return;
        }
        self.looks_again = false;
        self.is_owed = false;
        self.round = Some(Round {
            tried: Vec::new(),
            out: None,
        });
        self.asks_the_next(orders);
    }

    /// Asks the next computer of the reading, or ends it.
    fn asks_the_next(&mut self, orders: &mut Vec<Order>) {
        let Some(round) = &self.round else {
            return;
        };
        let can_be_asked = |lane: &&Lane| {
            let session = lane.computer.session;
            session.is_some_and(|it| it.reads) && !round.tried.contains(&lane.computer.key)
        };
        let rank = |lane: &&Lane| {
            let is_source = self.source.as_ref() == Some(&lane.computer.key);
            let saves = lane.computer.session.is_some_and(|it| it.saves);
            (!is_source, !saves)
        };
        let next = self.lanes.iter().filter(can_be_asked).min_by_key(rank);
        let Some(computer) = next.map(|lane| lane.computer.key.clone()) else {
            self.round = None;
            self.is_owed = true;
            return self.looks_again_if_wanted(orders);
        };
        let token = self.held.as_ref().filter(|_| self.knows_token);
        let token = token.map(|held| held.token.clone());
        let has_token = token.is_some();
        let id = self.asks_for_the_profile(&computer, token, orders);
        let round = self.round.as_mut().expect("it was there");
        round.out = Some((id, computer, has_token));
    }

    fn asks_for_the_profile(
        &mut self,
        computer: &ComputerKey,
        token: Option<Arc<str>>,
        orders: &mut Vec<Order>,
    ) -> AskId {
        let params = match token {
            Some(token) => serde_json::json!({ "token": &*token }),
            None => serde_json::json!({}),
        };
        self.number += 1;
        let id = AskId(self.number);
        orders.push(Order::Ask {
            id,
            computer: computer.clone(),
            question: Question::Profile,
            params: params.to_string(),
        });
        id
    }

    fn looks_again_if_wanted(&mut self, orders: &mut Vec<Order>) {
        if self.looks_again {
            self.look(orders);
        }
    }

    fn ask_for_places(&mut self, lane: usize, orders: &mut Vec<Order>) {
        let lane = &mut self.lanes[lane];
        if !lane.computer.session.is_some_and(|it| it.lists) {
            return;
        }
        self.number += 1;
        let id = AskId(self.number);
        lane.asked = Some(id);
        orders.push(Order::Ask {
            id,
            computer: lane.computer.key.clone(),
            question: Question::Places,
            params: "{}".to_owned(),
        });
    }

    fn heard(&mut self, id: AskId, came: Came<'_>, orders: &mut Vec<Order>) {
        let body = match came {
            Came::Answer(body) => Some(body),
            Came::Nothing => None,
        };
        if let Some(lane) = self.lanes.iter_mut().find(|lane| lane.asked == Some(id)) {
            lane.asked = None;
            let listed = body.and_then(places);
            lane.misses_places = listed.is_none();
            lane.places = listed.or(lane.places.take());
            return;
        }
        let said = body.and_then(profile);
        if let Some(saving) = self.saving.take_if(|saving| saving.looks == Some(id)) {
            let end = match said {
                Some(Said::Whole(held)) => {
                    let end = match held.holds(&saving.change) {
                        true => SavedEnd::Done,
                        false => SavedEnd::NotConfirmed,
                    };
                    self.takes(*held, &saving.computer, orders);
                    end
                }
                _ => {
                    self.is_owed = true;
                    self.misses_the_profile(&saving.computer);
                    SavedEnd::NotConfirmed
                }
            };
            return self.has_saved(saving, end, orders);
        }
        let Some(round) = &mut self.round else {
            return;
        };
        let Some((_, computer, had_token)) = round.out.take_if(|(out, ..)| *out == id) else {
            return;
        };
        let is_same = |token: &Arc<str>| {
            had_token && self.held.as_ref().is_some_and(|held| held.token == *token)
        };
        match said {
            Some(Said::Whole(held)) => self.takes(*held, &computer, orders),
            Some(Said::Unchanged(token)) if is_same(&token) => {
                self.source = Some(computer);
                self.has_the_profile();
            }
            Some(Said::Unchanged(_)) if had_token => {
                // It speaks about something else than what is held here. Without a token it has to say all of it.
                self.knows_token = false;
                return self.asks_the_next(orders);
            }
            _ => {
                round.tried.push(computer.clone());
                self.misses_the_profile(&computer);
                return self.asks_the_next(orders);
            }
        }
        self.round = None;
        self.looks_again_if_wanted(orders);
    }

    /// Takes the profile that a computer has said.
    fn takes(&mut self, held: Held, computer: &ComputerKey, orders: &mut Vec<Order>) {
        self.source = Some(computer.clone());
        self.knows_token = true;
        self.is_owed = false;
        self.has_the_profile();
        if self.held.as_ref() != Some(&held) {
            orders.push(Order::Keep(Some(to_disk(&held))));
            self.held = Some(held);
        }
    }

    fn misses_the_profile(&mut self, computer: &ComputerKey) {
        let mut lanes = self.lanes.iter_mut();
        if let Some(lane) = lanes.find(|lane| lane.computer.key == *computer) {
            lane.misses_profile = true;
        }
    }

    /// One computer has said it, and that's enough.
    fn has_the_profile(&mut self) {
        for lane in &mut self.lanes {
            lane.misses_profile = false;
        }
    }

    /// Nobody has said the profile, nobody is asked for it, and somebody is there who could be.
    fn owes_the_profile(&self) -> bool {
        let mut sessions = self.lanes.iter().filter_map(|lane| lane.computer.session);
        let is_idle = self.round.is_none() && self.saving.is_none();
        self.is_owed && is_idle && sessions.any(|it| it.reads)
    }

    /// Whether a question has brought nothing, although its computer is still there. No event follows by itself then. So the caller sends
    /// [`Event::Again`] after a pause of its own, a longer one each time: a computer can refuse for hours.
    pub fn wants_again(&self) -> bool {
        self.owes_the_profile() || (self.shows_list && self.lanes.iter().any(Lane::owes_its_places))
    }

    fn save(&mut self, id: SaveId, change: Change, orders: &mut Vec<Order>) {
        let what = change.what();
        let locked = match &what {
            What::Knows(scope) => self.locked_in(scope),
            _ => self.locked(),
        };
        let refused = match (locked, change.problem()) {
            (_, Some(problem)) => Some(SavedEnd::Problem(problem)),
            (Some(_), None) => Some(SavedEnd::NotSaved),
            (None, None) => None,
        };
        if let Some(end) = refused {
            self.saved = Some(Saved { id, what, end });
            return;
        }
        let place = match &what {
            What::Knows(scope) => Some(scope),
            _ => None,
        };
        let computer = self.saver(place).expect("it isn't locked");
        let call = Call {
            id,
            computer: computer.clone(),
            params: change.params(&format!("{:016x}", id.0)),
        };
        // An answer to a reading that began before could still be without the change.
        self.looks_again |= self.round.take().is_some();
        self.saved = None;
        self.saving = Some(Saving {
            id,
            change,
            computer,
            looks: None,
        });
        orders.push(Order::Save(call));
    }

    fn ended(&mut self, id: SaveId, end: End<'_>, orders: &mut Vec<Order>) {
        let is_it = |saving: &mut Saving| saving.id == id && saving.looks.is_none();
        let Some(mut saving) = self.saving.take_if(is_it) else {
            return;
        };
        let end = match end {
            End::NotSent => SavedEnd::NotSaved,
            End::Refused(code) => match (code, &saving.change) {
                ("invalid_value", Change::TimeZone(_)) => SavedEnd::UnknownTimeZone,
                ("unknown_scope", Change::Knows(..)) => {
                    let its = |lane: &Lane| lane.computer.key == saving.computer;
                    if let Some(lane) = self.lanes.iter().position(its) {
                        self.ask_for_places(lane, orders);
                    }
                    SavedEnd::PlaceGone
                }
                _ => SavedEnd::NotSaved,
            },
            End::Answer(body) if let Some(Said::Whole(held)) = profile(body) => {
                self.takes(*held, &saving.computer, orders);
                SavedEnd::Done
            }
            End::Answer(_) | End::NotKnown => {
                // Only the computer that has got it can say what became of it. Another one may hear of it later.
                let computer = saving.computer.clone();
                self.source = Some(computer.clone());
                let its = |lane: &&Lane| lane.computer.key == computer;
                let session = (self.lanes.iter().find(its)).and_then(|lane| lane.computer.session);
                if session.is_some_and(|it| it.reads) {
                    saving.looks = Some(self.asks_for_the_profile(&computer, None, orders));
                    self.saving = Some(saving);
                    return;
                }
                self.is_owed = true;
                SavedEnd::NotConfirmed
            }
        };
        self.has_saved(saving, end, orders);
    }

    fn has_saved(&mut self, saving: Saving, end: SavedEnd, orders: &mut Vec<Order>) {
        self.saved = Some(Saved {
            id: saving.id,
            what: saving.change.what(),
            end,
        });
        self.looks_again_if_wanted(orders);
    }

    /// The computer that gets a change: the one whose profile is shown, or the first other one that can. For a workspace or a project
    /// it has to have that, because it refuses what it doesn't know.
    fn saver(&self, place: Option<&Scope>) -> Option<ComputerKey> {
        let can = |lane: &&Lane| {
            let has_it = place.is_none_or(|scope| lane.can_know(scope));
            has_it && lane.computer.session.is_some_and(|it| it.saves)
        };
        let is_other = |lane: &&Lane| self.source.as_ref() != Some(&lane.computer.key);
        let saver = self.lanes.iter().filter(can).min_by_key(is_other)?;
        Some(saver.computer.key.clone())
    }

    fn locked(&self) -> Option<Locked> {
        if self.saving.is_some() {
            return Some(Locked::Saving);
        }
        (self.saver(None).is_none()).then_some(Locked::NoComputer)
    }

    fn locked_in(&self, scope: &Scope) -> Option<Locked> {
        let is_nowhere = || self.saver(Some(scope)).is_none();
        (self.locked()).or_else(|| is_nowhere().then_some(Locked::NoneOfItsComputers))
    }

    /// The page "Personalization".
    pub fn page(&self) -> Page {
        Page {
            lines: self.held.as_ref().map(|held| self.lines(held)),
            locked: self.locked(),
            saving: self.saving.as_ref().map(|saving| saving.id),
            saved: self.saved.clone(),
            not_read: self.those(|lane| {
                lane.misses_profile && lane.computer.session.is_some_and(|it| it.reads)
            }),
        }
    }

    /// These computers, in the order of pairing.
    fn those(&self, are: impl Fn(&Lane) -> bool) -> Vec<ComputerKey> {
        let those = self.lanes.iter().filter(|lane| are(lane));
        those.map(|lane| lane.computer.key.clone()).collect()
    }

    fn lines(&self, held: &Held) -> Lines {
        let change = self.saving.as_ref().map(|saving| &saving.change);
        let text = |of: What, kept: &Kept<Arc<str>>| match change {
            Some(change) if change.what() == of => Line::saving(change),
            _ => Line::said(kept),
        };
        Lines {
            name: text(What::Name, &held.name),
            called: text(What::Called, &held.called),
            pronouns: text(What::Pronouns, &held.pronouns),
            technical: match change {
                Some(Change::Technical(level)) => Line::chosen(*level),
                _ => Line::said(&held.technical),
            },
            reply_length: match change {
                Some(Change::ReplyLength(length)) => Line::chosen(*length),
                _ => Line::said(&held.reply_length),
            },
            time_zone: text(What::TimeZone, &held.time_zone),
            known_in: held.knows.len(),
        }
    }

    /// The list "What you know".
    pub fn known(&self) -> Known {
        let mut all: BTreeMap<&Scope, Option<Arc<str>>> = BTreeMap::new();
        for (scope, _) in self.held.iter().flat_map(|held| &held.knows) {
            all.insert(scope, None);
        }
        for listed in self.lanes.iter().flat_map(Lane::listed) {
            if !listed.is_implicit || all.contains_key(&listed.scope) {
                let name = all.entry(&listed.scope).or_default();
                *name = name.take().or_else(|| listed.name.clone());
            }
        }
        let place = |(scope, name): (&Scope, Option<Arc<str>>)| {
            let text = match &self.saving {
                Some(saving) if saving.change.what() == What::Knows(scope.clone()) => {
                    Line::saving(&saving.change)
                }
                _ => {
                    let known = self.held.as_ref().and_then(|held| held.known_in(scope));
                    Line::said(&known.map_or(Kept::NotSet, Kept::Is))
                }
            };
            Place {
                scope: scope.clone(),
                name,
                text,
                locked: self.locked_in(scope),
            }
        };
        let mut places: Vec<Place> = all.into_iter().map(place).collect();
        places.sort_by_cached_key(|place| {
            let name = place.name.as_ref().unwrap_or(&place.scope.id);
            (
                place.scope.kind,
                name.to_lowercase(),
                place.scope.id.clone(),
            )
        });
        Known {
            places,
            is_reading: self.lanes.iter().any(|lane| lane.asked.is_some()),
            not_read: self.those(|lane| {
                lane.misses_places && lane.computer.session.is_some_and(|it| it.lists)
            }),
            away: self.those(|lane| lane.places.is_none() && lane.computer.session.is_none()),
        }
    }

    /// How technical the person is, by the last word of a computer. The app itself shows more or less for it, from the moment at which a
    /// change is saved. `None` if it isn't set, or if this version doesn't know the level.
    pub fn technical(&self) -> Option<Technical> {
        match self.held.as_ref()?.technical {
            Kept::Is(level) => Some(level),
            Kept::NotSet | Kept::NotKnown => None,
        }
    }
}

impl Lane {
    fn new(computer: &Computer) -> Self {
        Self {
            computer: computer.clone(),
            places: None,
            asked: None,
            misses_places: false,
            misses_profile: false,
        }
    }

    fn listed(&self) -> impl Iterator<Item = &Listed> {
        self.places.iter().flatten()
    }

    fn owes_its_places(&self) -> bool {
        let lists = self.computer.session.is_some_and(|it| it.lists);
        lists && self.misses_places && self.asked.is_none()
    }

    /// Whether the computer takes a line about this workspace or project.
    fn can_know(&self, scope: &Scope) -> bool {
        (self.listed()).any(|listed| listed.scope == *scope && !listed.is_implicit)
    }
}

impl<T: Clone> Line<T> {
    fn said(kept: &Kept<T>) -> Self {
        Self {
            value: kept.value(),
            is_saving: false,
        }
    }

    fn chosen(value: T) -> Self {
        Self {
            value: Value::Is { value },
            is_saving: true,
        }
    }
}

impl Line<Arc<str>> {
    fn saving(change: &Change) -> Self {
        Self {
            value: change
                .text()
                .map_or(Value::NotSet, |text| Value::Is { value: text.into() }),
            is_saving: true,
        }
    }
}
