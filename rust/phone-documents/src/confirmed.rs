//! Which pages the person has allowed to run fully.
//!
//! The permission is for one sealed bundle on one computer. A page that has changed has another bundle, so it asks again.

use std::fmt;
use std::sync::Arc;

use phone_merge::ComputerKey;
use serde::{Deserialize, Serialize};

use crate::limits::CONFIRMED;

/// The pages that run fully, in this crate's own form: what [`Order::RunFully`](crate::Order::RunFully) wants to be stored
/// and what [`Found`](crate::Found) gives back. If it gets lost, the person is asked again, and nothing else happens.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Confirmed(Vec<u8>);

impl Confirmed {
    /// Takes over what was stored, whatever it is.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// What has to be stored.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Without what is in it, because it names computers.
impl fmt::Debug for Confirmed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Confirmed")
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct One {
    computer: String,
    bundle: Arc<str>,
}

/// The same, to be asked. The one that was confirmed last stands at the end.
#[derive(Debug, Default)]
pub(crate) struct RunFully(Vec<One>);

impl RunFully {
    /// Something that can't be read is as good as nothing.
    pub fn read(stored: &Confirmed, is_paired: impl Fn(&str) -> bool) -> Self {
        let mut all: Vec<One> = serde_json::from_slice(&stored.0).unwrap_or_default();
        all.retain(|one| is_paired(&one.computer));
        let mut all = Self(all);
        all.shorten();
        all
    }

    pub fn has(&self, computer: &ComputerKey, bundle: &str) -> bool {
        let mut all = self.0.iter();
        all.any(|one| one.computer == computer.as_str() && *one.bundle == *bundle)
    }

    /// The person has confirmed this one. The result is what has to be stored.
    pub fn add(&mut self, computer: &ComputerKey, bundle: &Arc<str>) -> Confirmed {
        let one = One {
            computer: computer.as_str().to_owned(),
            bundle: Arc::clone(bundle),
        };
        self.0.retain(|other| *other != one);
        self.0.push(one);
        self.shorten();
        self.stored()
    }

    /// The computer is gone. The result is what has to be stored, if something of it was there.
    pub fn unpaired(&mut self, computer: &ComputerKey) -> Option<Confirmed> {
        let before = self.0.len();
        self.0.retain(|one| one.computer != computer.as_str());
        (self.0.len() < before).then(|| self.stored())
    }

    /// The person has signed out.
    pub fn clear(&mut self) -> Option<Confirmed> {
        let had_some = !self.0.is_empty();
        self.0.clear();
        had_some.then(|| self.stored())
    }

    fn shorten(&mut self) {
        let too_many = self.0.len().saturating_sub(CONFIRMED);
        self.0.drain(..too_many);
    }

    fn stored(&self) -> Confirmed {
        // It has only texts, so it can always be written.
        Confirmed(serde_json::to_vec(&self.0).unwrap_or_default())
    }
}
