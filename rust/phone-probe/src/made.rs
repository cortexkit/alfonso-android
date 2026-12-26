//! What a Fonso has made and what the person has notes on.

use phone_all::ArtifactsPage;
use phone_artifacts::{About, Phase, Row, ShortType};
use serde_json::{Value, json};

use crate::lines::{ArtifactsOf, End, Refusal};
use crate::phone::Phone;
use crate::shown::{age, code};

/// Reading that page.
pub struct Listing {
    of: ArtifactsOf,
    /// It was opened, or older ones were asked for.
    has_begun: bool,
    /// The page as it was before older ones were asked for, and whether it has said since that they are being read.
    before: Option<(ArtifactsPage, bool)>,
}

impl Listing {
    pub fn new(of: ArtifactsOf) -> Self {
        Self {
            of,
            has_begun: false,
            before: None,
        }
    }

    pub fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        let fonso = phone.pages.fonso_named(&self.of.fonso)?.fonso.clone();
        let open = phone.artifacts().filter(|(its, _)| **its == fonso);
        let is_open = open.is_some();
        let page = open.and_then(|(_, page)| page).cloned();
        if !self.has_begun {
            self.has_begun = true;
            if self.of.to.is_none() {
                phone.opens_the_artifacts(fonso);
                return None;
            }
            let Some(page) = page else {
                let message = "without \"to\", this command opens the list";
                return Some(Err(Refusal::new("not_shown", message)));
            };
            if !page.has_more {
                return Some(Ok(shown(fonso.as_str(), &page)));
            }
            phone.wants_older_artifacts();
            self.before = Some((page, false));
            return None;
        }
        if !is_open {
            let message = "another page was opened before it was there";
            return Some(Err(Refusal::new("closed", message)));
        }
        let page = page?;
        if let Some((before, was_loading)) = &mut self.before {
            *was_loading |= page.is_loading_older;
            let has_come = !page.is_loading_older && (*was_loading || page != *before);
            if !has_come {
                return None;
            }
        }
        if page.has_failed {
            let why = Refusal::new("not_read", "the computer couldn't be asked, or it refused");
            return Some(Err(why.with("page", shown(fonso.as_str(), &page))));
        }
        let is_over = page.phase == Phase::Read || !page.is_there;
        is_over.then(|| Ok(shown(fonso.as_str(), &page)))
    }
}

/// The page that is open, for a command that has waited in vain.
pub fn open_page(phone: &Phone) -> Option<Value> {
    let (fonso, page) = phone.artifacts()?;
    Some(shown(fonso.as_str(), page?))
}

fn shown(fonso: &str, page: &ArtifactsPage) -> Value {
    json!({
        "page": "artifacts",
        "fonso": fonso,
        "is_there": page.is_there,
        "phase": code(&page.phase),
        "count": page.count,
        "has_more": page.has_more,
        "has_failed": page.has_failed,
        "new_replies": page.new_replies.iter().map(row).collect::<Vec<_>>(),
        "recent": page.recent.iter().map(row).collect::<Vec<_>>(),
    })
}

fn row(row: &Row) -> Value {
    let mut its = json!({
        "key": &*row.key,
        "title": &*row.title,
        "kind": code(&row.kind),
        "at_ms": age(row.at),
        "opens": code(&row.opens),
    });
    match &row.about {
        About::Notes { open, all } => {
            its["open_notes"] = (*open).into();
            its["notes"] = (*all).into();
        }
        About::File { short, bytes } => {
            its["type"] = match short {
                ShortType::Named(name) => (**name).into(),
                word => code(word).into(),
            };
            its["bytes"] = (*bytes).into();
        }
        About::Link(host) => its["host"] = host.as_deref().into(),
    }
    if let Some(why) = &row.without_notes {
        its["without_notes"] = code(why).into();
    }
    its
}
