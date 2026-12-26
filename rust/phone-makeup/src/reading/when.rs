//! When something is read, and which answer counts.
//!
//! Of each thing there's one reading under way at most, so no answer can overtake a newer one. What happens while it's out leads
//! to one more reading after it.

use std::{collections::BTreeMap, sync::Arc};

/// Which reading an answer belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AskId(pub(crate) u64);

/// One thing that is read by itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum What {
    /// The tools, flows and skills.
    Configuration,
    /// Whose roles the workers have.
    Roles,
    /// The plugins.
    Plugins,
    /// The abilities.
    Abilities,
    /// What one ability may reach.
    Choices(Arc<str>),
    /// The memory pack of the project.
    Pack,
    /// The pack that the chat uses, for a project that names none.
    PackInUse,
}

impl What {
    /// Whether a save can change what it says.
    pub(crate) fn is_changed_by_a_save(&self) -> bool {
        matches!(
            self,
            Self::Configuration | Self::Plugins | Self::Abilities | Self::Choices(_)
        )
    }
}

#[derive(Debug, Default)]
struct Lane {
    out: Option<AskId>,
    /// The answer that is out was asked for before the person saved something, or about something else. So it says nothing.
    is_void: bool,
    /// Something has happened since it was asked for.
    again: bool,
    /// It's to be read when it comes to the front.
    is_old: bool,
    was_asked: bool,
}

/// The readings under way.
#[derive(Debug, Default)]
pub(crate) struct Lanes {
    last: u64,
    lanes: BTreeMap<What, Lane>,
    asks: Vec<(AskId, What)>,
}

impl Lanes {
    fn of(&mut self, what: &What) -> &mut Lane {
        self.lanes.entry(what.clone()).or_default()
    }

    /// Reads it if that was never done, or if what is known has become old.
    pub fn want(&mut self, what: What) {
        let lane = self.of(&what);
        if !lane.was_asked || lane.is_old {
            self.renew(what);
        }
    }

    /// Reads it now. If a reading is out, another one follows it.
    pub fn renew(&mut self, what: What) {
        let next = AskId(self.last + 1);
        let lane = self.of(&what);
        lane.was_asked = true;
        lane.is_old = false;
        if lane.out.is_some() {
            lane.again = true;
            return;
        }
        lane.out = Some(next);
        lane.is_void = false;
        self.last = next.0;
        self.asks.push((next, what));
    }

    /// A number for a question that isn't about any of these things.
    pub fn number(&mut self) -> AskId {
        self.last += 1;
        AskId(self.last)
    }

    /// Reads it, if no reading is out already.
    pub fn refresh(&mut self, what: What) {
        if !self.is_out(&what) {
            self.renew(what);
        }
    }

    /// It's read when it comes to the front the next time.
    pub fn mark_old(&mut self, what: What) {
        self.of(&what).is_old = true;
    }

    /// What was asked for by now was about something else, so its answer doesn't count. The thing
    /// itself is read again as soon as its tab is in front.
    pub fn outdate(&mut self, what: What) {
        let lane = self.of(&what);
        lane.is_void = lane.out.is_some();
        lane.is_old = true;
    }

    /// Nothing that was asked for by now says how things stand after a save. Gives what has to be read again therefore.
    pub fn void(&mut self) -> Vec<What> {
        let out = self
            .lanes
            .iter_mut()
            .filter(|(what, lane)| lane.out.is_some() && what.is_changed_by_a_save());
        let voided = out.map(|(what, lane)| {
            lane.is_void = true;
            what.clone()
        });
        voided.collect()
    }

    /// What this reading is about, while it's out.
    pub fn what_is(&self, id: AskId) -> Option<&What> {
        let mut lanes = self.lanes.iter();
        lanes
            .find(|(_, lane)| lane.out == Some(id))
            .map(|(what, _)| what)
    }

    /// A reading has ended, and its answer isn't wanted. It has to be asked for again, if somebody needs it.
    pub fn ignore(&mut self, id: AskId) {
        for lane in self.lanes.values_mut().filter(|lane| lane.out == Some(id)) {
            *lane = Lane {
                was_asked: true,
                is_old: true,
                ..Lane::default()
            };
        }
    }

    /// A reading has ended. Gives what it was about, and whether its answer counts.
    pub fn heard(&mut self, id: AskId) -> Option<(What, bool)> {
        let mut lanes = self.lanes.iter_mut();
        let (what, lane) = lanes.find(|(_, lane)| lane.out == Some(id))?;
        let what = what.clone();
        lane.out = None;
        let counts = !std::mem::take(&mut lane.is_void);
        if std::mem::take(&mut lane.again) {
            self.renew(what.clone());
        }
        Some((what, counts))
    }

    pub fn is_out(&self, what: &What) -> bool {
        self.lanes.get(what).is_some_and(|lane| lane.out.is_some())
    }

    pub fn take_asks(&mut self) -> Vec<(AskId, What)> {
        std::mem::take(&mut self.asks)
    }
}
