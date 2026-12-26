//! How many calls may be open for one computer.

use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use phone_core::phone_documents::Rank;
use tokio::sync::oneshot;

/// A service of a computer has a fixed number of places for all apps, and one phone must not take them all.
const OPEN_CALLS: usize = 6;

/// So many of them are never given to a reading of the lists. A long list on a slow network keeps its place for a minute, and
/// the person has just opened a chat.
const NOT_FOR_READINGS: usize = 2;

/// So many of them at most are given to what comes of documents and pictures. A piece of a megabyte keeps its place for as
/// long as a long list, and the lists have to go on meanwhile.
const FETCHES: usize = 3;

/// The places for the calls to one computer.
///
/// Looks go first, because somebody waits for each of them. The calls of the open chat and those for a document that the
/// person has opened come next, in the order in which they came: both fill a page that is still empty. The lists follow, then
/// what the features ask, the links, and the small pictures are last.
#[derive(Clone)]
pub(crate) struct Places(Arc<Mutex<Line>>);

#[derive(Default)]
struct Line {
    free: usize,
    /// So many places are given to fetches.
    fetches: usize,
    /// How many have ever waited, to tell who came first.
    last: u64,
    /// Those who wait, by [`Who`].
    waiting: BTreeMap<Who, VecDeque<(u64, oneshot::Sender<()>)>>,
}

/// Who wants a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Who {
    Look,
    Chat,
    /// Something of a document or a picture.
    Fetch(Rank),
    Reading,
    /// A page that the work loop doesn't know. The work loop has no more than three such calls out at the same time.
    Feature,
}

/// A place, as long as it lives.
pub(crate) struct Place(Places, Who);

/// Somebody in the line. It may have been given a place that it doesn't know of yet when it gives up.
struct Waiting {
    places: Places,
    who: Who,
    turn: oneshot::Receiver<()>,
}

impl Places {
    pub fn new() -> Self {
        Self(Arc::new(Mutex::new(Line {
            free: OPEN_CALLS,
            ..Line::default()
        })))
    }

    /// Waits for a place. Dropping the future leaves the line.
    pub async fn take(&self, who: Who) -> Place {
        let turn = {
            let mut line = self.line();
            // While somebody waits who may have one, there's no free one.
            if line.is_free_for(who) {
                line.give(who);
                return Place(self.clone(), who);
            }
            let (call, turn) = oneshot::channel();
            line.last += 1;
            let number = line.last;
            let waiting = line.waiting.entry(who).or_default();
            waiting.push_back((number, call));
            turn
        };
        let mut waiting = Waiting {
            places: self.clone(),
            who,
            turn,
        };
        // The line drops nobody before it has called them.
        let _ = (&mut waiting.turn).await;
        Place(self.clone(), who)
    }

    fn give_back(&self, who: Who) {
        self.line().take_back(who);
        loop {
            let next = {
                let mut line = self.line();
                let next = line.next();
                if let Some((who, _)) = &next {
                    line.give(*who);
                }
                next
            };
            let Some((who, call)) = next else {
                return;
            };
            // Whoever has left the line in the meantime is passed over.
            if call.send(()).is_ok() {
                return;
            }
            self.line().take_back(who);
        }
    }

    fn line(&self) -> MutexGuard<'_, Line> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Line {
    fn is_free_for(&self, who: Who) -> bool {
        let is_beside_the_lists = self.free > NOT_FOR_READINGS;
        match who {
            Who::Look | Who::Chat => self.free > 0,
            Who::Reading | Who::Feature => is_beside_the_lists,
            Who::Fetch(Rank::Opened) => self.free > 0 && self.fetches < FETCHES,
            Who::Fetch(Rank::Link | Rank::Small) => is_beside_the_lists && self.fetches < FETCHES,
        }
    }

    fn give(&mut self, who: Who) {
        self.free -= 1;
        self.fetches += usize::from(matches!(who, Who::Fetch(_)));
    }

    fn take_back(&mut self, who: Who) {
        self.free += 1;
        self.fetches -= usize::from(matches!(who, Who::Fetch(_)));
    }

