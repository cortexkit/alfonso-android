//! Where each Fonso is at this moment, for a page that must not be wrong about it.
//!
//! The pages show the last word about a Fonso also when its computer is silent, and that's right for them. "It can still be stopped"
//! may not be said on such a ground. So here only computers count that answer now, and one word against them is enough for "nobody
//! knows".

use std::collections::HashMap;
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, FonsoRow, Location, Place, PlaceStatus};

use crate::{
    computers::{ComputerName, Computers},
    facts::{Facts, Move, MoveTo},
    input::Reach,
    views::{Views, computers_of},
};

/// Where a Fonso is by the computers that answer at this moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WhereNow {
    /// The computer that has it, by the id with which the computers speak about each other. It can be one that this phone isn't paired
    /// with. **`None` as soon as anything speaks against it:** no computer that answers is sure, two of them disagree, or a silent one
    /// has said last that the Fonso has moved on.
    pub on: Option<Arc<str>>,
    /// The move to another computer that is under way, by the word of one that answers.
    pub moves: Option<OnTheWay>,
}

/// A move of a Fonso from one computer to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnTheWay {
    /// What both computers call it.
    pub cut: Arc<str>,
    /// The computer that it leaves, by the id as in [`WhereNow::on`]. `None` when nobody has said yet what that computer calls itself.
    pub from: Option<Arc<str>>,
    /// The one that it goes to. `None` for the same reason.
    pub to: Option<Arc<str>>,
    /// What the person calls that one, or what it calls itself if this phone isn't paired with it.
    pub to_name: Option<Arc<ComputerName>>,
}

/// What a computer says about a Fonso, with that computer's place among the paired ones.
type Told<'a> = (usize, &'a Place<Option<Arc<Move>>>);

impl Views {
    /// Where every Fonso is now, as far as a computer that answers has a word about it. `is_new` says whether what a computer has told
    /// last about the places of the Fonsos is from its present session: only the caller knows the sessions.
    pub fn where_now(&self, is_new: impl Fn(&ComputerKey) -> bool) -> HashMap<FonsoId, WhereNow> {
        let computers = computers_of(&self.said, &self.known, &self.quiet);
        let mut told: HashMap<&FonsoId, (Vec<Told<'_>>, Vec<Told<'_>>)> = HashMap::new();
        for (at, computer) in self.known.computers.iter().enumerate() {
            let its = computers.find(&computer.key);
            let says_it_now =
                its.is_some_and(|its| its.reach == Reach::Answering) && is_new(&computer.key);
            for place in computer.places.iter().flatten() {
                let (now, before) = told.entry(&place.fonso).or_default();
                if says_it_now { now } else { before }.push((at, place));
            }
        }
        let rows = self.merged.fonsos.iter();
        let is_where = rows.filter_map(|row| {
            let (now, before) = told.get(&row.fonso)?;
            let its = WhereNow {
                on: surely_on(row, now, before, &computers),
                moves: on_the_way(now, &computers),
            };
            (its != WhereNow::default()).then(|| (row.fonso.clone(), its))
        });
        is_where.collect()
    }
}

/// The id of this computer, unless another paired one has the same: then nobody knows which of them is meant.
fn box_of(computers: &Computers<'_>, at: usize) -> Option<Arc<str>> {
    let its = computers.0.get(at)?.place_id?;
    let same = computers.0.iter().filter(|one| one.place_id == Some(its));
    (same.count() == 1).then(|| its.into())
}

/// The computer that a sure word names. The inner `None` is a word that names none.
fn named((at, place): &Told<'_>, computers: &Computers<'_>) -> Option<Arc<str>> {
    match place.status {
        PlaceStatus::HeldHere => box_of(computers, *at),
        PlaceStatus::HeldElsewhere => place.holder_box.as_ref().map(|its| its.as_str().into()),
        PlaceStatus::Archived | PlaceStatus::Unclaimed | PlaceStatus::Other => None,
    }
}

fn surely_on(
    row: &FonsoRow<Facts>,
    now: &[Told<'_>],
    before: &[Told<'_>],
    computers: &Computers<'_>,
) -> Option<Arc<str>> {
    // Only a move writes a claim, and the first one has the number 1.
    let is_sure = |(_, place): &&Told<'_>| place.known && !place.stale && place.epoch >= 1;
    let newest = (now.iter().filter(is_sure))
        .map(|(_, place)| place.epoch)
        .max()?;
    let mut says = (now.iter().filter(is_sure)).filter(|(_, place)| place.epoch == newest);
    let its = named(says.next()?, computers)?;
    let agrees = |told: &Told<'_>| named(told, computers).as_ref() == Some(&its);
    let mut later = (before.iter().filter(is_sure)).filter(|(_, place)| place.epoch >= newest);
    let nobody_objects = says.all(agrees)
        && later.all(|told| told.1.epoch == newest && agrees(told))
        && match &row.location {
            Location::On(key) => {
                computers.find(key).and_then(|computer| computer.place_id) == Some(&*its)
            }
            Location::Elsewhere { .. } => true,
            Location::NotRunning | Location::Archived | Location::Unknown => false,
        };
    nobody_objects.then_some(its)
}

/// The computer that a Fonso leaves knows how the move ends, so its word goes first.
fn on_the_way(now: &[Told<'_>], computers: &Computers<'_>) -> Option<OnTheWay> {
    let moves = now
        .iter()
        .filter_map(|(at, place)| Some((*at, place.epoch, place.carry.as_deref()?)));
    let (at, _, its) = moves.max_by_key(|(_, epoch, its)| {
        let leaves = matches!(its.to, MoveTo::Another { .. });
        (leaves, *epoch)
    })?;
    let (teller, peer) = (box_of(computers, at), Some(its.peer.clone()));
    let (from, to) = match its.to {
        MoveTo::Another { .. } => (teller, peer),
        MoveTo::ItsTeller(_) => (peer, teller),
    };
    Some(OnTheWay {
        cut: its.cut.clone(),
        from,
        to,
        to_name: computers.target(&its.to),
    })
}
