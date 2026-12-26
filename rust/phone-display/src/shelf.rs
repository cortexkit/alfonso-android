//! The views and templates: what the phone has of them, in its store and in memory.
//!
//! A pin names its view for good, and a digest its template. The only thing that changes is that a maker makes a card better
//! under the same pin, which raises its revision. The better one takes the old one's place once all of its templates are
//! here, so a lost connection takes no card away.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use alfonso_chat::notices::view_writer;
use alfonso_chat::tool_display::View;
use serde_json::Value;

use crate::events::{Action, Digest, KeptView, Pin, Stored};
use crate::limits::VIEWS;
use crate::reply::Said;
use crate::template::{Design, Document, Side};
use crate::turn::Turn;

/// What the store holds at the start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// All views in the store, the longest unused first.
    pub views: Vec<FoundView>,
    /// The digests of all templates in it.
    pub templates: Vec<Digest>,
}

/// A view in the store, without its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundView {
    /// Its pin.
    pub pin: Pin,
    /// How often its maker has made it better.
    pub revision: u64,
    /// The template of its row.
    pub row: Option<Digest>,
    /// The template of its page.
    pub page: Option<Digest>,
}

/// What is known of a view without its body.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Head {
    revision: u64,
    row: Option<Digest>,
    page: Option<Digest>,
}

impl Head {
    fn of(view: &View) -> Self {
        let digest = |digest: &Option<String>| digest.as_deref().map(Digest::from);
        Self {
            revision: view.template_revision,
            row: digest(&view.row),
            page: digest(&view.page),
        }
    }

    fn templates(&self) -> impl Iterator<Item = &Digest> {
        self.row.iter().chain(&self.page)
    }

    fn template(&self, side: Side) -> Option<&Digest> {
        match side {
            Side::Row => self.row.as_ref(),
            Side::Page => self.page.as_ref(),
        }
    }
}

#[derive(Debug)]
struct Known {
    head: Head,
    /// Its body, while an open chat needs it.
    view: Option<Arc<View>>,
    /// A better one, whose templates aren't all here yet.
    better: Option<(Head, Arc<View>)>,
    /// The higher, the later it was used.
    used: u64,
}

/// What draws the calls of a pin, on one side: a template's digest with the checked template. The digest is `None` if the maker
/// has no card, and the template is `None` if this version can't draw it.
#[derive(Clone, Debug)]
pub(crate) struct Card {
    pub digest: Option<Digest>,
    pub design: Option<Arc<Design>>,
}

/// What is missing until it's known whether a maker has drawn a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lacks {
    Nothing,
    /// The store has it.
    Reading,
    /// Nobody has said yet what the maker has.
    View,
    /// There is one, but this template of it isn't on the phone.
    Template(Digest),
}

#[derive(Debug, Default)]
pub(crate) struct Shelf {
    views: HashMap<Pin, Known>,
    /// The computers have said that these have no card. It's asked again when a chat is opened, so it isn't stored.
    without: HashSet<Pin>,
    /// The templates in the store.
    stored: HashSet<Digest>,
    /// The templates in memory.
    documents: HashMap<Digest, Arc<Document>>,
    /// The checked ones, for the views that they belong to.
    designs: HashMap<(Pin, Side), Card>,
    /// What the store is reading.
    reading: Option<(Vec<Pin>, Vec<Digest>)>,
    /// Something may lie in the store that nobody needs.
    is_untidy: bool,
    last_use: u64,
    /// How many templates were checked. For tests, which count the work.
    pub checked: u64,
}

impl Shelf {
    pub fn new(found: Found) -> Self {
        let mut shelf = Self {
            stored: found.templates.into_iter().collect(),
            is_untidy: true,
            ..Self::default()
        };
        for view in found.views {
            let used = shelf.next_use();
            let known = Known {
                head: Head {
                    revision: view.revision,
                    row: view.row,
                    page: view.page,
                },
                view: None,
                better: None,
                used,
            };
            shelf.views.insert(view.pin, known);
        }
        shelf
    }

