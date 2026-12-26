//! The model of a Fonso: the panel beside the message field, and choosing another model there. The panel is the app's own page, and it's
//! closed when the command ends.

use std::sync::Arc;

use phone_all::{Input, Open, OpenPanel, Page as Any};
use phone_core::PageNumber;
use phone_panel::{Apart, Below, Line, ListIs, NotChanged, OnPanel, Page, Row, Speed};
use serde_json::{Value, json};

use crate::deeds::Showing;
use crate::lines::{ChooseModel, End, PageName, Refusal};
use crate::phone::Phone;
use crate::shown::code;

/// A command that hasn't ended.
pub struct Choosing {
    fonso: String,
    shows: Showing,
    /// `None` for a command that only looks.
    wish: Option<ChooseModel>,
    page: Option<PageNumber>,
    /// The page as it was when the person has tapped. Every tap that sends something changes it at once.
    tapped: Option<Arc<Page>>,
}

impl Choosing {
    fn new(fonso: String, wish: Option<ChooseModel>) -> Self {
        let name = PageName::Chat {
            fonso: fonso.clone(),
            level: None,
            words: None,
        };
        Self {
            fonso,
            shows: Showing::new(name),
            wish,
            page: None,
            tapped: None,
        }
    }

    pub fn looks(fonso: String) -> Self {
        Self::new(fonso, None)
    }

    pub fn chooses(wish: ChooseModel) -> Self {
        Self::new(wish.fonso.clone(), Some(wish))
    }

    /// The command is over, however it has ended.
    pub fn is_over(&self, phone: &mut Phone) {
        if let Some(page) = self.page {
            phone.closes_a_feature(page);
        }
    }

    /// What the script has to know when the time is over.
    pub fn in_the_end(&self, phone: &Phone, why: Refusal) -> Refusal {
        let page = self.panel(phone).map(|its| page_json(&its));
        let why = why.with("page", page);
        match self.wish {
            Some(_) => why.with("may_have_run", self.tapped.is_some()),
            None => why,
        }
    }

    fn panel(&self, phone: &Phone) -> Option<Arc<Page>> {
        match phone.pages.features.with(self.page?)? {
            Any::Panel(page) => Some(page.its.clone()),
            _ => None,
        }
    }

    pub fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        phone.goes_back_to_the_chat(&self.fonso);
        if let Err(why) = self.shows.is_there(phone)? {
            return Some(Err(why));
        }
        let Some(page) = self.page else {
            let fonso = phone.pages.fonso_named(&self.fonso)?.fonso.clone();
            self.page = Some(phone.opens_a_feature(Open::Panel(OpenPanel { fonso })));
            return None;
        };
        let its = self.panel(phone)?;
        let Some(wish) = &self.wish else {
            return its.is_current.then(|| Ok(page_json(&its)));
        };
        if let Some(before) = &self.tapped {
            if *before == its {
                return None;
            }
            return match &its.below {
                Below::Changing | Below::Checking => None,
                Below::NotChanged(why) => Some(Err(not_changed(*why))),
                _ if !its.is_current => None,
                _ if wish.is_there(&its) => Some(Ok(page_json(&its))),
                _ => {
                    let message = "the computer has another model by now";
                    let why = Refusal::new("another_model", message);
                    Some(Err(why.with("page", page_json(&its))))
                }
            };
        }
        if !its.is_current {
            return None;
        }
        if !matches!(its.line, Line::Chosen(_)) {
            let message = "the program that runs the Fonso chooses its model itself";
            return Some(Err(Refusal::new("cannot_change", message)));
        }
        if its.list.is == ListIs::Failed {
            let message = "the computer hasn't said which models there are";
            return Some(Err(Refusal::new("no_list", message)));
        }
        if wish.is_there(&its) {
            return Some(Ok(page_json(&its)));
        }
        let taps = match wish.taps(&its) {
            Ok(taps) => taps,
            Err(why) => return Some(Err(why)),
        };
        for tap in taps {
            phone.does_at_a_feature(page, Input::Panel(tap));
        }
        self.tapped = Some(its);
        None
    }
}

