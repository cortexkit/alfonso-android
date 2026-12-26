//! The notices in the bell: reading them, opening one, and putting one away.

use std::sync::Arc;

use phone_all::{Input, Notices, Open, OpenNotices, Page as Any};
use phone_core::phone_feature::Feature as _;
use phone_core::{ComputerKey, PageNumber, Stage};
use phone_notices::{Does, LeadsTo, NoticeKey, Opened, Page, Row, Told, Who};
use serde_json::{Value, json};

use crate::lines::{End, NoticeOf, NoticesOf, Refusal};
use crate::pages::Pages;
use crate::phone::Phone;
use crate::shown::{age, code};

/// The command. The page is open only as long as it runs, as the bell's sheet is on a phone.
pub struct Noticing {
    what: NoticesOf,
    page: Option<PageNumber>,
    /// The person has tapped "Dismiss".
    has_tapped: bool,
}

impl Noticing {
    pub fn new(what: NoticesOf) -> Self {
        Self {
            what,
            page: None,
            has_tapped: false,
        }
    }

    fn one(&self) -> Option<&NoticeOf> {
        self.what.open.as_ref().or(self.what.dismiss.as_ref())
    }

    /// The notice by the key of its computer, which the script names as the person does.
    fn key(&self, pages: &Pages) -> Option<Result<Option<NoticeKey>, Refusal>> {
        let app = pages.app.as_ref().filter(|app| app.stage == Stage::Ready)?;
        let Some(one) = self.one() else {
            return Some(Ok(None));
        };
        let mut computers = app.computers.iter();
        let its = computers.find(|row| *row.name.name == *one.computer);
        Some(match its {
            Some(row) => Ok(Some(NoticeKey {
                computer: row.key.clone(),
                id: one.id,
            })),
            None => Err(Refusal::new(
                "no_computer",
                "no paired computer has this name",
            )),
        })
    }

    pub fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        let key = match self.key(&phone.pages)? {
            Ok(key) => key,
            Err(why) => return Some(Err(why)),
        };
        let Some(number) = self.page else {
            phone.comes_to_the_front();
            let opens = match key {
                Some(key) => OpenNotices::One(key),
                None => OpenNotices::List,
            };
            self.page = Some(phone.opens_a_feature(Open::Notices(opens)));
            return None;
        };
        if phone.open_page_of(Notices::NAME) != Some(number) {
            let message = "another command has opened the notices";
            return Some(Err(Refusal::new("closed", message)));
        }
        let page = self.page(&phone.pages)?;
        let Some(key) = key else {
            return (!page.loading).then(|| Ok(self.shown(&phone.pages)));
        };
        if self.has_tapped {
            let is_gone = page.open.is_none() && page.rows.iter().all(|row| row.key != key);
            return is_gone.then(|| Ok(json!({})));
        }
        if page.told == Some(Told::NotThere) {
            return Some(Err(Refusal::new(
                "gone",
                "its computer doesn't have it any more",
            )));
        }
        let Some(Opened::Here(full)) = &page.open else {
            // It's looked for, or its computer isn't there. It opens as soon as it's found.
            return None;
        };
        if self.what.dismiss.is_none() {
            let words = self.what.words;
            let mut shown = row(&full.row, &phone.pages, words);
            shown["body"] = text(full.body.as_deref(), words);
            shown["created_ms"] = json!(age(full.created_at));
            shown["can_mute"] = json!(full.mute.is_some());
            return Some(Ok(shown));
        }
        self.has_tapped = true;
        phone.does_at_a_feature(number, Input::Notices(Does::Dismiss(key)));
        None
    }

    fn page(&self, pages: &Pages) -> Option<Arc<Page>> {
        match pages.features.with(self.page?)? {
            Any::Notices(page) => Some(page.its.clone()),
            _ => None,
        }
    }

    /// The page as it stands, for a command that has waited in vain.
    pub fn shown(&self, pages: &Pages) -> Value {
        let Some(page) = self.page(pages) else {
            return Value::Null;
        };
        let rows = page.rows.iter().map(|its| row(its, pages, self.what.words));
        json!({
            "page": "notices",
            "rows": rows.collect::<Vec<_>>(),
            "more": page.more,
            "loading": page.loading,
            "empty": page.empty,
            "muted": page.muted.len(),
            "not_read": page.unread_from.iter().map(|its| &*its.name).collect::<Vec<_>>(),
            "open": page.open.as_ref().map(code),
        })
    }

    /// The command has ended, and nobody looks at the page any more.
    pub fn is_over(&self, phone: &mut Phone) {
        if let Some(number) = self.page {
            phone.closes_a_feature(number);
        }
    }
}

fn named(computer: &ComputerKey, pages: &Pages) -> Option<String> {
    let mut computers = pages.app.as_ref()?.computers.iter();
    let row = computers.find(|row| row.key == *computer)?;
    Some(row.name.name.to_string())
}

/// How long a text is, and as much of it as the script has asked for.
fn text(text: Option<&str>, words: Option<usize>) -> Value {
    let Some(text) = text else { return Value::Null };
    let mut shown = json!({ "length": text.chars().count() });
    if let Some(words) = words {
        shown["words"] = text.chars().take(words).collect::<String>().into();
    }
    shown
}

fn row(row: &Row, pages: &Pages, words: Option<usize>) -> Value {
    let from = match &row.who {
        Who::Fonso { name, .. } | Who::Automation { name, .. } | Who::Other { name } => Some(name),
        Who::App => None,
    };
    let attachments = row.attachments.iter().map(|its| {
        let leads = match &its.leads {
            LeadsTo::Web(_) => "web",
            LeadsTo::Artifact { .. } => "artifact",
            LeadsTo::File { .. } => "file",
            LeadsTo::Nowhere => "nowhere",
        };
        json!({ "leads": leads, "title": text(its.title.as_deref(), words) })
    });
    json!({
        "computer": named(&row.key.computer, pages),
        "id": row.key.id,
        "who": code(&row.who),
        "from": from,
        "title": text(row.title.as_deref(), words),
        "text": text(row.text.as_deref(), words),
        "said": row.is_said,
        "urgent": row.is_urgent,
        "unread": row.is_unread,
        "resolved": row.resolved.is_some(),
        "attachments": attachments.collect::<Vec<_>>(),
        "updated_ms": age(Some(row.updated_at)),
    })
}
