//! From a tap to what became of it.
//!
//! A tap brings back the row that was on the screen. If the list has another one by now, nothing leaves: the vault itself
//! wouldn't always notice, because the number by which it knows a row stays the same when only its state changes.

use std::sync::Arc;

use phone_merge::ComputerKey;

use crate::{
    change::{Change, Now, Said, Verdict, read_answer, refusal},
    held::{Held, Kind, Version},
    prices::Draft,
    rows::{Action, ChangeState, Changing, NotDone, Place, Seen},
    signins::{AskId, Call, CallId, Heard, Lane, ListedRow, Orders, SignIns},
};

/// How a change has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End<'a> {
    /// With this answer, whole. A refusal of the vault is one, too: it can say more than its code.
    Answer(&'a [u8]),
    /// The computer has refused the call with this code, before the vault has seen it.
    Refused(&'a str),
    /// Surely nothing has reached the computer.
    NotSent,
    /// Nobody knows whether it has arrived.
    NotKnown,
}

/// What can have only one change at a time.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum TapKey {
    Row(Place),
    /// A permission. The same one can stand on several rows of a computer.
    Access(ComputerKey, Arc<str>),
}

impl TapKey {
    pub(crate) fn of(place: &Place, change: &Change) -> Self {
        match change {
            Change::RemoveAccess(grant) => Self::Access(place.computer.clone(), grant.clone()),
            _ => Self::Row(place.clone()),
        }
    }

    pub(crate) fn computer(&self) -> &ComputerKey {
        match self {
            Self::Row(place) => &place.computer,
            Self::Access(computer, _) => computer,
        }
    }
}

/// A change, from the tap to what a list says about it.
#[derive(Debug)]
pub(crate) struct Tap {
    /// `None` until it leaves.
    call: Option<CallId>,
    /// Where the person has tapped.
    pub place: Place,
    change: Change,
    /// The row that was on the screen then.
    row: Arc<Held>,
    revision: u64,
    state: TapState,
    /// Only a list that was asked for later than this knows of the end.
    after: u64,
}

/// A key that the person has kept on one computer.
///
/// Its other computers hear of that later, and until then they list their copies as before. Whoever kept the key on one of
/// those, too, would have it on two, and a "Delete" there would spare the one that is kept. So neither is offered for a copy
/// with these versions.
///
/// **After a new start of the app this is forgotten.** At worst the key then stays on two computers, and the list shows
/// that.
#[derive(Debug)]
pub(crate) struct KeptAlone {
    /// Where it's kept.
    pub place: Place,
    incarnation: Arc<str>,
    versions: Vec<Version>,
    /// Only a list that was asked for later than this knows of it.
    after: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TapState {
    /// Nothing has left. The plans are read once more, and have to be these.
    CheckingPrices(AskId, Draft),
    UnderWay,
    Done,
    NotKnown,
    Happened,
    DidNotHappen,
    NotDone(NotDone),
}

impl Tap {
    /// Whether nothing else may be changed meanwhile. After an end that lasts until a list has shown how things stand:
    /// before that, the screen shows an old row.
    pub(crate) fn is_busy(&self) -> bool {
        matches!(
            self.state,
            TapState::CheckingPrices(..) | TapState::UnderWay | TapState::Done | TapState::NotKnown
        )
    }

    /// What has to be remembered when it has kept a key on one computer. Without versions no other computer has a copy.
    fn keeps(&self) -> Option<KeptAlone> {
        let is_done = matches!(self.state, TapState::Done | TapState::Happened);
        let versions = self.row.sync.as_ref().filter(|its| !its.is_empty())?;
        (is_done && self.change == Change::OnlyHere(true)).then(|| KeptAlone {
            place: self.place.clone(),
            incarnation: self.row.incarnation.clone(),
            versions: versions.clone(),
            after: self.after,
        })
    }

    /// Whether it leaves only after this reading of the plans.
    pub(crate) fn waits_for(&self, ask: AskId) -> bool {
        matches!(&self.state, TapState::CheckingPrices(its, _) if *its == ask)
    }

    pub(crate) fn shown(&self, lane: Option<&Lane>) -> Changing {
        let kind = self.change.kind();
        Changing {
            kind,
            state: match &self.state {
                TapState::CheckingPrices(..) => ChangeState::CheckingPrices,
                TapState::UnderWay => ChangeState::UnderWay {
                    waits_for_person: kind.can_ask() && lane.is_some_and(|lane| lane.asks_person),
                },
                TapState::Done => ChangeState::Done,
                TapState::NotKnown => ChangeState::NotKnown,
                TapState::Happened => ChangeState::Happened,
                TapState::DidNotHappen => ChangeState::DidNotHappen,
                TapState::NotDone(why) => ChangeState::NotDone(why.clone()),
            },
        }
    }
}

impl SignIns {
    /// The person has tapped on something that needs no choice. The call goes out once, and never again by itself. There's
    /// none if the row has changed since it was shown, and then the page says so.
    pub fn tap(&mut self, seen: &Seen, action: &Action) -> Orders {
        let change = match action {
            Action::ClearCondition { .. } => Change::ClearCondition,
            Action::TurnBackOn => Change::TurnBackOn,
            Action::SignOut => Change::SignOut,
            Action::KeepOnlyHere => Change::OnlyHere(true),
            Action::ShareAgain => Change::OnlyHere(false),
            Action::Delete => Change::Delete,
            Action::RemoveAccess(grant) => Change::RemoveAccess(grant.clone()),
        };
        self.start(&seen.place, seen.revision, change, None)
    }

