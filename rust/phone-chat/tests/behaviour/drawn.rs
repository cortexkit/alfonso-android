//! What a phone has around the cards of the tools: its store, the heights on its screen, and the questions on their way.

use std::collections::{BTreeMap, BTreeSet};

use phone_chat::phone_display::{
    Below, Form, Found, FoundView, KeptView, Part, Piece, RowCard, Shows, Stored,
};
use phone_chat::{CallState, CardJob, Key, Request, Row, Says, Window};

/// The two tables in `cache.db`, in memory.
#[derive(Clone, Default)]
pub struct Shelf {
    /// In the order in which they were last used, the one that was used most recently at the end.
    pub views: Vec<KeptView>,
    pub templates: BTreeMap<String, Vec<u8>>,
    /// The storage takes its time: what it reads has to be handed in with [`Shelf::reads`].
    pub is_slow: bool,
    late: Vec<Stored>,
    /// Everything that it had to do.
    pub jobs: Vec<CardJob>,
}

impl Shelf {
    pub fn does(&mut self, job: CardJob) -> Option<Stored> {
        self.jobs.push(job.clone());
        match job {
            CardJob::Read { views, templates } => {
                let stored = Stored {
                    views: (views.iter())
                        .filter_map(|pin| {
                            let kept = self.views.iter().find(|its| its.pin == *pin)?;
                            Some((pin.clone(), kept.body.clone()))
                        })
                        .collect(),
                    templates: (templates.iter())
                        .filter_map(|digest| {
                            let kept = self.templates.get(&**digest)?;
                            Some((digest.clone(), kept.clone()))
                        })
                        .collect(),
                };
                if self.is_slow {
                    self.late.push(stored);
                    return None;
                }
                return Some(stored);
            }
            CardJob::KeepView(view) => {
                self.views.retain(|its| its.pin != view.pin);
                self.views.push(view);
            }
            CardJob::KeepTemplate(digest, bytes) => {
                self.templates.insert(digest.to_string(), bytes.to_vec());
            }
            CardJob::Delete { views, templates } => {
                self.views.retain(|its| !views.contains(&its.pin));
                self.templates
                    .retain(|digest, _| !templates.iter().any(|its| **its == **digest));
            }
        }
        None
    }

    /// What a slow storage has read meanwhile.
    pub fn reads(&mut self) -> Vec<Stored> {
        std::mem::take(&mut self.late)
    }

    /// What a new start finds.
    pub fn found(&self) -> Found {
        let views = self.views.iter().map(|its| FoundView {
            pin: its.pin.clone(),
            revision: its.revision,
            row: its.row.clone(),
            page: its.page.clone(),
        });
        Found {
            views: views.collect(),
            templates: (self.templates.keys())
                .map(|digest| digest.as_str().into())
                .collect(),
        }
    }
}

/// How high the rows on the screen are. None may change while it's there.
#[derive(Default)]
pub struct Heights {
    window: Option<(Key, Key, bool)>,
    seen: BTreeMap<Key, Form>,
}

pub fn form(row: &Row) -> Option<Form> {
    match &row.says {
        Says::Call(call) => Some(call.form),
        Says::Notice(notice) => Some(notice.form),
        _ => None,
    }
}

/// When the end of the chat is on the screen, at most so many of the last rows are, too.
const SCREEN: usize = 60;

impl Heights {
    pub fn sees(&mut self, window: &Window, rows: &[Row]) {
        let (first, last) = (window.first.clone(), window.last.clone());
        self.window = Some((first, last, window.is_at_end));
        let on_screen = self.on_screen(rows);
        // What comes into sight now can have been far away until now, and then it's made for this moment.
        self.seen.retain(|key, _| on_screen.contains(key));
    }

