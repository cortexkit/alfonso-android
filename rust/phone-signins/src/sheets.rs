//! The three sheets on which the person chooses something: a plan, how it's paid, and a version of a key.
//!
//! A sheet belongs to the row that was on the screen when it was opened. When that one changes, or the plans on the sheet
//! aren't those that are served any more, the sheet is over, and nothing on it can be chosen.

use std::sync::Arc;

use crate::{
    change::Change,
    held::{Basis, Held},
    prices::{Book, Draft},
    rows::{
        Allowance, Cost, CostChoice, Place, PlanChoice, Seen, Sheet, SheetId, SheetOver,
        SheetShows, VersionChoice,
    },
    signins::{Lane, Orders, SignIns},
    taps::TapKey,
};

#[derive(Debug)]
pub(crate) struct OpenSheet {
    id: SheetId,
    place: Place,
    row: Arc<Held>,
    revision: u64,
    what: Chooses,
    over: Option<SheetOver>,
}

#[derive(Debug)]
enum Chooses {
    Plan(Draft),
    Cost,
    Version,
}

impl SignIns {
    /// The person wants another plan. The plans are read again, and if they are others now, the sheet is over.
    pub fn open_plans(&mut self, seen: &Seen) -> Orders {
        let mut orders = Orders::default();
        let Some(provider) = self.provider(&seen.place) else {
            return orders;
        };
        let lane = self.lane(&seen.place.computer);
        let Some(draft) = lane.and_then(|lane| lane.book.draft(&provider)) else {
            return orders;
        };
        if self.open_sheet(seen, Chooses::Plan(draft)) {
            orders
                .asks
                .push(self.ask_prices(&seen.place.computer, provider));
        }
        orders
    }

    /// The person wants to say how it's paid.
    pub fn open_cost(&mut self, seen: &Seen) {
        self.open_sheet(seen, Chooses::Cost);
    }

    /// The person wants to choose one of several versions.
    pub fn open_versions(&mut self, seen: &Seen) {
        self.open_sheet(seen, Chooses::Version);
    }

    /// Without a choice.
    pub fn close_sheet(&mut self) {
        self.sheet = None;
    }

    fn open_sheet(&mut self, seen: &Seen, what: Chooses) -> bool {
        let Some((_, row)) = self.find(&seen.place) else {
            return false;
        };
        let is_offered = match what {
            Chooses::Plan(_) => self.lets_change(&seen.place, crate::ChangeKind::SetPlan),
            Chooses::Cost => self.lets_change(&seen.place, crate::ChangeKind::SetCost),
            Chooses::Version => {
                !row.held.choices().is_empty()
                    && self.lets_change(&seen.place, crate::ChangeKind::KeepVersion)
            }
        };
        let is_busy = self.is_busy(&TapKey::Row(seen.place.clone()), &seen.place);
        if !is_offered || is_busy || row.held.copy.is_some() {
            return false;
        }
        let row = row.held.clone();
        self.sheet = Some(OpenSheet {
            id: SheetId(self.next_number()),
            place: seen.place.clone(),
            row,
            revision: seen.revision,
            what,
            over: None,
        });
        // The row can have changed since it was shown.
        self.look_at_sheet();
        true
    }

    /// This plan, or none, so that the vault finds it. A plan leaves only after the plans were read once more and are still
    /// the ones on the sheet. The sheet closes. Nothing happens if this can't be chosen on this sheet.
    pub fn choose_plan(&mut self, sheet: SheetId, tier: Option<&str>) -> Orders {
        self.choose(sheet, |open, _| match (&open.what, tier) {
            (Chooses::Plan(draft), Some(tier)) => {
                let plan = draft.plans.iter().find(|plan| *plan.tier == *tier)?;
                let is_new = open
                    .row
                    .plan
                    .as_ref()
                    .is_none_or(|own| own.tier != plan.tier);
                is_new.then(|| {
                    let change = Change::SetPlan(Some(plan.tier.clone()));
                    (change, Some(draft.clone()))
                })
            }
            // This one names no plan that could have changed.
            (Chooses::Plan(_), None) => {
                can_find(&open.row).then_some((Change::SetPlan(None), None))
            }
            _ => None,
        })
    }

    /// How it's paid. The sheet closes. Nothing happens if this can't be chosen on this sheet.
    pub fn choose_cost(&mut self, sheet: SheetId, cost: Cost) -> Orders {
        self.choose(sheet, |open, lane| {
            let mut choices = costs(&open.row, lane).into_iter();
            let choice = choices.find(|one| one.cost == cost)?;
            let is_there = matches!(open.what, Chooses::Cost);
            let can = is_there && choice.available && !choice.current;
            can.then_some((Change::SetCost(cost), None))
        })
    }

    /// The version to keep. The others are replaced on every computer. The sheet closes. Nothing happens if this can't be
    /// chosen on this sheet.
    pub fn choose_version(&mut self, sheet: SheetId, item: &str) -> Orders {
        self.choose(sheet, |open, _| {
            let choice = open.row.choices().iter().find(|one| *one.item == *item)?;
            let is_there = matches!(open.what, Chooses::Version);
            is_there.then(|| (Change::KeepVersion(choice.item.clone()), None))
        })
    }

    fn choose(
        &mut self,
        id: SheetId,
        what: impl FnOnce(&OpenSheet, &Lane) -> Option<(Change, Option<Draft>)>,
    ) -> Orders {
        let Some(open) = self.sheet.as_ref().filter(|open| open.id == id) else {
            return Orders::default();
        };
        let lane = self.lane(&open.place.computer);
        let chosen = lane.filter(|_| open.over.is_none() && self.can_choose(open));
        let Some((change, draft)) = chosen.and_then(|lane| what(open, lane)) else {
            return Orders::default();
        };
        let (place, revision) = (open.place.clone(), open.revision);
        self.sheet = None;
        self.start(&place, revision, change, draft)
    }

