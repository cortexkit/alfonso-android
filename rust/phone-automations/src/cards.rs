//! The card of one automation: from its row, the tap on it and the names around it.

use std::{collections::HashMap, sync::Arc};

use phone_merge::{ComputerKey, Millis};

use crate::{
    answer::Template,
    automations::Automations,
    held::{Held, Off, State, plain_name},
    lane::Lane,
    rows::{AutomationKey, Card, ComputerName, Name, NamePart, Reaches, Standing, TheirWords},
    taps::offer,
    words::{Repetition, folded, note_repetition},
};

/// The cards that were made last. A card is made again only when something that stands on it is another one.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cards(HashMap<AutomationKey, Made>);

/// A card, with what it was made of.
#[derive(Clone, Debug)]
pub(crate) struct Made {
    row: Arc<Held>,
    from: From,
    pub card: Arc<Card>,
    /// Everything that a search looks through, folded.
    pub search: Arc<str>,
    pub order: Arc<Order>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct From {
    title: Option<TheirWords>,
    /// The name of the Fonso that it reaches.
    fonso: Option<Arc<str>>,
    installer_name: Option<Arc<str>>,
    computer: Option<Arc<ComputerName>>,
    says: Option<State>,
    tapped: Option<crate::rows::Tapped>,
    offer: crate::rows::Offer,
}

/// The place among the copies of a group. No run changes it, so no card moves because of one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Order {
    /// Those that run once come first, by their moment: that's how a person looks through reminders. A recurring one never
    /// stands by its next time.
    has_no_moment: bool,
    moment: Millis,
    pub name: String,
}

impl Automations {
    /// The template with this name, as this computer has it, or else as another one has it.
    pub(crate) fn template<'a>(&'a self, lane: &'a Lane, name: &str) -> Option<&'a Arc<Template>> {
        let all = std::iter::once(lane).chain(&self.lanes);
        let mut lists = all.filter_map(|lane| lane.templates.list.as_ref());
        lists.find_map(|list| list.get(name))
    }

    fn title_for(&self, lane: &Lane, row: &Held) -> Option<TheirWords> {
        let package = row.persona.as_ref().map(|persona| &persona.package);
        let name = row.template.as_ref().or(package)?;
        self.template(lane, name)?.title.clone()
    }

    pub(crate) fn name_of(&self, lane: &Lane, row: &Held) -> Name {
        name(row, self.title_for(lane, row).as_ref())
    }

    /// The card of a row, from the last time if nothing on it has changed.
    pub(crate) fn made(&mut self, key: &AutomationKey, row: &Arc<Held>) -> Option<Made> {
        let lane = self.lane(&key.computer)?;
        let from = self.card_from(lane, key, row);
        let is_same = |made: &&Made| Arc::ptr_eq(&made.row, row) && made.from == from;
        if let Some(made) = self.cards.0.get(key).filter(is_same) {
            return Some(made.clone());
        }
        self.work.count(|work| work.cards += 1);
        let made = Made::new(key, row, from);
        self.cards.0.insert(key.clone(), made.clone());
        Some(made)
    }

    fn card_from(&self, lane: &Lane, key: &AutomationKey, row: &Held) -> From {
        let tap = self.taps.get(key);
        From {
            title: self.title_for(lane, row),
            fonso: (row.fonso().and_then(|id| self.fonsos.get(id))).map(|one| one.name.clone()),
            installer_name: row
                .installer()
                .and_then(|id| self.fonsos.get(id))
                .filter(|one| !one.name.trim().is_empty())
                .map(|one| one.name.clone()),
            computer: (self.lanes.len() > 1).then(|| lane.name.clone()),
            says: tap.and_then(|tap| tap.says(row)),
            tapped: tap.and_then(|tap| tap.shown()),
            offer: offer(lane, row, tap),
        }
    }