    fn on_screen(&self, rows: &[Row]) -> BTreeSet<Key> {
        let at = |key: &Key| rows.iter().position(|row| row.key == *key);
        let range = self.window.as_ref().and_then(|(first, last, is_at_end)| {
            let (first, last) = (at(first)?, at(last)?);
            Some(match is_at_end {
                true => first.max(rows.len().saturating_sub(SCREEN))..rows.len(),
                false => first..last + 1,
            })
        });
        let rows = range.and_then(|range| rows.get(range)).unwrap_or_default();
        rows.iter().map(|row| row.key.clone()).collect()
    }

    /// A batch has come, and these are the rows now. With `has_more` some of them are still on their way.
    pub fn stay(&mut self, rows: &[Row], has_more: bool) {
        let on_screen = self.on_screen(rows);
        self.seen.retain(|key, _| on_screen.contains(key));
        for row in rows.iter().filter(|row| on_screen.contains(&row.key)) {
            let Some(form) = form(row) else {
                self.seen.remove(&row.key);
                continue;
            };
            match self.seen.get(&row.key) {
                Some(before) => assert_eq!(*before, form, "a row jumps: {row:#?}"),
                None if !has_more => _ = self.seen.insert(row.key.clone(), form),
                None => {}
            }
        }
    }
}

/// What holds for every card, whoever has made it.
pub fn hides_nothing(rows: &[Row]) {
    for row in rows {
        let Says::Call(call) = &row.says else {
            continue;
        };
        assert!(!call.title.is_empty(), "the plain row is always there");
        let Some(card) = &call.card else { continue };
        assert!(!card.title.trim().is_empty(), "{row:#?}");
        assert!(card.failed || !call.failed, "it has failed: {row:#?}");
        let runs = call.state == CallState::Runs;
        assert!(
            !runs || card.end.is_none() && !card.failed,
            "it still runs: {row:#?}"
        );
        assert!(card.below.is_none() || call.form.below != Below::Nothing);
    }
}

/// The questions about cards that are on their way, by their numbers.
#[derive(Default)]
pub struct Questions(BTreeMap<u64, Vec<String>>);

impl Questions {
    /// `is_open` says of a question whether an answer can still come.
    pub fn asks(&mut self, number: u64, request: &Request, is_open: impl Fn(u64) -> bool) {
        // An app that has started anew counts from the beginning, so the number of this question, whatever it's about, can be that of a
        // question of the last one.
        self.0.remove(&number);
        let params = &request.params;
        let about: Vec<String> = match request.operation {
            "display.views" => {
                let pins = params["pins"].as_array().expect("pins").iter();
                pins.map(|pin| pin.as_str().unwrap().to_owned()).collect()
            }
            "display.template" => vec![params["digest"].as_str().unwrap().to_owned()],
            "session.tool_detail" | "session.view_read" => {
                vec![format!("{} {params}", request.operation)]
            }
            _ => return,
        };
        self.0.retain(|number, _| is_open(*number));
        let already: Vec<&String> = self.0.values().flatten().collect();
        for one in &about {
            assert!(!already.contains(&one), "{one} is asked for twice at once");
        }
        self.0.insert(number, about);
    }
}

/// What the row's line says at its end.
pub fn end(card: &RowCard) -> Option<String> {
    Some(words(&card.end.as_ref()?.parts))
}

/// The words of some parts.
pub fn words(parts: &[Part]) -> String {
    let words = parts.iter().filter_map(|part| match &part.shows {
        Shows::Text(text) => Some(text.source.text.clone()),
        Shows::Badge { text, .. } => Some(text.clone()),
        Shows::Title { title, .. } => Some(title.clone()),
        Shows::Source(source) => Some(source.text.clone()),
        Shows::Words(words) => {
            let pieces = words.pieces.iter().map(|piece| match piece {
                Piece::Words { text, .. } | Piece::Badge { text, .. } => text.clone(),
                other => format!("{other:?}"),
            });
            Some(pieces.collect())
        }
        _ => None,
    });
    words.collect::<Vec<_>>().join(" ")
}
