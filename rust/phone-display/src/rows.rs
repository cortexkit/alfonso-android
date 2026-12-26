//! The rows near the screen and the open page of one chat: which card each of them has, and when it's made anew.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use phone_merge::Millis;
use serde_json::Value;

use crate::card::{Form, Page, PageCard, Row, RowCard};
use crate::events::{Action, CallName, ChatId, Pin, Want};
use crate::facts::{Call, Needs, PageCall, Rest, Seen};
use crate::limits::AROUND;
use crate::page;
use crate::row::{fit, plain_form, row};
use crate::shelf::{Card, Shelf};
use crate::template::{Design, Side};
use crate::tool::{self, Drawn};
use crate::turn::Turn;

/// How many cards may still be made in this turn for calls that aren't on the screen, and how many were made since the start.
#[derive(Debug)]
pub(crate) struct Portion {
    pub left: usize,
    pub made: u64,
}

/// A row that has been told to the screen.
#[derive(Debug)]
struct Said {
    row: Row,
    /// With what its card is made. It stays for as long as the row is on the screen.
    design: Option<Arc<Design>>,
}

#[derive(Debug)]
struct Held {
    pin: Option<Pin>,
    call: Arc<Call>,
    on_screen: bool,
    /// What was recorded at the call's beginning. The computer takes it away once there's a record.
    start: Option<Arc<Value>>,
    said: Option<Said>,
    /// The template that was looked at last. `None` if none was known then.
    looked_at: Option<Option<Arc<str>>>,
    has_changed: bool,
}

#[derive(Debug, Default)]
pub(crate) struct Rows {
    rows: HashMap<CallName, Held>,
    /// The names, those on the screen first, and then the nearest ones.
    order: Vec<CallName>,
}

impl Rows {
    /// Takes the rows on the screen and those near it. All others are forgotten: when one comes back, it's made anew.
    pub fn take(&mut self, wants: Vec<Want>) {
        let first = wants.iter().position(|want| want.on_screen);
        let last = wants.iter().rposition(|want| want.on_screen);
        // A chat opens at its end.
        let end = wants.len();
        let (first, last) = first.zip(last).unwrap_or((end, end.saturating_sub(1)));
        let away = |place: usize| {
            if place < first {
                first - place
            } else {
                place.saturating_sub(last)
            }
        };
        let mut near: Vec<(usize, Want)> = (wants.into_iter().enumerate())
            .map(|(place, want)| (away(place), want))
            .filter(|(away, want)| *away <= AROUND || want.on_screen)
            .collect();
        near.sort_by_key(|(away, want)| (!want.on_screen, *away));

        let mut before = std::mem::take(&mut self.rows);
        self.order.clear();
        for (_, want) in near {
            if self.rows.contains_key(&want.name) {
                continue;
            }
            self.order.push(want.name.clone());
            let start = want.call.start.clone();
            let held = match before.remove(&want.name) {
                Some(mut held) => {
                    held.has_changed |= held.pin != want.pin
                        || !Arc::ptr_eq(&held.call, &want.call) && held.call != want.call;
                    held.pin = want.pin;
                    held.call = want.call;
                    held.on_screen = want.on_screen;
                    held.start = start.or(held.start);
                    held
                }
                None => Held {
                    pin: want.pin,
                    call: want.call,
                    on_screen: want.on_screen,
                    start,
                    said: None,
                    looked_at: None,
                    has_changed: true,
                },
            };
            self.rows.insert(want.name, held);
        }
    }

    /// All rows are made anew, with any height.
    pub fn begin_anew(&mut self) {
        for held in self.rows.values_mut() {
            held.has_changed = true;
            held.looked_at = None;
            held.said = None;
        }
    }

    /// The pins of the rows.
    pub fn pins(&self) -> impl Iterator<Item = &Pin> {
        let rows = self.order.iter().filter_map(|name| self.rows.get(name));
        rows.filter_map(|held| held.pin.as_ref())
    }

    /// Makes what has to be made, and tells what is different from before.
    pub fn make(
        &mut self,
        chat: &ChatId,
        previews: bool,
        shelf: &mut Shelf,
        portion: &mut Portion,
        turn: &mut Turn,
    ) {
        for name in &self.order {
            let Some(held) = self.rows.get_mut(name) else {
                continue;
            };
            if let Some(row) = held.make(previews, shelf, portion, turn) {
                turn.act(Action::Show {
                    chat: chat.clone(),
                    call: name.clone(),
                    row,
                });
            }
        }
    }
}