    /// The held overview rows of one computer, in automation ID order regardless of the open page.
    pub fn restore_rows(
        &self,
        computer: &ComputerKey,
    ) -> Vec<(AutomationKey, Card, automation_review::Row)> {
        let Some((lane, list)) = self
            .lane(computer)
            .and_then(|lane| Some((lane, lane.list.as_ref()?)))
        else {
            return Vec::new();
        };
        list.rows
            .values()
            .filter_map(|row| {
                let restore = row.restore.as_ref()?;
                let key = AutomationKey {
                    computer: computer.clone(),
                    id: row.id.clone(),
                };
                let from = self.card_from(lane, &key, row);
                let card = Arc::unwrap_or_clone(Made::new(&key, row, from).card);
                Some((key, card, restore.clone()))
            })
            .collect()
    }

    pub(crate) fn card(&mut self, key: &AutomationKey, row: &Arc<Held>) -> Option<Arc<Card>> {
        self.made(key, row).map(|made| made.card)
    }

    /// Forgets the cards that aren't among these.
    pub(crate) fn keep_cards(&mut self, are_used: impl Fn(&AutomationKey) -> bool) {
        self.cards.0.retain(|key, _| are_used(key));
    }

    pub(crate) fn has_cards(&self) -> usize {
        self.cards.0.len()
    }
}

/// Whether what it does stands in the place of a name. One that is only asked for may have no title yet, and an id says
/// nothing.
fn is_called_by_purpose(row: &Held) -> bool {
    row.is_projected && row.state == State::Pending && row.title.is_none()
}

fn name(row: &Held, title: Option<&TheirWords>) -> Name {
    let words = if is_called_by_purpose(row) && row.purpose.is_some() {
        row.purpose.as_ref()
    } else if let Some(name) = &row.name {
        return name.clone();
    } else {
        title.or(row.title.as_ref())
    };
    let id = || TheirWords(row.id.clone());
    plain_name(words.cloned().unwrap_or_else(id))
}

pub(crate) fn words_of(row: &Held, name: &Name, on_card: bool) -> Arc<[TheirWords]> {
    let Some(note) = &row.reminder_note else {
        return row.words.clone();
    };
    let mut title = String::new();
    let only_text = name.parts.iter().all(|part| {
        if let NamePart::Text(words) = part {
            title.push_str(words.as_str());
            true
        } else {
            false
        }
    });
    // A name with a time in it isn't a copy of the note.
    let repetition = if only_text {
        note_repetition(&title, note.full.as_str())
    } else {
        Repetition::Different
    };
    match repetition {
        Repetition::Same => {}
        Repetition::Shortened if on_card => {}
        _ if on_card => return row.words.clone(),
        _ => {
            let mut words = row.words.to_vec();
            if let Some(slot) = note.slot {
                words[slot] = note.full.clone();
            } else {
                words.push(note.full.clone());
            }
            return words.into();
        }
    }
    if let Some(slot) = note.slot {
        let mut words = row.words.to_vec();
        words.remove(slot);
        words.into()
    } else {
        row.words.clone()
    }
}