    /// `draft` has the plans that the person has chosen from, if any. They are read once more before anything leaves.
    pub(crate) fn start(
        &mut self,
        place: &Place,
        revision: u64,
        change: Change,
        draft: Option<Draft>,
    ) -> Orders {
        let mut orders = Orders::default();
        let key = TapKey::of(place, &change);
        if self.lane(&place.computer).is_none() || self.is_busy(&key, place) {
            return orders;
        }
        let row = match self.current(place, revision) {
            Ok(row) => row.held.clone(),
            Err((old, why)) => {
                // Without any row there's nothing that the page could say it about.
                if let Some(row) = old {
                    let state = TapState::NotDone(why);
                    self.put(key, place, change, row, revision, state);
                }
                return orders;
            }
        };
        if !change.fits(&row) || !self.lets_change(place, change.kind()) {
            return orders;
        }
        let ends_a_copy = matches!(change, Change::Delete | Change::OnlyHere(true));
        if ends_a_copy && self.kept_on(&place.computer, &row).is_some() {
            return orders;
        }
        if let Some(draft) = draft {
            let ask = self.ask_prices(&place.computer, draft.provider.clone());
            let state = TapState::CheckingPrices(ask.id, draft);
            self.put(key, place, change, row, revision, state);
            orders.asks.push(ask);
        } else {
            self.put(
                key.clone(),
                place,
                change,
                row,
                revision,
                TapState::UnderWay,
            );
            orders.calls.extend(self.leaves(&key));
        }
        orders
    }

    fn put(
        &mut self,
        key: TapKey,
        place: &Place,
        change: Change,
        row: Arc<Held>,
        revision: u64,
        state: TapState,
    ) {
        let tap = Tap {
            call: None,
            place: place.clone(),
            change,
            row,
            revision,
            state,
            after: self.number,
        };
        self.taps.insert(key, tap);
    }

    /// The only place where a change leaves.
    fn leaves(&mut self, key: &TapKey) -> Option<Call> {
        let id = CallId(self.next_number());
        let tap = self.taps.get_mut(key)?;
        tap.state = TapState::UnderWay;
        tap.call = Some(id);
        Some(Call {
            id,
            computer: tap.place.computer.clone(),
            kind: tap.change.kind(),
            params: tap.change.params(&tap.row),
        })
    }

    /// The row, if it's still the one that was on the screen. Otherwise why not, and the row that stands there now.
    fn current(
        &self,
        place: &Place,
        revision: u64,
    ) -> Result<&ListedRow, (Option<Arc<Held>>, NotDone)> {
        match self.find(place) {
            Some((_, row)) if row.revision == revision => Ok(row),
            Some((_, row)) => Err((Some(row.held.clone()), NotDone::RowChanged)),
            None => Err((None, NotDone::Gone)),
        }
    }

    /// Whether something else has to end first.
    pub(crate) fn is_busy(&self, key: &TapKey, place: &Place) -> bool {
        // There are never many, and mostly none.
        let is_busy = |key: &TapKey| self.taps.get(key).is_some_and(Tap::is_busy);
        !self.taps.is_empty() && (is_busy(key) || is_busy(&TapKey::Row(place.clone())))
    }

    /// Whether the computer can make such a change there now, as far as it's known.
    pub(crate) fn lets_change(&self, place: &Place, kind: crate::ChangeKind) -> bool {
        self.find(place).is_some_and(|(lane, row)| {
            row.held.moving.is_none()
                && lane.is_fresh()
                && lane.has_a_list()
                && !row.is_doubled
                && lane.lets_change(kind)
        })
    }

    /// The plans were read once more for a tap. Now it leaves, or it doesn't.
    pub(crate) fn prices_were_checked(&mut self, ask: AskId) -> Option<Call> {
        let (key, tap) = self.taps.iter().find(|(_, tap)| tap.waits_for(ask))?;
        let TapState::CheckingPrices(_, draft) = &tap.state else {
            return None;
        };
        let lane = self.lane(&tap.place.computer)?;
        let why = if lane.book.withdrawn {
            Some(NotDone::PricesWithdrawn)
        } else if !lane.book.holds(draft) {
            Some(NotDone::PricesChanged)
        } else if !lane.book.was_read(&draft.provider, ask.0) {
            Some(NotDone::PricesNotChecked)
        } else if let Err((_, why)) = self.current(&tap.place, tap.revision) {
            Some(why)
        } else if !self.lets_change(&tap.place, tap.change.kind()) {
            Some(NotDone::NotReached)
        } else {
            None
        };
        let key = key.clone();
        match why {
            None => self.leaves(&key),
            Some(why) => {
                self.taps.get_mut(&key)?.state = TapState::NotDone(why);
                None
            }
        }
    }

