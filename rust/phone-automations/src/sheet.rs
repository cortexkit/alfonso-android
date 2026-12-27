//! The sheet of one automation: what stands there from the list, and its details.

use std::sync::Arc;

use phone_merge::Millis;

use crate::{
    automations::{AskId, Automations, Now},
    held::{Held, State},
    lane::Clock,
    limits,
    page::is_silent,
    rows::{
        Approval, AutomationKey, CameFrom, Details, Full, InstallState, KeptBy, LastRun, Offer,
        Sheet,
    },
};

/// What makes the details of a row old: another state, version or last run.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Mark {
    state: State,
    version: Option<i64>,
    last_run: Option<LastRun>,
}

impl Mark {
    fn of(row: &Held) -> Self {
        Self {
            state: row.state.clone(),
            version: row.version,
            last_run: row.last_run.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct OpenSheet {
    pub key: AutomationKey,
    /// The row that counts now.
    pub row: Arc<Held>,
    details: Details,
    read: Option<AskId>,
    read_at: Option<Millis>,
    /// The row for which the details were asked for last.
    read_for: Option<Mark>,
}

impl OpenSheet {
    pub(crate) fn new(key: AutomationKey, row: Arc<Held>) -> Self {
        Self {
            key,
            row,
            details: Details::Reading,
            read: None,
            read_at: None,
            read_for: None,
        }
    }

    pub(crate) fn is_due(&self, row: &Held, clock: &mut Clock) -> bool {
        let is_new = self.read_for.as_ref() != Some(&Mark::of(row));
        !row.is_projected
            && self.read.is_none()
            && is_new
            && (self.read_at).is_none_or(|at| clock.has_come(at + limits::DETAILS_EVERY))
    }

    pub(crate) fn asked(&mut self, id: AskId, row: &Arc<Held>, now: Now) {
        self.read = Some(id);
        self.read_at = Some(now.steady);
        self.read_for = Some(Mark::of(row));
        if !matches!(self.details, Details::Here(_)) {
            self.details = Details::Reading;
        }
    }

    pub(crate) fn is_asked(&self, id: AskId) -> bool {
        self.read == Some(id)
    }

    pub(crate) fn here(&mut self, row: Held, full: Full) {
        self.read = None;
        self.row = Arc::new(row);
        let is_same = matches!(&self.details, Details::Here(before) if **before == full);
        if !is_same {
            self.details = Details::Here(Arc::new(full));
        }
    }

    pub(crate) fn failed(&mut self, details: Details) {
        self.read = None;
        // What was read before is still right, only older.
        if details == Details::Gone || !matches!(self.details, Details::Here(_)) {
            self.details = details;
        }
    }

    pub(crate) fn try_again(&mut self) {
        if self.read.is_none() && self.details == Details::NotRead {
            self.details = Details::Reading;
            self.read_for = None;
            self.read_at = None;
        }
    }

    pub(crate) fn end_session(&mut self) {
        self.read = None;
        self.read_at = None;
        self.read_for = None;
        if self.details == Details::NotRead {
            self.details = Details::Reading;
        }
    }
}

impl Automations {
    /// Gives the sheet the row that counts now.
    pub(crate) fn look_at_sheet(&mut self) {
        let Some(sheet) = &self.sheet else {
            return;
        };
        let row = match self.row(&sheet.key) {
            Some(row) => row.clone(),
            None => {
                let lane = self.lane(&sheet.key.computer);
                let Some(list) = lane.and_then(|lane| lane.list.as_ref()) else {
                    return;
                };
                // The list has everything that is left, so it was removed there, unless its row can't be read any more.
                let state = if list.has_unreadable(&sheet.key.id) {
                    State::Other(None)
                } else {
                    State::Removed
                };
                if sheet.row.state == state {
                    return;
                }
                Arc::new(Held {
                    state,
                    allowed: Some(Offer::default()),
                    ..Held::clone(&sheet.row)
                })
            }
        };
        if let Some(sheet) = &mut self.sheet {
            sheet.row = row;
        }
    }

    pub(crate) fn make_sheet(&mut self) -> Option<Sheet> {
        let sheet = self.sheet.as_ref()?;
        let (key, row) = (sheet.key.clone(), sheet.row.clone());
        let details = match &sheet.details {
            _ if row.is_projected => Details::NotYet,
            // The computer may never have been able to show them, and one that is silent can't. They are read when it's back.
            Details::Reading
                if (self.lane(&key.computer)).is_some_and(|lane| {
                    lane.is_refused() || is_silent(lane) || lane.is_here() && !lane.offers().details
                }) =>
            {
                Details::NotRead
            }
            details => details.clone(),
        };
        let mut card = self.card(&key, &row)?;
        let words = crate::cards::words_of(&row, &card.name, false);
        if words != card.words {
            Arc::make_mut(&mut card).words = words;
        }
        let lane = self.lane(&key.computer)?;
        let full = match &details {
            Details::Here(full) => Some(&**full),
            _ => None,
        };
        let came_from = self.came_from(lane, &row, full);
        let kept_by = row.kept_by.clone().or_else(|| {
            let persona = row.comes_with()?;
            Some(KeptBy::Persona(persona.name.clone()))
        });
        Some(Sheet {
            card,
            computer: lane.name.clone(),
            came_from,
            fires: row.fires.clone(),
            ends_with_first_match: row.ends_with_first_match,
            ends_at: row.ends_at,
            keys: row.keys.clone(),
            kept_by,
            asking: (self.press.as_ref())
                .filter(|press| press.question.key == key)
                .map(|press| press.question.clone()),
            details,
        })
    }

    fn came_from(&self, lane: &crate::lane::Lane, row: &Held, full: Option<&Full>) -> CameFrom {
        if let Some(persona) = row.comes_with() {
            return CameFrom::Persona(persona.name.clone());
        }
        if let Some(name) = &row.template {
            let template = self.template(lane, name);
            return CameFrom::Template {
                name: name.clone(),
                title: template.and_then(|template| template.title.clone()),
                by: row.made_by.clone(),
            };
        }
        let Some(owner) = row.installer() else {
            return CameFrom::NotKnown;
        };
        let is_the_one = |version: i64, state: &InstallState, approval: Option<&Approval>| {
            Some(version) == row.version
                && *state == InstallState::Approved
                && approval == Some(&Approval::Card)
        };
        let approved_at = full.and_then(|full| {
            let mut installs = full.installs.iter();
            installs
                .find(|one| is_the_one(one.version, &one.state, one.approval.as_ref()))?
                .decided_at
        });
        CameFrom::Installed {
            by: owner.clone(),
            approved_at,
        }
    }
}
