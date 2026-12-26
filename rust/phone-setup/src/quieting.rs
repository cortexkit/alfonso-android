//! The taps on "Do not disturb" and "Sleep".

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_wire::{FleetRow, Hold, HoldLayer};

use crate::desk::Desk;
use crate::events::{End, Tap, TapId};
use crate::limits::{HOUR, LIST_FOLLOWS};
use crate::page::{QuietRow, Trouble};
use crate::quiet::{Quiet, QuietKind, Until};
use crate::zone::Zone;

/// One of the two rows.
#[derive(Debug)]
pub(crate) struct Quieting {
    pub kind: QuietKind,
    tap: Option<(TapId, Wanted)>,
    news: Option<Trouble>,
    taken: Option<Taken>,
}

/// What the person wants.
#[derive(Clone, Copy, Debug)]
enum Wanted {
    On(Option<Millis>),
    Off,
}

/// The computer has taken a tap, and its list still says what was before.
#[derive(Debug)]
struct Taken {
    wanted: Wanted,
    holds: Vec<Hold>,
    /// From then on the list counts, whatever it says: somebody else may have taken it back at once.
    until: Millis,
}

fn holds(row: Option<&FleetRow>) -> &[Hold] {
    row.map_or(&[], |row| &row.holds)
}

impl Quieting {
    pub fn new(kind: QuietKind) -> Self {
        Self {
            kind,
            tap: None,
            news: None,
            taken: None,
        }
    }

    fn state(&self, row: Option<&FleetRow>) -> Option<Quiet> {
        let holds = holds(row);
        let Some(taken) = &self.taken else {
            return Quiet::of(holds, self.kind);
        };
        match (taken.wanted, self.kind) {
            (Wanted::On(until), _) => Some(Quiet::ByPerson { until }),
            (Wanted::Off, QuietKind::Sleep) => None,
            // The Fonso itself, or somebody for all Fonsos, may still want it quiet.
            (Wanted::Off, QuietKind::DoNotDisturb) => {
                let others: Vec<Hold> = (holds.iter())
                    .filter(|hold| hold.layer != HoldLayer::UserAgent)
                    .cloned()
                    .collect();
                Quiet::of(&others, self.kind)
            }
        }
    }

    pub fn sets(
        &mut self,
        until: Until,
        zone: Option<&Zone>,
        (fonso, computer): (&FonsoId, &ComputerKey),
        desk: &mut Desk,
    ) {
        let until = match until {
            Until::OneHour => Some(desk.now.real + HOUR),
            Until::Morning => match zone {
                Some(zone) => Some(zone.next_morning(desk.now.real)),
                None => return,
            },
            Until::IEndIt => None,
        };
        let tap = Tap::Quieten {
            fonso: fonso.clone(),
            kind: self.kind,
            until,
        };
        self.sends(tap, Wanted::On(until), computer, desk);
    }

    pub fn ends(
        &mut self,
        row: Option<&FleetRow>,
        (fonso, computer): (&FonsoId, &ComputerKey),
        desk: &mut Desk,
    ) {
        if self.state(row).is_some_and(Quiet::can_end) {
            let tap = Tap::EndQuiet {
                fonso: fonso.clone(),
                kind: self.kind,
            };
            self.sends(tap, Wanted::Off, computer, desk);
        }
    }

    fn sends(&mut self, tap: Tap, wanted: Wanted, computer: &ComputerKey, desk: &mut Desk) {
        if self.tap.is_none() {
            self.news = None;
            self.tap = Some((desk.tap(computer, tap), wanted));
        }
    }

    pub fn has_tapped(&self) -> bool {
        self.tap.is_some()
    }

    pub fn is_ended(&mut self, id: TapId, end: &End, row: Option<&FleetRow>, now: Millis) -> bool {
        let Some((_, wanted)) = self.tap.take_if(|(its, _)| *its == id) else {
            return false;
        };
        self.news = match end {
            End::Done { .. } => {
                self.taken = Some(Taken {
                    wanted,
                    holds: holds(row).to_vec(),
                    until: now + LIST_FOLLOWS,
                });
                None
            }
            End::Refused(refusal) => Some(Trouble::Refused(refusal.clone())),
            End::NotSent => Some(Trouble::NotSent),
            End::NotKnown => Some(Trouble::NotKnown),
        };
        true
    }

    pub fn list_says(&mut self, row: Option<&FleetRow>) {
        self.taken.take_if(|taken| taken.holds != holds(row));
    }

    pub fn wake_at(&self) -> Option<Millis> {
        self.taken.as_ref().map(|taken| taken.until)
    }

    pub fn look_at_the_time(&mut self, now: Millis) {
        self.taken.take_if(|taken| taken.until <= now);
    }

    pub fn is_left(&mut self) {
        self.news = None;
    }

    pub fn row(&self, row: Option<&FleetRow>, has_zone: bool, can_tap: bool) -> QuietRow {
        let state = self.state(row);
        let mut choices = Vec::new();
        if can_tap {
            choices.push(Until::OneHour);
            choices.extend(has_zone.then_some(Until::Morning));
            choices.push(Until::IEndIt);
        }
        QuietRow {
            kind: self.kind,
            state,
            choices,
            can_end: can_tap && state.is_some_and(Quiet::can_end),
            is_sending: self.tap.is_some(),
            news: self.news.clone(),
        }
    }
}