    /// Whoever gets the next free place.
    fn next(&mut self) -> Option<(Who, oneshot::Sender<()>)> {
        let came = |who: Who| self.waiting.get(&who)?.front().map(|(number, _)| *number);
        let may_go = |who: &Who| self.is_free_for(*who) && came(*who).is_some();
        let opened = [Who::Chat, Who::Fetch(Rank::Opened)];
        let first = opened.into_iter().filter(may_go);
        let first = first.min_by_key(|who| came(*who));
        let after = [
            Who::Reading,
            Who::Feature,
            Who::Fetch(Rank::Link),
            Who::Fetch(Rank::Small),
        ];
        let next = (Some(Who::Look).filter(may_go))
            .or(first)
            .or_else(|| after.into_iter().find(may_go))?;
        let (_, call) = self.waiting.get_mut(&next)?.pop_front()?;
        Some((next, call))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.0.give_back(self.1);
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        self.turn.close();
        // Called, and gone before it could take the place.
        if self.turn.try_recv().is_ok() {
            self.places.give_back(self.who);
        }
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt as _;

    use super::*;

    #[test]
    fn looks_go_first_and_whoever_leaves_loses_no_place() {
        let places = Places::new();
        let take = |who| Box::pin(places.take(who));
        let mut held: Vec<Place> = (0..OPEN_CALLS)
            .map(|_| take(Who::Look).now_or_never().expect("there is room"))
            .collect();
        let mut reading = take(Who::Reading);
        let mut chat = take(Who::Chat);
        let mut look = take(Who::Look);
        let mut leaves = take(Who::Look);
        assert!((&mut reading).now_or_never().is_none());
        assert!((&mut chat).now_or_never().is_none());
        assert!((&mut look).now_or_never().is_none());
        assert!((&mut leaves).now_or_never().is_none());

        held.pop();
        assert!((&mut chat).now_or_never().is_none());
        let taken = (&mut look).now_or_never().expect("the look goes first");
        // The next one is called and gives up before it has noticed.
        held.pop();
        drop(leaves);
        let second = (&mut chat).now_or_never();
        assert!(second.is_some(), "the place went to nobody");
        held.pop();
        held.pop();
        assert!((&mut reading).now_or_never().is_none());
        held.pop();
        let third = (&mut reading).now_or_never();
        assert!(third.is_some(), "three are free");
        drop((taken, second, third, held));
        assert_eq!(places.line().free, OPEN_CALLS);
    }

    #[test]
    fn the_lists_and_the_features_never_take_the_place_of_a_chat() {
        let places = Places::new();
        let take = |who| Box::pin(places.take(who)).now_or_never();
        let kinds = [Who::Reading, Who::Feature].into_iter().cycle();
        let readings: Vec<Option<Place>> = kinds.take(OPEN_CALLS).map(take).collect();
        assert_eq!(
            readings.iter().flatten().count(),
            OPEN_CALLS - NOT_FOR_READINGS
        );
        assert!(take(Who::Chat).is_some());
    }

    /// All six places are taken, one of each kind waits, and then the places are given back one by one.
    #[test]
    fn what_was_opened_goes_in_line_with_the_chat_and_pictures_wait_behind_the_lists() {
        let places = Places::new();
        let take = |who| Box::pin(places.take(who));
        let mut held: Vec<Place> = (0..OPEN_CALLS)
            .map(|_| take(Who::Look).now_or_never().expect("there is room"))
            .collect();
        let wanted = [
            Who::Fetch(Rank::Small),
            Who::Fetch(Rank::Link),
            Who::Feature,
            Who::Reading,
            Who::Fetch(Rank::Opened),
            Who::Chat,
            Who::Fetch(Rank::Opened),
        ];
        let mut waiting: Vec<_> = wanted.into_iter().map(|who| (who, take(who))).collect();
        for (_, turn) in &mut waiting {
            assert!(turn.now_or_never().is_none());
        }
        let mut order = Vec::new();
        while !held.is_empty() {
            held.pop();
            waiting.retain_mut(|(who, turn)| {
                let Some(place) = turn.now_or_never() else {
                    return true;
                };
                order.push(*who);
                held.insert(0, place);
                false
            });
        }
        assert_eq!(
            order,
            [
                Who::Fetch(Rank::Opened),
                Who::Chat,
                Who::Fetch(Rank::Opened),
                Who::Reading,
                Who::Feature,
                Who::Fetch(Rank::Link),
                Who::Fetch(Rank::Small)
            ]
        );
        assert_eq!(places.line().free, OPEN_CALLS);
    }

    #[test]
    fn documents_never_have_more_than_three_places_and_the_lists_go_on_beside_them() {
        let places = Places::new();
        let take = |who| Box::pin(places.take(who));
        let opened = Who::Fetch(Rank::Opened);
        let mut pieces: Vec<Place> = (0..FETCHES)
            .map(|_| take(opened).now_or_never().expect("there is room"))
            .collect();
        let mut small = take(Who::Fetch(Rank::Small));
        let mut fourth = take(opened);
        assert!((&mut small).now_or_never().is_none());
        assert!((&mut fourth).now_or_never().is_none());
        let list = take(Who::Reading).now_or_never();
        assert!(list.is_some(), "the lists wait for documents");
        assert!(take(Who::Chat).now_or_never().is_some());
        // The next piece of an opened file goes before a small picture that has waited longer.
        pieces.pop();
        let next = (&mut fourth).now_or_never();
        assert!(next.is_some() && (&mut small).now_or_never().is_none());
        drop((pieces, next, list));
        assert!((&mut small).now_or_never().is_some());
        assert_eq!(places.line().fetches, 0);
    }
}
