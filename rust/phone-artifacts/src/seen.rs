//! Up to which answer of a Fonso the person has seen each review on this phone.
//!
//! What is kept is the moment of the newest answer that stood on the page, in the time of the computer that has given it. So nobody
//! compares the clock of the phone with that of a computer, and an answer that hasn't reached the page yet, for example because there
//! was no network, stays new.

use phone_merge::{FonsoId, Millis};
use phone_notes::ReviewId;

use crate::limits::{ROOM, SEEN};

/// The reviews that were open, the one that was opened last at the end.
///
/// A review belongs to its Fonso and goes along when that moves, so it's kept by the two of them and not by the computer. The same id at
/// another Fonso is another review.
#[derive(Clone, Debug, Default)]
pub(crate) struct Seen {
    all: Vec<(FonsoId, ReviewId, Millis)>,
    /// What was kept is known. Before that, nothing may be written over it.
    is_known: bool,
}

impl Seen {
    pub fn is_known(&self) -> bool {
        self.is_known
    }

    /// Takes over what was kept. Something that can't be read counts as nothing. What was seen in the meantime comes on top. `true` if
    /// that has to be kept.
    pub fn is_kept(&mut self, kept: Option<&[u8]>) -> bool {
        self.is_known = true;
        let kept: Vec<(String, String, Millis)> =
            (kept.and_then(|kept| serde_json::from_slice(kept).ok())).unwrap_or_default();
        let kept = kept.into_iter();
        let kept = kept.map(|(fonso, review, at)| (fonso.into(), review.into(), at));
        let since = std::mem::replace(&mut self.all, kept.collect());
        let mut has_more = false;
        for (fonso, review, at) in since {
            has_more |= self.sees(&fonso, &review, at);
        }
        has_more
    }

    /// The review lies on the screen with everything up to this moment. `true` if that has to be kept.
    pub fn sees(&mut self, fonso: &FonsoId, review: &ReviewId, at: Millis) -> bool {
        let is_it = |its: &(FonsoId, ReviewId, Millis)| its.0 == *fonso && its.1 == *review;
        let place = self.all.iter().position(is_it);
        let before = place.map(|place| self.all.remove(place).2);
        let was_last = place == Some(self.all.len());
        // The page can have been opened with older notes than the last time.
        let at = before.map_or(at, |before| before.max(at));
        self.all.push((fonso.clone(), review.clone(), at));
        !was_last || before != Some(at)
    }

    /// `None` if the review was never open.
    pub fn until(&self, fonso: &FonsoId, review: &ReviewId) -> Option<Millis> {
        let mut all = self.all.iter();
        let its = all.find(|its| its.0 == *fonso && its.1 == *review)?;
        Some(its.2)
    }

    /// What has to be kept: those that were opened last, as many as there is room for.
    pub fn written(&mut self) -> Vec<u8> {
        let too_many = self.all.len().saturating_sub(SEEN);
        self.all.drain(..too_many);
        loop {
            let all: Vec<_> = (self.all.iter())
                .map(|(fonso, review, at)| (fonso.as_str(), review, at))
                .collect();
            let bytes = serde_json::to_vec(&all).unwrap_or_default();
            if bytes.len() <= ROOM || self.all.is_empty() {
                return bytes;
            }
            let some = self.all.len().div_ceil(8);
            self.all.drain(..some);
        }
    }
}