    fn next_use(&mut self) -> u64 {
        self.last_use += 1;
        self.last_use
    }

    /// The revision that the phone has of a pin's view.
    pub fn revision(&self, pin: &Pin) -> Option<u64> {
        Some(self.views.get(pin)?.head.revision)
    }

    /// The body of a view, if an open chat needs it.
    pub fn view(&self, pin: &str) -> Option<&View> {
        self.views.get(pin)?.view.as_deref()
    }

    fn has(&self, digest: &Digest) -> bool {
        self.stored.contains(digest) || self.documents.contains_key(digest)
    }

    /// What draws a pin's calls. `None` as long as that isn't known, or isn't in memory.
    pub fn card(&mut self, pin: &Pin, side: Side) -> Option<Card> {
        if self.without.contains(pin) {
            return Some(Card {
                digest: None,
                design: None,
            });
        }
        let known = self.views.get(pin)?;
        let Some(digest) = known.head.template(side) else {
            return Some(Card {
                digest: None,
                design: None,
            });
        };
        let place = (pin.clone(), side);
        if let Some(card) = self.designs.get(&place)
            && card.digest.as_ref() == Some(digest)
        {
            return Some(card.clone());
        }
        let (view, document) = (known.view.as_ref()?, self.documents.get(digest)?);
        self.checked += 1;
        let is_notice = view_writer(pin).is_some();
        let card = Card {
            digest: Some(digest.clone()),
            design: Design::new(view, is_notice, side, document).map(Arc::new),
        };
        self.designs.insert(place, card.clone());
        Some(card)
    }

    /// Takes in what a computer has said about a pin.
    pub fn said(&mut self, pin: &Pin, said: Said, turn: &mut Turn) {
        let view = match said {
            Said::View(view) => Arc::new(*view),
            Said::None => {
                self.without.insert(pin.clone());
                self.forget(pin, turn);
                return;
            }
            Said::Nothing => return,
        };
        let head = Head::of(&view);
        let used = self.next_use();
        let Some(known) = self.views.get_mut(pin) else {
            self.without.remove(pin);
            let known = Known {
                head,
                view: Some(view),
                better: None,
                used,
            };
            turn.act(Action::KeepView(kept(pin, &known)));
            self.views.insert(pin.clone(), known);
            return;
        };
        let held = known.better.as_ref().map_or(&known.head, |(head, _)| head);
        // Answers can come in another order than the questions.
        if head.revision > held.revision {
            known.better = Some((head, view));
        }
    }

    /// A template has come. It's written into the store, whether or not this version can draw it: then it isn't asked for
    /// again.
    pub fn came(&mut self, digest: &Digest, document: Document, turn: &mut Turn) {
        if self.stored.insert(digest.clone()) {
            let bytes = document.bytes.clone();
            turn.act(Action::KeepTemplate(digest.clone(), bytes));
        }
        self.documents.insert(digest.clone(), document.into());
        // The view that named it can have changed since.
        self.is_untidy = true;
    }

    /// Puts better views in the place of the old ones, where all of their templates are here.
    pub fn put_better(&mut self, turn: &mut Turn) {
        let ready: Vec<Pin> = (self.views.iter())
            .filter(|(_, known)| {
                let better = known.better.as_ref();
                // An old one that draws nothing isn't worth waiting for.
                let is_empty = known.head.templates().next().is_none();
                better.is_some_and(|(head, _)| {
                    is_empty || head.templates().all(|digest| self.has(digest))
                })
            })
            .map(|(pin, _)| pin.clone())
            .collect();
        for pin in ready {
            let Some(known) = self.views.get_mut(&pin) else {
                continue;
            };
            if let Some((head, view)) = known.better.take() {
                known.head = head;
                known.view = Some(view);
                turn.act(Action::KeepView(kept(&pin, known)));
                self.is_untidy = true;
            }
        }
    }