impl ChooseModel {
    fn row<'a>(&self, page: &'a Page) -> Option<&'a Row> {
        let mut rows = page.list.rows.iter();
        rows.find(|row| *row.provider == *self.provider && *row.model == *self.model)
    }

    /// Whether the check and the filled chips are where the script wants them. A model with only the standard speed has no chip for it.
    fn is_there(&self, page: &Page) -> bool {
        let Some(row) = self.row(page).filter(|row| row.is_current) else {
            return false;
        };
        let mut efforts = row.efforts.iter().filter(|chip| chip.is_chosen);
        let mut speeds = row.speeds.iter().filter(|chip| chip.is_chosen);
        let effort = self.effort.as_deref();
        let speed = self.speed.as_deref();
        effort.is_none_or(|effort| efforts.any(|chip| *chip.effort == *effort))
            && speed.is_none_or(|speed| {
                row.speeds.is_empty() || speeds.any(|chip| chip.speed.word() == speed)
            })
    }

    /// What a person would tap, one after the other.
    fn taps(&self, page: &Page) -> Result<Vec<OnPanel>, Refusal> {
        let Some(row) = self.row(page) else {
            let message = "the computer has no such model for this Fonso";
            return Err(Refusal::new("no_such_model", message));
        };
        let mut taps = Vec::new();
        if let Some(effort) = &self.effort {
            let chip = row.efforts.iter().find(|chip| *chip.effort == **effort);
            let Some(chip) = chip else {
                let message = "the model has no such effort";
                return Err(Refusal::new("no_such_effort", message));
            };
            taps.push(OnPanel::TapsEffort {
                provider: row.provider.clone(),
                model: row.model.clone(),
                effort: chip.effort.clone(),
            });
        }
        if let Some(speed) = &self.speed {
            let chip = row.speeds.iter().find(|chip| chip.speed.word() == speed);
            let is_the_only_one = row.speeds.is_empty() && speed == Speed::Standard.word();
            match chip {
                Some(chip) => taps.push(OnPanel::TapsSpeed {
                    provider: row.provider.clone(),
                    model: row.model.clone(),
                    speed: chip.speed.clone(),
                }),
                None if is_the_only_one => {}
                None => {
                    let message = "the model has no such speed";
                    return Err(Refusal::new("no_such_speed", message));
                }
            }
        }
        if taps.is_empty() {
            taps.push(OnPanel::TapsRow {
                provider: row.provider.clone(),
                model: row.model.clone(),
            });
        }
        Ok(taps)
    }
}

fn not_changed(why: NotChanged) -> Refusal {
    let message = match why {
        NotChanged::NotKnown => "nobody knows whether it was changed; look again",
        _ => "the model wasn't changed",
    };
    Refusal::new(code(&why), message)
}

fn apart_json(apart: &Apart) -> Value {
    json!({
        "provider": apart.provider.as_ref().map(|its| &*its.name),
        "per_token": apart.per_token,
    })
}

fn row_json(row: &Row) -> Value {
    let efforts = row.efforts.iter().map(|chip| &*chip.effort);
    let speeds = row.speeds.iter().map(|chip| chip.speed.word());
    let default = row.efforts.iter().find(|chip| chip.is_default);
    json!({
        "provider": &*row.provider,
        "model": &*row.model,
        "name": &*row.name,
        "current": row.is_current,
        "apart": row.apart.as_ref().map(apart_json),
        "efforts": efforts.collect::<Vec<_>>(),
        "default_effort": default.map(|chip| &*chip.effort),
        "speeds": speeds.collect::<Vec<_>>(),
    })
}

fn page_json(page: &Page) -> Value {
    let shown = match &page.line {
        Line::NotKnown => None,
        Line::Fixed(shown) => shown.as_ref(),
        Line::Chosen(shown) => Some(shown),
    };
    let shown = shown.map(|shown| {
        json!({
            "provider": &*shown.provider,
            "model": &*shown.model,
            "name": &*shown.name,
            "effort": shown.effort.as_deref(),
            "speed": shown.speed.as_ref().unwrap_or(&Speed::Standard).word(),
        })
    });
    let below = match &page.below {
        Below::NotChanged(why) => code(why),
        below => code(below),
    };
    let stands_in = page.stands_in.as_ref();
    let rows = page.list.rows.iter().map(row_json);
    json!({
        "line": shown,
        "can_change": matches!(page.line, Line::Chosen(_)),
        "answered_by": stands_in.map(|its| &*its.answered),
        "below": below,
        "list": code(&page.list.is),
        "why_empty": match &page.list.is {
            ListIs::NothingToChoose(Some(empty)) => Some(code(&empty.why)),
            _ => None,
        },
        "models": rows.collect::<Vec<_>>(),
    })
}
