//! What a page remembers for its cards: which chat was opened for them, and what its calls near the screen were when they were last
//! told.

use std::collections::{HashMap, HashSet};

use alfonso_chat::list::shared::{Held, View};
use alfonso_chat::transcript::Key as ChatKey;
use phone_display::{ChatId, Event, Opening, Pin, Want};

use super::facts::{self, Known};
use super::key_of;
use crate::events::ComputerId;
use crate::rows::{Key, List, entry_in};

/// What a page draws just now, as far as the cards have to know it.
pub(crate) struct Seen<'a> {
    /// Whose page.
    pub page: &'a str,
    pub chat: &'a ChatKey,
    pub view: View,
    pub computer: Option<ComputerId>,
    /// The chat shows what stands below the line of a call.
    pub previews: bool,
    /// The person has said what is on the screen, and whether that's the end.
    pub is_at_end: Option<bool>,
    /// The row at which the page opens, when that isn't its end.
    pub opens: Option<&'a Key>,
}

/// The chat as it was opened for the cards.
#[derive(Debug)]
struct Told {
    id: ChatId,
    chat: ChatKey,
    view: View,
    computer: Option<ComputerId>,
    previews: bool,
    /// Some of its calls were on the screen.
    has_some: bool,
}

/// A call as it was told, and the version of its entry then.
#[derive(Debug)]
struct Call {
    rev: u64,
    below: u8,
    known: Option<Known>,
}

#[derive(Debug, Default)]
pub(crate) struct Near {
    told: Option<Told>,
    /// Nothing of the page is given out before the cards of its first rows are here, or it takes too long.
    waits: bool,
    /// The number of the last change in the list that was looked at.
    changes: u64,
    calls: HashMap<Key, Call>,
    /// An entry of a call has changed. That can be without a change of its row: a record says more to the maker's card than to the plain
    /// row.
    is_due: bool,
    /// The page was opened once more.
    is_anew: bool,
}

impl Near {
    pub fn waits(&self) -> bool {
        self.waits
    }

    /// The chat that this page has opened for the cards.
    pub fn chat(&self) -> Option<&ChatId> {
        self.told.as_ref().map(|told| &told.id)
    }

    pub fn is_ready(&mut self) {
        self.waits = false;
    }

    /// The page is opened anew, and the makers are asked once more whether they have made a card better.
    pub fn begins_anew(&mut self) {
        *self = Self {
            told: self.told.take(),
            is_anew: true,
            ..Self::default()
        };
    }

    /// Nobody shows the page any more. Gives the chat that has to be closed.
    pub fn closes(&mut self) -> Option<ChatId> {
        std::mem::take(self).told.map(|told| told.id)
    }

    /// Notes whether one of the calls has changed. A word more in a reply is one look at its entry.
    pub fn looks_at(&mut self, held: &Held) {
        let changes = held.changes();
        if self.changes == changes {
            return;
        }
        match held.changed_since(self.changes) {
            Some(names) => {
                let mut changed = names.iter().filter_map(|id| held.entry(id));
                self.is_due |= changed.any(|entry| facts::can_have_one(entry.kind));
            }
            None => {
                // It's another list, or too much has happened. The versions of its entries say nothing then.
                self.calls.clear();
                self.is_due = true;
            }
        }
        self.changes = changes;
    }

    /// What the cards have to hear about this page now.
    pub fn tells(&mut self, seen: Seen, held: &Held, list: &mut List) -> Vec<Event> {
        let mut events = Vec::new();
        let is_other = self.told.as_ref().is_none_or(|told| {
            // The whole list after only the messages: its calls appear now, like those of a chat that is opened. But a row that the person
            // looks at keeps its height.
            told.chat != *seen.chat || told.view != seen.view && !told.has_some
        });
        if is_other || self.is_anew {
            if list.last_key().is_none() {
                // There's nothing to draw yet.
                let gone = self.told.take_if(|told| told.chat != *seen.chat);
                self.waits &= gone.is_none();
                events.extend(gone.map(|told| Event::Closed(told.id)));
                return events;
            }
            let (harness, session) = seen.chat;
            let id = ChatId(format!("{} {harness} {session}", seen.page).as_str().into());
            let before = self.told.take().filter(|told| told.id != id);
            events.extend(before.map(|told| Event::Closed(told.id)));
            events.push(Event::Opened(Opening {
                chat: id.clone(),
                computer: seen.computer.map(key_of),
                pins: pins(held, seen.view),
                previews: seen.previews,
            }));
            self.told = Some(Told {
                id,
                chat: seen.chat.clone(),
                view: seen.view,
                computer: seen.computer,
                previews: seen.previews,
                has_some: false,
            });
            self.is_anew = false;
            self.waits = true;
            self.is_due = true;
        }
        let Some(told) = &mut self.told else {
            return events;
        };
        told.view = seen.view;
        if told.computer != seen.computer {
            told.computer = seen.computer;
            // While nobody knows where the chat is, the last computer still counts. It doesn't answer anyway.
            events.extend(
                seen.computer
                    .map(|computer| Event::Moved(told.id.clone(), key_of(computer))),
            );
        }
        if told.previews != seen.previews {
            told.previews = seen.previews;
            events.push(Event::Previews(told.id.clone(), seen.previews));
        }
        if std::mem::take(&mut self.is_due) | list.is_new_to_cards {
            let wants = wants(&mut self.calls, &seen, held, list);
            told.has_some = wants.iter().any(|want| want.on_screen);
            events.push(Event::Rows(told.id.clone(), wants));
        }
        events
    }

    /// What the person sees is something else now.
    pub fn moves(&mut self) {
        self.is_due = true;
    }
}

/// The versions of all cards that a chat has, those of the newest calls first.
fn pins(held: &Held, view: View) -> Vec<Pin> {
    let mut named = HashSet::new();
    let runs = held.runs(view);
    let entries = runs.iter().rev().flat_map(|run| run.entries.iter().rev());
    let pins = entries.filter_map(|entry| facts::pin_of(entry));
    pins.filter(|pin| named.insert(pin.clone())).collect()
}

fn wants(calls: &mut HashMap<Key, Call>, seen: &Seen, held: &Held, list: &mut List) -> Vec<Want> {
    let mut before = std::mem::take(calls);
    let mut wants = Vec::new();
    for near in list.near(seen.is_at_end, seen.opens) {
        let Some(entry) = held.entry(entry_in(&near.key)) else {
            continue;
        };
        let its = before.remove(&near.key);
        let its = its.filter(|its| (its.rev, its.below) == (entry.rev, near.below));
        let its = its.unwrap_or_else(|| Call {
            rev: entry.rev,
            below: near.below,
            known: facts::of(entry, near.below),
        });
        match &its.known {
            Some(known) => wants.push(Want {
                name: near.key.clone(),
                pin: known.pin.clone(),
                call: known.call.clone(),
                on_screen: near.on_screen,
            }),
            // Its record went. A message without one is drawn as before.
            None => list.set_card(&near.key, None),
        }
        calls.insert(near.key, its);
    }
    wants
}