impl Held {
    fn make(
        &mut self,
        previews: bool,
        shelf: &mut Shelf,
        portion: &mut Portion,
        turn: &mut Turn,
    ) -> Option<Row> {
        let card = self.pin.as_ref().and_then(|pin| shelf.card(pin, Side::Row));
        let is_other = card
            .as_ref()
            .is_some_and(|card| self.looked_at.as_ref() != Some(&card.digest));
        // The person looks at it. So its height stays, and a card doesn't become another one.
        let held = self.said.as_ref().filter(|_| self.on_screen);
        let its = held.and_then(|said| said.design.clone());
        if !self.has_changed && (!is_other || its.is_some()) {
            return None;
        }
        let last = || self.said.as_ref().and_then(|said| said.design.clone());
        let design = its.or_else(|| match &card {
            Some(card) => card.design.clone(),
            // It isn't in memory just now.
            None => last(),
        });
        if design.is_some() && !self.on_screen {
            if portion.left == 0 {
                turn.wake_at(turn.now.steady);
                return None;
            }
            portion.left -= 1;
        }

        let made = design.as_ref().and_then(|design| {
            portion.made += 1;
            let seen = Seen::of_row(&self.call, self.start.as_deref())?;
            row(&design.tree(seen)?, &self.call, previews)
        });
        let form = held.map(|said| said.row.form);
        let row = in_form(made, form, &self.call);
        if held.is_none_or(|said| said.design.is_none()) {
            self.looked_at = card.map(|card| card.digest);
        }
        self.has_changed = false;
        let is_new = self.said.as_ref().is_none_or(|said| said.row != row);
        let before = self.said.take().and_then(|said| said.design);
        self.said = Some(Said {
            row: row.clone(),
            // A plain row can still get its card. One that had a card keeps the template, also when it says nothing useful for
            // a moment.
            design: match form {
                Some(_) => before.or(design.filter(|_| row.card.is_some())),
                None => design.filter(|_| row.card.is_some()),
            },
        });
        is_new.then_some(row)
    }
}

/// The row with this card, or the plain one. `held` is the height that it has already.
fn in_form(made: Option<(RowCard, Form)>, held: Option<Form>, call: &Call) -> Row {
    let Some(held) = held else {
        return match made {
            Some((card, form)) => Row {
                form,
                card: Some(card.into()),
            },
            None => Row {
                form: plain_form(call),
                card: None,
            },
        };
    };
    let card = made.and_then(|(card, form)| fit(card, form, held, call));
    Row {
        form: held,
        card: card.map(Arc::new),
    }
}

/// Whose page stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    Maker,
    /// The one that all our apps have for this tool.
    Tool,
    Plain,
}

/// The page of a call that is open.
#[derive(Debug)]
pub(crate) struct OpenPage {
    call: Box<PageCall>,
    /// With what it's made. It stays for as long as the page shows this call.
    design: Option<Arc<Design>>,
    looked_at: Option<Option<Arc<str>>>,
    /// What the caller knows that the page reads.
    needs: Needs,
    /// The maker's page is empty, and the caller has just been told what it reads. Until its next word nobody knows whether anything of
    /// that comes.
    has_asked: bool,
    said: Option<Page>,
    /// What names meant in the last card, so a change of context never reuses old links.
    word_context: Option<crate::WordContext>,
    /// What stands there, once something does.
    stands: Option<Stands>,
    /// When this page was made, nobody knew yet whether the maker has drawn one.
    maker_comes: bool,
    has_changed: bool,
    /// So long the page waits for what the store has of it.
    until: Millis,
}

impl OpenPage {
    /// `before` is the page that was open until now. The same call can get its pin late, and then what stands there still counts.
    pub fn new(call: Box<PageCall>, until: Millis, before: Option<&Self>) -> Self {
        let before = before.filter(|before| before.call.name == call.name);
        Self {
            stands: before.and_then(|before| before.stands),
            maker_comes: false,
            call,
            design: None,
            looked_at: None,
            needs: Needs::default(),
            has_asked: false,
            said: None,
            word_context: None,
            has_changed: true,
            until,
        }
    }

    /// Whether it's the page of this call.
    pub fn is_of(&self, call: &PageCall) -> bool {
        self.call.name == call.name && self.call.pin == call.pin
    }

    pub fn pin(&self) -> Option<&Pin> {
        self.call.pin.as_ref()
    }

    pub fn take(&mut self, call: Box<PageCall>) {
        // It can be the same call once more. That says that nothing comes, and then there will be no page of the maker.
        let is_answered = std::mem::take(&mut self.has_asked);
        if self.call != call || is_answered {
            self.call = call;
            self.has_changed = true;
        }
    }

