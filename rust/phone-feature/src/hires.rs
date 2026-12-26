//! The hires that the person has pressed for, as they stand in the facts.

use std::fmt;
use std::sync::Arc;

use phone_hiring::{HireFacts, HireNow, HireRequest, Stage};
use phone_views::ComputerKey;

/// A hire that the person hasn't put away yet.
#[derive(Clone, PartialEq, Eq)]
pub struct OpenHire {
    /// Its key.
    pub key: Arc<str>,
    /// The computer that hires.
    pub computer: ComputerKey,
    /// What it's about. After a start of the app this is all that is left of the form.
    pub facts: Arc<HireFacts>,
    /// How it stands.
    pub now: HireNow,
}

/// Without what it's about, which is the person's own words.
impl fmt::Debug for OpenHire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (key, computer, now) = (&self.key, &self.computer, &self.now);
        write!(f, "OpenHire({key} at {computer}, {now:?})")
    }
}

/// All of them. The core and the toy world keep it with the words of `phone_changes`, in the same way.
///
/// `phone_changes` says of a hire that couldn't be written down once that it's so, and forgets it. **Here it stays** until the person has
/// seen it or hires again, or the form would wait for it for ever.
#[derive(Debug, Default)]
#[doc(hidden)]
pub struct OpenHires {
    /// The lines from before the start of the app are known.
    are_known: bool,
    list: Vec<OpenHire>,
    /// Those that `phone_changes` has got and hasn't written down yet, by the number of their command.
    handed: Vec<(u64, HireRequest)>,
}

fn is_unwritten(open: &OpenHire) -> bool {
    matches!(open.now.stage, Stage::NotStored { .. })
}

impl OpenHires {
    /// The person hires, and `phone_changes` gets it with the number of this command.
    pub fn begins(&mut self, command: u64, hire: HireRequest) {
        self.list.retain(|open| !is_unwritten(open));
        self.handed.push((command, hire));
    }

    /// This command has ended. `false` if it wasn't one of these.
    pub fn has_ended(&mut self, command: u64, is_kept: bool) -> bool {
        let is_it = |its: &mut (u64, _)| its.0 == command;
        let Some((_, hire)) = self.handed.extract_if(.., is_it).next() else {
            return false;
        };
        if !is_kept && !self.list.iter().any(|open| *open.key == *hire.key) {
            // The storage never said anything, so it hasn't gone either.
            self.not_stored(&hire);
        }
        true
    }

    /// It surely hasn't left, and nobody will send it.
    pub fn not_stored(&mut self, hire: &HireRequest) {
        let now = HireNow {
            standing: hire.standing.clone(),
            stage: Stage::NotStored { full: false },
        };
        let facts = Arc::new(HireFacts::read(&hire.params));
        self.stands(&hire.key, hire.computer.clone(), facts, now);
    }

    /// How it stands now.
    pub fn stands(
        &mut self,
        key: &str,
        computer: ComputerKey,
        facts: Arc<HireFacts>,
        now: HireNow,
    ) {
        match self.list.iter_mut().find(|open| *open.key == *key) {
            Some(open) => (open.facts, open.now) = (facts, now),
            None => self.list.push(OpenHire {
                key: key.into(),
                computer,
                facts,
                now,
            }),
        }
    }

    /// Its line is deleted, or another one has taken its place.
    pub fn is_gone(&mut self, key: &str) {
        self.list.retain(|open| *open.key != *key);
    }

    /// The person has seen how it stands. For one that has a line, `phone_changes` says whether that goes.
    pub fn was_seen(&mut self, key: &str) {
        (self.list).retain(|open| !(is_unwritten(open) && *open.key == *key));
    }

    /// Every other computer is unpaired.
    pub fn are_paired(&mut self, is_paired: impl Fn(&ComputerKey) -> bool) {
        self.list.retain(|open| is_paired(&open.computer));
        self.handed.retain(|(_, hire)| is_paired(&hire.computer));
    }

    /// The lines from before the start are known, also when there were none.
    pub fn are_known(&mut self) {
        self.are_known = true;
    }

    /// For the facts, the oldest first. `known` is the last piece, and comes back as long as nothing has changed.
    pub fn facts(&self, known: Option<&Arc<[OpenHire]>>) -> Option<Arc<[OpenHire]>> {
        self.are_known.then(|| match known {
            Some(known) if known[..] == self.list[..] => known.clone(),
            _ => self.list.as_slice().into(),
        })
    }
}
