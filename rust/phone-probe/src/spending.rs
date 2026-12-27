//! Opens the real Budgets page and Context tab and reports what they show, rather than asking either service itself.

use std::collections::BTreeMap;

use phone_all::{
    Budgets, BudgetsPage, BudgetsRow, Context, ContextFills, ContextOlder, ContextPage,
    ContextShown, ContextStepsStand, ContextTab, ContextView, Input, OnContext, Open, OpenContext,
    Page,
};
use phone_core::{
    PageNumber, Stage,
    phone_feature::{Feature as _, Reach},
};
use serde_json::{Value, json};

use crate::lines::{BudgetsOf, ContextOf, End, Refusal};
use crate::pages::Pages;
use crate::phone::Phone;
use crate::shown::code;

pub struct Reading {
    what: What,
    page: Option<PageNumber>,
    more: Option<More>,
}

enum What {
    Budgets(BudgetsOf),
    Context(ContextOf),
}

struct More {
    was_loading: bool,
    was: ContextOlder,
    oldest: Option<std::sync::Arc<str>>,
}

impl Reading {
    pub fn budgets(what: BudgetsOf) -> Self {
        Self {
            what: What::Budgets(what),
            page: None,
            more: None,
        }
    }

    pub fn context(what: ContextOf) -> Self {
        Self {
            what: What::Context(what),
            page: None,
            more: None,
        }
    }

    pub fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        let (feature, closed) = match &self.what {
            What::Budgets(what) => (Budgets::NAME, what.closed),
            What::Context(what) => (Context::NAME, what.closed),
        };
        let is_open = phone.open_page_of(feature);
        if closed {
            if let Some(page) = is_open {
                if let What::Context(what) = &self.what
                    && let Some(Page::Context(open)) = phone.pages.features.with(page)
                    && !phone
                        .pages
                        .fonso_named(&what.fonso)
                        .is_some_and(|row| row.fonso == open.fonso.id)
                {
                    return Some(Err(Refusal::new(
                        "not_shown",
                        "another Fonso's Context tab is open",
                    )));
                }
                phone.closes_a_feature(page);
            }
            return Some(Ok(json!({"closed": true})));
        }
        let Some(number) = self.page else {
            phone
                .pages
                .app
                .as_ref()
                .filter(|app| app.stage == Stage::Ready)?;
            let open = match &self.what {
                What::Budgets(_) => Open::Budgets(()),
                What::Context(what) => {
                    let fonso = phone.pages.fonso_named(&what.fonso)?.fonso.clone();
                    if what.older
                        && let Some(number) = is_open
                        && let Some(Page::Context(page)) = phone.pages.features.with(number)
                        && page.fonso.id == fonso
                        && phone.features.last().is_some_and(|(_, top)| *top == number)
                    {
                        self.page = Some(number);
                        phone.comes_to_the_front();
                        return self.goes_on(phone);
                    }
                    Open::Context(OpenContext {
                        fonso,
                        view: ContextView::Tab,
                    })
                }
            };
            phone.comes_to_the_front();
            self.page = Some(phone.opens_a_feature(open));
            return None;
        };
        if is_open != Some(number) {
            return Some(Err(Refusal::new(
                "closed",
                "another command has closed the page",
            )));
        }
        match phone.pages.features.with(number)? {
            Page::Budgets(page) => {
                let empty = phone
                    .pages
                    .app
                    .as_ref()
                    .is_some_and(|app| app.computers.is_empty());
                (page.page.shown.is_some() || page.page.cannot_read.is_some() || empty)
                    .then(|| Ok(budgets(page)))
            }
            Page::Context(page) => {
                let ContextShown::Tab(tab) = &page.shown else {
                    return None;
                };
                let not_yet_visible = tab.facts.steps == ContextStepsStand::Resting
                    && page
                        .on
                        .as_ref()
                        .is_some_and(|on| on.reach == Reach::Answering);
                let reading = tab.facts.steps == ContextStepsStand::Reading
                    || (tab.facts.steps != ContextStepsStand::Resting
                        && tab.facts.fills == ContextFills::Reading);
                if page.is_starting || not_yet_visible || reading {
                    return None;
                }
                if matches!(&self.what, What::Context(what) if what.older) {
                    let oldest = tab
                        .steps
                        .last()
                        .and_then(|piece| piece.steps.last())
                        .map(|row| &row.key.0);
                    let older = tab.facts.older;
                    if let Some(more) = &mut self.more {
                        more.was_loading |= older == ContextOlder::Loading;
                        if older == ContextOlder::Loading
                            || (!more.was_loading
                                && older == more.was
                                && oldest == more.oldest.as_ref())
                        {
                            return None;
                        }
                    } else if matches!(older, ContextOlder::Exist | ContextOlder::NotLoaded) {
                        self.more = Some(More {
                            was_loading: false,
                            was: older,
                            oldest: oldest.cloned(),
                        });
                        phone.does_at_a_feature(number, Input::Context(OnContext::NearTheEnd));
                        return None;
                    }
                }
                Some(Ok(context(page, tab)))
            }
            _ => None,
        }
    }

    pub fn shown(&self, pages: &Pages) -> Option<Value> {
        match pages.features.with(self.page?)? {
            Page::Budgets(page) => Some(budgets(page)),
            Page::Context(page) => match &page.shown {
                ContextShown::Tab(tab) => Some(context(page, tab)),
                _ => None,
            },
            _ => None,
        }
    }
}