    /// The templates that these pins need and the phone doesn't have, those of the rows first.
    pub fn missing(&self, pins: &[Pin]) -> Vec<Digest> {
        let heads = || {
            let known = pins.iter().filter_map(|pin| self.views.get(pin));
            known.flat_map(|known| {
                let better = known.better.as_ref().map(|(head, _)| head);
                better.into_iter().chain([&known.head])
            })
        };
        let rows = heads().filter_map(|head| head.row.as_ref());
        let pages = heads().filter_map(|head| head.page.as_ref());
        let mut named = HashSet::new();
        let all = rows.chain(pages);
        all.filter(|digest| !self.has(digest) && named.insert(Arc::clone(digest)))
            .cloned()
            .collect()
    }

    /// What of a pin's card lies in the store and isn't in memory.
    fn unread(&self, pin: &Pin, side: Side) -> (bool, Option<&Digest>) {
        let Some(known) = self.views.get(pin) else {
            return (false, None);
        };
        let Some(digest) = known.head.template(side) else {
            // The view alone says how calls are worded.
            return (known.view.is_none(), None);
        };
        let checked = self.designs.get(&(pin.clone(), side));
        if checked.is_some_and(|card| card.digest.as_ref() == Some(digest)) {
            return (known.view.is_none(), None);
        }
        let is_there = self.stored.contains(digest) && !self.documents.contains_key(digest);
        (known.view.is_none(), is_there.then_some(digest))
    }

    /// Whether something of this card is still to be read from the store.
    pub fn is_unread(&self, pin: &Pin, side: Side) -> bool {
        let (view, template) = self.unread(pin, side);
        view || template.is_some()
    }

    /// What decides whether this pin's maker has drawn a page, and isn't in memory.
    pub fn lacks_of_a_page(&self, pin: &Pin) -> Lacks {
        if self.without.contains(pin) {
            return Lacks::Nothing;
        }
        let Some(known) = self.views.get(pin) else {
            return Lacks::View;
        };
        if self.is_unread(pin, Side::Page) {
            return Lacks::Reading;
        }
        match &known.head.page {
            Some(digest) if !self.has(digest) => Lacks::Template(digest.clone()),
            _ => Lacks::Nothing,
        }
    }

    /// Reads what these need from the store. One reading waits for the other.
    pub fn read(&mut self, needed: &[(Pin, Side)], turn: &mut Turn) {
        if self.reading.is_some() {
            return;
        }
        let (mut views, mut templates) = (Vec::new(), Vec::new());
        for (pin, side) in needed {
            let (view, template) = self.unread(pin, *side);
            if view && !views.contains(pin) {
                views.push(pin.clone());
            }
            if let Some(template) = template.filter(|digest| !templates.contains(*digest)) {
                templates.push(template.clone());
            }
        }
        if views.is_empty() && templates.is_empty() {
            return;
        }
        for pin in &views {
            let used = self.next_use();
            if let Some(known) = self.views.get_mut(pin) {
                known.used = used;
            }
        }
        self.reading = Some((views.clone(), templates.clone()));
        turn.act(Action::Read { views, templates });
    }

    /// The store has read something. Gives the pins whose views it doesn't have after all: nobody knows them any more.
    pub fn was_read(&mut self, mut stored: Stored) -> Vec<Pin> {
        let Some((pins, digests)) = self.reading.take() else {
            return Vec::new();
        };
        let mut lost = Vec::new();
        for pin in pins {
            let place = stored.views.iter().position(|(its, _)| *its == pin);
            let body = place.map(|place| stored.views.swap_remove(place).1);
            let view = body.and_then(|body| serde_json::from_slice::<View>(&body).ok());
            let Some(known) = self.views.get_mut(&pin) else {
                continue;
            };
            match view.filter(|view| Head::of(view) == known.head) {
                Some(view) => known.view = Some(view.into()),
                // Something better may have come in the meantime, and brings its own body.
                None if known.view.is_none() => {
                    self.views.remove(&pin);
                    self.is_untidy = true;
                    lost.push(pin);
                }
                None => {}
            }
        }
        for digest in digests {
            let mut templates = stored.templates.iter();
            let bytes = templates.find(|(its, _)| *its == digest);
            // What lies in the store may have been damaged there, so it's looked at like something that has just come.
            match bytes.and_then(|(_, bytes)| Document::read(bytes, &digest)) {
                Some(document) => {
                    self.documents.insert(digest, document.into());
                }
                None => {
                    self.stored.remove(&digest);
                }
            }
        }
        lost
    }