    fn can_choose(&self, open: &OpenSheet) -> bool {
        let kind = match open.what {
            Chooses::Plan(_) => crate::ChangeKind::SetPlan,
            Chooses::Cost => crate::ChangeKind::SetCost,
            Chooses::Version => crate::ChangeKind::KeepVersion,
        };
        self.lets_change(&open.place, kind)
            && !self.is_busy(&TapKey::Row(open.place.clone()), &open.place)
    }

    /// Looks whether the sheet is still about what is there.
    pub(crate) fn look_at_sheet(&mut self) {
        let Some(open) = self.sheet.as_ref().filter(|open| open.over.is_none()) else {
            return;
        };
        let over = match self.find(&open.place) {
            None => Some(SheetOver::Gone),
            Some((_, row)) if row.revision != open.revision => Some(SheetOver::RowChanged),
            Some((lane, _)) => match &open.what {
                Chooses::Plan(_) if lane.book.withdrawn => Some(SheetOver::PricesWithdrawn),
                Chooses::Plan(draft) if !lane.book.holds(draft) => Some(SheetOver::PricesChanged),
                _ => None,
            },
        };
        if let Some(open) = self.sheet.as_mut() {
            open.over = over;
        }
    }

    /// The sheet that is open.
    pub fn sheet(&self) -> Option<Sheet> {
        let open = self.sheet.as_ref()?;
        let lane = self.lane(&open.place.computer);
        let shows = match (open.over, lane, &open.what) {
            (Some(over), ..) => SheetShows::Over(over),
            (None, None, _) => SheetShows::Over(SheetOver::Gone),
            (None, Some(lane), Chooses::Plan(draft)) => plans(&open.row, draft, &lane.book),
            (None, Some(lane), Chooses::Cost) => SheetShows::Cost {
                choices: costs(&open.row, lane).into(),
            },
            (None, Some(lane), Chooses::Version) => SheetShows::Versions {
                versions: self.versions(&open.row, lane),
            },
        };
        Some(Sheet {
            id: open.id,
            place: open.place.clone(),
            name: open.row.name.clone(),
            label: open.row.label.clone(),
            can_choose: !matches!(shows, SheetShows::Over(_)) && self.can_choose(open),
            shows,
        })
    }

    fn versions(&self, row: &Held, own: &Lane) -> Vec<VersionChoice> {
        let one = |one: &crate::held::Version| {
            let owner = one
                .owner
                .as_ref()
                .map(|owner| format!("fed-computer:{owner}"));
            let is_it = |lane: &&Lane| owner.is_some() && lane.vault() == owner.as_deref();
            // The computer whose list this is comes first, if two should call themselves the same.
            let saved_on = std::iter::once(own).chain(&self.lanes).find(is_it);
            VersionChoice {
                item: one.item.clone(),
                computer: saved_on.map(|lane| lane.name.clone()),
                created_at: one.created_at,
                in_use: one.in_use,
            }
        };
        row.choices().iter().map(one).collect()
    }
}

/// The person has set a plan, and can take that back.
fn can_find(row: &Held) -> bool {
    row.plan.as_ref().is_some_and(|plan| plan.by_person)
}

fn plans(row: &Held, draft: &Draft, book: &Book) -> SheetShows {
    let own = row.plan.as_ref();
    let found = own.filter(|plan| !plan.by_person);
    let provider = book.name(&draft.provider).unwrap_or(&draft.provider);
    let choices = draft.plans.iter().map(|plan| PlanChoice {
        tier: plan.tier.clone(),
        name: plan.name.clone(),
        provider: provider.clone(),
        price: plan.price.clone(),
        current: own.is_some_and(|own| own.tier == plan.tier),
        found: found.is_some_and(|own| own.tier == plan.tier),
    });
    SheetShows::Plans {
        plans: choices.collect(),
        found: found.map(|own| {
            let listed = draft.plans.iter().find(|plan| plan.tier == own.tier);
            let name = own.name.as_ref();
            let name = name.or_else(|| listed.and_then(|plan| plan.name.as_ref()));
            name.unwrap_or(&own.tier).clone()
        }),
        can_find: can_find(row),
    }
}

/// Whether the cost that the vault works out by itself can't be trusted, because the list that it comes from isn't.
pub(crate) fn is_withdrawn(row: &Held, lane: &Lane) -> bool {
    let has_prices = lane.computer.offers.as_ref().is_some_and(|its| its.prices);
    has_prices && lane.book.withdrawn && row.provider.is_some() && row.copy.is_none()
}

fn costs(row: &Held, lane: &Lane) -> [CostChoice; 3] {
    let is_withdrawn = is_withdrawn(row, lane);
    [Cost::Default, Cost::PayPerUse, Cost::CoveredByPlan].map(|cost| CostChoice {
        cost,
        current: match cost {
            Cost::Default => !row.cost_is_chosen,
            Cost::PayPerUse => row.cost_is_chosen && row.cost == Some(Basis::PayPerUse),
            Cost::CoveredByPlan => row.cost_is_chosen && row.cost == Some(Basis::CoveredByPlan),
        },
        available: cost != Cost::Default || row.cost_is_chosen || !is_withdrawn,
        loses: (row.allowance.as_ref())
            .filter(|_| cost != Cost::PayPerUse)
            .map(|allowance| Allowance {
                amount: allowance.amount.clone(),
                unit: allowance.unit.clone(),
            }),
        leaves_unknown: cost == Cost::Default && is_withdrawn && row.cost_is_chosen,
    })
}