    /// `maker_comes` says that it will be known soon whether the maker has drawn a page.
    pub fn make(
        &mut self,
        chat: &ChatId,
        maker_comes: bool,
        shelf: &mut Shelf,
        portion: &mut Portion,
        turn: &mut Turn,
    ) {
        // Where a page can be made here, it's worth waiting for the maker's, and once something stands, it keeps its kind: the person
        // reads it, and it would jump. For all other tools the plain page gives way to the maker's as soon as that is here.
        let is_ours = tool::is_drawn_here(&self.call);
        let can_be_the_makers = !is_ours || matches!(self.stands, None | Some(Stands::Maker));
        let maker_comes = maker_comes && is_ours && can_be_the_makers;
        let pin = self.pin().filter(|_| can_be_the_makers).cloned();
        let is_unread = pin
            .as_ref()
            .is_some_and(|pin| shelf.is_unread(pin, Side::Page));
        if self.said.is_none() && is_unread && !turn.has_come(self.until) {
            return;
        }
        let card = pin.and_then(|pin| shelf.card(&pin, Side::Page));
        let is_other = |card: &Card| self.looked_at.as_ref() != Some(&card.digest);
        let is_other = card.as_ref().is_some_and(is_other);
        let has_heard = self.maker_comes != maker_comes;
        if !self.has_changed && !has_heard && (!is_other || self.design.is_some()) {
            return;
        }
        self.maker_comes = maker_comes;
        let design = (self.design.clone()).or_else(|| card.as_ref()?.design.clone());
        // Also when nothing comes of the template yet: it may only say what is asked for now.
        let needs = design.as_ref().map(|design| &design.needs);
        let needs = needs.filter(|needs| **needs != self.needs);
        let has_asked = needs.is_some();
        // A maker's page of which nothing can be drawn yet can still come: with what it reads, or with an answer about that.
        let can_still_come = design.is_some() && (has_asked || self.call.rest == Rest::Comes);
        if let Some(needs) = needs {
            self.needs = needs.clone();
            turn.act(Action::PageNeeds {
                chat: chat.clone(),
                needs: needs.clone(),
            });
        }
        let page = design.as_ref().and_then(|design| {
            portion.made += 1;
            let seen = Seen::of_page(&self.call, &design.needs.reads, turn.now.real)?;
            Some(page::page(
                &design.tree(seen)?,
                &self.call,
                self.previous_card(),
            ))
        });
        let page = page.unwrap_or(Page::Plain);
        if self.design.is_none() {
            self.looked_at = card.map(|card| card.digest);
            self.design = design.filter(|_| page != Page::Plain);
        }
        self.has_changed = false;
        if page != Page::Plain {
            self.say(chat, Some(Stands::Maker), page, BTreeMap::new(), turn);
        } else if is_ours && self.stands != Some(Stands::Maker) {
            self.has_asked = has_asked;
            self.draw(chat, maker_comes || can_still_come, portion, turn);
        } else {
            self.say(chat, self.stands, page, BTreeMap::new(), turn);
        }
    }

    /// The page of a tool whose maker has drawn none.
    fn draw(&mut self, chat: &ChatId, maker_comes: bool, portion: &mut Portion, turn: &mut Turn) {
        let Some(tool) = self.call.tool.as_deref() else {
            return;
        };
        if self.stands == Some(Stands::Plain) {
            return self.say(chat, self.stands, Page::Plain, BTreeMap::new(), turn);
        }
        portion.made += 1;
        let drawn = tool::page(
            &self.call,
            tool,
            maker_comes,
            turn.now.real,
            self.previous_card(),
        );
        let stands = self.stands == Some(Stands::Tool);
        let (stands, page, names) = match drawn {
            Drawn::Page(card, names) => (Some(Stands::Tool), Page::Card(card.into()), names),
            // The plain page shows the same and more. But one that stands stays a page of its tool, whatever has become of the call.
            Drawn::Fields(card, names) if stands => {
                (Some(Stands::Tool), Page::Card(card.into()), names)
            }
            Drawn::Comes | Drawn::Nothing if stands => return,
            Drawn::Comes => (None, Page::Comes, BTreeMap::new()),
            Drawn::Fields(..) | Drawn::Nothing => {
                (Some(Stands::Plain), Page::Plain, BTreeMap::new())
            }
        };
        self.say(chat, stands, page, names, turn);
    }

    fn previous_card(&self) -> Option<&PageCard> {
        match self.said.as_ref()? {
            Page::Card(card) if self.word_context == self.call.words => Some(card),
            _ => None,
        }
    }

    fn say(
        &mut self,
        chat: &ChatId,
        stands: Option<Stands>,
        page: Page,
        names: BTreeMap<String, String>,
        turn: &mut Turn,
    ) {
        self.stands = stands;
        if matches!(page, Page::Card(_)) {
            self.word_context.clone_from(&self.call.words);
        }
        if self.said.as_ref() != Some(&page) {
            self.said = Some(page.clone());
            turn.act(Action::ShowPage {
                chat: chat.clone(),
                page,
                names,
            });
        }
    }
}