    /// How many bytes the templates in memory have.
    pub fn bytes(&self) -> usize {
        let documents = self.documents.values();
        documents.map(|document| document.bytes.len()).sum()
    }

    /// Lets go of what is in memory for other cards than these. What isn't in the store stays, because it can't be read again.
    pub fn let_go(&mut self, needed: &HashSet<(Pin, Side)>) {
        let is_needed = |pin: &Pin, side: Side| needed.contains(&(pin.clone(), side));
        self.designs.retain(|(pin, side), _| is_needed(pin, *side));
        let mut digests = HashSet::new();
        for (pin, known) in &mut self.views {
            let sides = [Side::Row, Side::Page].map(|side| (side, is_needed(pin, side)));
            if sides.iter().all(|(_, is_needed)| !is_needed) {
                known.view = None;
            }
            for (side, is_needed) in sides {
                if let Some(digest) = known.head.template(side).filter(|_| is_needed) {
                    digests.insert(digest.clone());
                }
            }
        }
        let stored = &self.stored;
        (self.documents).retain(|digest, _| digests.contains(digest) || !stored.contains(digest));
    }

    /// Deletes what the store has too much of: the longest unused views that no open chat needs, and templates that no view
    /// names.
    pub fn tidy(&mut self, open: &HashSet<Pin>, turn: &mut Turn) {
        if !std::mem::take(&mut self.is_untidy) && self.views.len() <= VIEWS {
            return;
        }
        let mut unused: Vec<(u64, Pin)> = (self.views.iter())
            .filter(|(pin, _)| !open.contains(*pin))
            .map(|(pin, known)| (known.used, pin.clone()))
            .collect();
        unused.sort_unstable();
        let too_many = self.views.len().saturating_sub(VIEWS);
        let views: Vec<Pin> = (unused.into_iter())
            .map(|(_, pin)| pin)
            .take(too_many)
            .collect();
        for pin in &views {
            self.views.remove(pin);
        }
        let named: HashSet<&Digest> = (self.views.values())
            .flat_map(|known| {
                let better = known.better.as_ref();
                let better = better.into_iter().flat_map(|(head, _)| head.templates());
                known.head.templates().chain(better)
            })
            .collect();
        let mut templates: Vec<Digest> = (self.stored.iter())
            .filter(|digest| !named.contains(*digest))
            .cloned()
            .collect();
        templates.sort_unstable();
        for digest in &templates {
            self.stored.remove(digest);
            self.documents.remove(digest);
        }
        if !views.is_empty() || !templates.is_empty() {
            turn.act(Action::Delete { views, templates });
        }
    }

    fn forget(&mut self, pin: &Pin, turn: &mut Turn) {
        if self.views.remove(pin).is_some() {
            self.is_untidy = true;
            turn.act(Action::Delete {
                views: vec![pin.clone()],
                templates: Vec::new(),
            });
        }
    }

    /// Whether a computer may be asked anew about pins without a card.
    pub fn ask_anew(&mut self, pins: &[Pin]) {
        for pin in pins {
            self.without.remove(pin);
        }
    }
}

fn kept(pin: &Pin, known: &Known) -> KeptView {
    let body = known.view.as_deref().map(serde_json::to_vec);
    KeptView {
        pin: pin.clone(),
        revision: known.head.revision,
        row: known.head.row.clone(),
        page: known.head.page.clone(),
        // A view has only names that are texts, so it can always be written. An empty body would be asked for again.
        body: body.and_then(Result::ok).unwrap_or_default(),
    }
}

/// How the calls of a tool are worded in one line, as its maker says it.
pub(crate) fn summary(view: &View) -> Option<&Value> {
    view.summary.as_deref()
}