impl Made {
    fn new(key: &AutomationKey, row: &Arc<Held>, from: From) -> Self {
        let name = name(row, from.title.as_ref());
        let state = from.says.as_ref().unwrap_or(&row.state);
        let is_serving = !matches!(state, State::Pending | State::Removed);
        let mut search = String::new();
        let mut add = |text: &str| {
            search.push_str(&folded(text));
            search.push('\n');
        };
        for part in name.parts.iter() {
            if let NamePart::Text(text) = part {
                add(text.as_str());
            }
        }
        let order = Order {
            has_no_moment: row.once.flatten().is_none(),
            moment: row.once.flatten().unwrap_or_default(),
            name: search.clone(),
        };
        let mut add = |text: &str| {
            search.push_str(&folded(text));
            search.push('\n');
        };
        (row.purpose.iter()).for_each(|does| add(does.as_str()));
        (from.fonso.iter()).for_each(|name| add(name));
        if let Reaches::Workspace {
            name: Some(name), ..
        } = &row.reaches
        {
            add(name.as_str());
        }
        add(&row.said);
        let standing = standing(row, from.says.as_ref());
        let words = words_of(row, &name, true);
        let card = Card {
            key: key.clone(),
            computer: from.computer.clone(),
            does: (row.purpose.clone()).filter(|_| !is_called_by_purpose(row)),
            name,
            icon: row.icon.clone(),
            words,
            reaches: row.reaches.clone(),
            installed_by: row.installer().cloned(),
            installer_name: from.installer_name.clone(),
            has_failed: matches!(
                standing,
                Standing::LastRunFailed | Standing::NeedsReconciling
            ),
            standing,
            version: row.version.filter(|_| is_serving),
            last_run: row.last_run.clone(),
            update: row.update.clone().filter(|_| is_serving),
            hold: row.hold.filter(|_| *state != State::Removed),
            offer: from.offer,
            tapped: from.tapped.clone(),
        };
        Self {
            row: row.clone(),
            from,
            card: Arc::new(card),
            search: search.into(),
            order: Arc::new(order),
        }
    }
}

/// How a row stands. `says` is what its computer has said about it beside the list.
fn standing(row: &Held, says: Option<&State>) -> Standing {
    let state = says.unwrap_or(&row.state);
    if *state == State::Removed {
        return Standing::Removed;
    }
    if row.persona.as_ref().is_some_and(|persona| persona.is_off) {
        let fonso = row.owner.as_ref().or(row.fonso());
        return Standing::TurnedOff {
            fonso: fonso.cloned(),
        };
    }
    // The reason in the row is that of an earlier time if the computer has just answered to a tap.
    let off = if says.is_some() {
        &Off::Other
    } else {
        &row.off
    };
    let has_failed =
        (row.last_run.as_ref()).is_some_and(|run| run.outcome == crate::rows::Outcome::Failed);
    match state {
        State::Disabled => match off {
            Off::Moved => Standing::WaitsAfterMove,
            Off::AfterMove { says } => Standing::AfterMove { says: says.clone() },
            Off::ByOwner => Standing::Paused {
                by: row.owner.clone(),
            },
            Off::Other | Off::Resume(_) => Standing::Paused { by: None },
        },
        State::Pending => match (row.decline, off) {
            (Some(why), _) => Standing::NotInstalled(why),
            _ if row.waits_for_key => Standing::WaitsForKey,
            // One that came with its Fonso also stands so after a no, when no card waits for anybody any more.
            (None, Off::AfterMove { says }) => Standing::AfterMove { says: says.clone() },
            (None, Off::Moved) => Standing::WaitsAfterMove,
            _ => Standing::WaitsForApproval,
        },
        _ if has_failed => Standing::LastRunFailed,
        State::Enabled if row.once.is_some() && row.last_run.is_none() => Standing::Waiting,
        State::Enabled => Standing::Running,
        State::NeedsReconciling => Standing::NeedsReconciling,
        State::Other(word) => Standing::Other { word: word.clone() },
        State::Removed => Standing::Removed,
    }
}

#[test]
fn a_reminder_keeps_the_long_note_only_on_its_sheet() {
    let note = format!("İpek'i öğlen\nara ve {}", "bunu unutma. ".repeat(20));
    let note = note.trim();
    let raw = serde_json::value::to_raw_value(&serde_json::json!({
        "flow_id": "remind-at_test",
        "state": "enabled",
        "template": "remind-at",
        "title": "İpek'i öğlen…",
        "params": {"note": note}
    }))
    .expect("a JSON row");
    let row = crate::held::read_row(&raw).ok().expect("a reminder");
    let title = name(&row, None);
    assert!(words_of(&row, &title, true).is_empty());
    let words = words_of(&row, &title, false);
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].as_str(), note);
}