fn budgets(page: &BudgetsPage) -> Value {
    let rows = page
        .page
        .shown
        .as_ref()
        .map_or(&[][..], |shown| &shown.rows);
    let mut sections = BTreeMap::<String, usize>::new();
    let mut totals_from = Vec::new();
    let mut reached = 0;
    let mut overall = None;
    let mut computer = None;
    let mut answers = false;
    if let Some(shown) = &page.page.shown {
        computer = Some(&shown.computer.name);
        answers = shown.answers;
    }
    for row in rows {
        *sections.entry(code(&row.section)).or_default() += 1;
        match &row.what {
            BudgetsRow::Overall => overall = row.amounts,
            BudgetsRow::Computer { computer, .. }
                if row.amounts.is_some_and(|amounts| {
                    amounts.today.spent.is_some() || amounts.month.spent.is_some()
                }) =>
            {
                if let Some(name) = computer
                    .paired
                    .as_ref()
                    .map(|one| &one.name)
                    .or(computer.reported.as_ref())
                {
                    totals_from.push(name);
                }
            }
            BudgetsRow::Reached { .. } => reached += 1,
            _ => {}
        }
    }
    if !sections.contains_key("computers")
        && let Some(name) = computer
    {
        totals_from.push(name);
    }
    let cannot_read = page
        .page
        .cannot_read
        .as_ref()
        .map(|why| code(&why.why))
        .or_else(|| page.computers.is_empty().then(|| "no_computers".to_owned()));
    json!({
        "page": "budgets",
        "computer": computer,
        "answers": answers,
        "cannot_read": cannot_read,
        "totals_from": totals_from,
        "today_nanos": overall.and_then(|amounts| amounts.today.spent).map(|amount| amount.to_string()),
        "month_nanos": overall.and_then(|amounts| amounts.month.spent).map(|amount| amount.to_string()),
        "sections": sections,
        "reached": reached,
    })
}

fn context(page: &ContextPage, tab: &ContextTab) -> Value {
    let facts = &tab.facts;
    let (total, window, used) = match &facts.fills {
        ContextFills::Measured(measured) => (measured.total, measured.window, measured.used),
        ContextFills::NotManaged { provider } => (*provider, None, None),
        _ => (None, None, None),
    };
    let why = match facts.steps {
        ContextStepsStand::Unavailable(why) => Some(code(&why)),
        _ => None,
    };
    json!({
        "page": "context",
        "fonso": page.fonso.id.as_str(),
        "computer": page.on.as_ref().map(|on| &on.name.name),
        "steps_stand": code(&facts.steps),
        "unavailable": why,
        "fills": code(&facts.fills),
        "fills_failed": facts.fills_failed,
        "total_tokens": total.map(|total| total.count),
        "window_tokens": window,
        "used": used.map(|share| share.part),
        "steps": facts.cache.steps,
        "cache": {
            "read": facts.cache.read.map(|read| read.part),
            "read_is_estimate": facts.cache.read.map(|read| read.is_estimate),
            "busts": facts.cache.busts,
            "steps": facts.cache.steps,
        },
        "older": code(&facts.older),
        "has_older": match facts.older {
            ContextOlder::Unknown => None,
            ContextOlder::Nothing => Some(false),
            _ => Some(true),
        },
    })
}