    /// How a change has ended. After [`End::NotKnown`] it may come once more, when somebody has found out.
    pub fn ended(&mut self, call: CallId, end: End<'_>) -> Heard {
        let mut heard = Heard::default();
        let after = self.number;
        let is_open = |tap: &Tap| {
            let waits = matches!(
                tap.state,
                TapState::UnderWay | TapState::NotKnown | TapState::DidNotHappen
            );
            tap.call == Some(call) && waits
        };
        let Some((key, tap)) = self.taps.iter().find(|(_, tap)| is_open(tap)) else {
            return heard;
        };
        let home = |member: Option<&str>| self.home(member, &tap.place.id, &tap.place.computer);
        let state = match end {
            End::NotSent => TapState::NotDone(NotDone::NotReached),
            End::NotKnown if tap.state == TapState::DidNotHappen => return heard,
            End::NotKnown => TapState::NotKnown,
            End::Refused(code) => {
                let names_versions = tap.change.names_versions(&tap.row);
                TapState::NotDone(refusal(code, names_versions, || home(None)))
            }
            End::Answer(body) => match read_answer(body, &tap.change, &tap.row, home) {
                Ok(Said::Done) => TapState::Done,
                Ok(Said::No(why)) => TapState::NotDone(why),
                Err(unexpected) => {
                    heard.unexpected = Some(unexpected);
                    TapState::NotKnown
                }
            },
        };
        let (key, computer) = (key.clone(), tap.place.computer.clone());
        if let Some(tap) = self.taps.get_mut(&key) {
            tap.state = state;
            tap.after = after;
            self.kept.extend(tap.keeps());
        }
        if end != End::NotSent {
            self.read_if_open(&computer, &mut heard.orders);
        }
        heard
    }

    /// Lets a list of a computer decide what became of the changes there.
    pub(crate) fn settle(&mut self, index: usize, asked: AskId) {
        let lane = &self.lanes[index];
        self.kept.retain(|one| {
            let place = &one.place;
            if place.computer != lane.computer.key || asked.0 <= one.after {
                return true;
            }
            let mut rows = lane.rows().iter();
            let row = rows.find(|row| row.held.id == place.id);
            let is_kept = |row: &ListedRow| {
                row.held.this_computer_only && row.held.incarnation == one.incarnation
            };
            row.map_or(!lane.is_proof(), is_kept)
        });
        let mut kept = Vec::new();
        self.taps.retain(|key, tap| {
            if *key.computer() != lane.computer.key || asked.0 <= tap.after {
                return true;
            }
            match tap.state {
                // From now on the row itself says it.
                TapState::Done => return false,
                TapState::NotKnown => {}
                _ => return true,
            }
            let mut there = lane.rows().iter().filter(|row| row.held.id == tap.place.id);
            let now = match (there.next(), there.next()) {
                (Some(row), None) => Now::There(&row.held),
                (None, _) if lane.is_proof() => Now::Gone,
                _ => Now::NotReadable,
            };
            tap.state = match tap.change.verdict(&tap.row, &now) {
                Verdict::Happened => TapState::Happened,
                Verdict::DidNotHappen => TapState::DidNotHappen,
                Verdict::Neither => return false,
                Verdict::NotKnown => TapState::NotKnown,
            };
            kept.extend(tap.keeps());
            true
        });
        self.kept.extend(kept);
    }

    /// The other computer that a key with exactly these versions is kept on, or is about to be, and whether it has done that.
    pub(crate) fn kept_on(&self, own: &ComputerKey, row: &Held) -> Option<(&Lane, bool)> {
        if row.kind == Kind::Account || row.this_computer_only || row.copy.is_some() {
            return None;
        }
        let versions = row.sync.as_deref()?;
        let is_it = |place: &Place, its: &[Version]| {
            place.computer != *own && place.id == row.id && are_the_same(its, versions)
        };
        let done = (self.kept.iter()).find(|one| is_it(&one.place, &one.versions));
        if let Some(one) = done {
            return Some((self.lane(&one.place.computer)?, true));
        }
        let its = |tap: &&Tap| {
            let versions = tap.row.sync.as_deref().unwrap_or_default();
            tap.change == Change::OnlyHere(true) && tap.is_busy() && is_it(&tap.place, versions)
        };
        let tap = self.taps.values().find(its)?;
        Some((self.lane(&tap.place.computer)?, false))
    }
}

/// Whether both name the same versions, in whatever order.
fn are_the_same(one: &[Version], other: &[Version]) -> bool {
    let has = |all: &[Version], one: &Version| {
        (all.iter()).any(|its| (&its.item, its.version) == (&one.item, one.version))
    };
    !one.is_empty()
        && one.len() == other.len()
        && one.iter().all(|its| has(other, its))
        && other.iter().all(|its| has(one, its))
}
