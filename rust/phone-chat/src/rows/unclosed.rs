//! The words of a text that is still being written, as they are written.
//!
//! The shared rules cut such a text where the reader has got to, and close every bold word and every piece of code that is open there:
//! `**two wo` comes as `**two wo**`. The next word would then stand in the place of these marks, and the whole text would have to be made
//! anew for each word. `phone-words` draws open marks by itself, so here the added ones are taken off.
//!
//! They also cut the blanks behind the last word. But a sign behind a word can decide what the word is: a piece of code has only ended
//! when something else than another `` ` `` follows, and a line of a table when the next one begins. So the blanks come back as well.

use std::collections::HashMap;
use std::sync::Arc;

use alfonso_chat::list::shared::{Entry as Listed, Held, State};
use alfonso_chat::rows::items::{Entry, Item};
use alfonso_chat::rows::steps::{Parts, Row as SharedRow, View, What};

use super::{Key, PeerThread};

/// What the rows are made from: the parts of the shared rules, and the entries of the chat, which have the words without a cut.
#[derive(Clone, Copy)]
pub(crate) struct Sources<'a> {
    pub parts: &'a Parts,
    pub held: Option<&'a Held>,
    pub view: &'a View,
}

impl Sources<'_> {
    fn is_open(&self, key: &str) -> bool {
        self.parts.get(key).is_some_and(|part| part.open)
    }

    fn text(&self, key: &str) -> Option<&str> {
        self.entry_of_part(key)?.text()
    }

    fn entry_of_part(&self, key: &str) -> Option<&Listed> {
        self.held?.entry(self.parts.get(key)?.entry.as_deref()?)
    }

    fn first_entry(&self, row: &SharedRow) -> Option<&Listed> {
        self.held?
            .entry(self.view.first_entry(self.parts, &row.key)?)
    }

    pub fn moment_source(&self, row: &SharedRow) -> Option<&str> {
        // The app can add a note beside an entry; the note didn't happen at the entry's time.
        if matches!(&row.what, What::Item(item) if matches!(&**item, Item::Line(_))) {
            return None;
        }
        self.view.first_entry(self.parts, &row.key)
    }

    pub fn moment(&self, source: Option<&str>) -> Option<crate::events::Millis> {
        self.held?.entry(source?)?.at_ms
    }

    pub fn unanswered(&self, source: Option<&str>) -> bool {
        let entry = source.and_then(|source| self.held?.entry(source));
        entry.is_some_and(|entry| entry.state == State::Unanswered)
    }

    /// Whether the list has only the beginning of a message that the person has sent.
    pub fn is_cut(&self, row: &SharedRow) -> bool {
        if !matches!(&row.what, What::Item(item) if matches!(&**item, Item::User(_))) {
            return false;
        }
        self.first_entry(row).is_some_and(is_cut)
    }

    /// The id of an undelivered message of which the list has only the beginning.
    pub fn cut_and_undelivered(&self, row: &SharedRow) -> Option<String> {
        if !matches!(&row.what, What::Item(item) if matches!(&**item, Item::User(_))) {
            return None;
        }
        let entry = self.first_entry(row)?;
        crate::rest::is_wanted(entry).then(|| entry.id.clone())
    }

    /// The recorded destination of a sent card. A reply can have no recipient in its input, and a name is not an id.
    pub fn sent_peer(&self, row: &SharedRow) -> Option<PeerThread> {
        if !matches!(&row.what, What::Item(item) if matches!(&**item, Item::Message(_))) {
            return None;
        }
        let entry = self.first_entry(row)?;
        if entry.state == State::Failed || entry.content.get("tool")?.as_str()? != "peer_send" {
            return None;
        }
        peer_record(entry.content.get("record")?)
    }

    /// The question of this card. The card names it only when a tap opens it, and that isn't known before its record was read.
    pub fn question(&self, row: &SharedRow) -> Option<String> {
        if !matches!(&row.what, What::Item(item) if matches!(&**item, Item::Ask(_))) {
            return None;
        }
        let content = &self.first_entry(row)?.content;
        let recorded = content.get("record").and_then(|its| its.get("askId"));
        let named = [recorded, content.get("ask")].into_iter().flatten();
        let mut named = named.filter_map(|id| id.as_str().filter(|id| !id.is_empty()));
        named.next().map(str::to_owned)
    }
}

/// Whether this is only the beginning of a text.
pub(crate) fn is_cut(entry: &Listed) -> bool {
    let whole = entry
        .content
        .get("length")
        .and_then(serde_json::Value::as_u64);
    whole.is_some_and(|whole| whole > entry.text().map_or(0, str::len) as u64)
}

pub(super) fn peer_record(record: &serde_json::Value) -> Option<PeerThread> {
    if record.get("outcome").and_then(serde_json::Value::as_str) == Some("error") {
        return None;
    }
    let word = |key| record.get(key)?.as_str().filter(|word| !word.is_empty());
    let message = word("messageId").filter(|id| id.starts_with("pm_") && id.len() > 3);
    Some(PeerThread {
        other: word("toAgent")?.to_owned(),
        message: message.map(str::to_owned),
    })
}

/// The growing texts that were given out last, by their rows: as the shared rules gave them, and as they are written.
///
/// The chat takes more words in at any moment, and the page is drawn later. So the same text gives the same words however often its row
/// is made, and only [`go_on`](Self::go_on) looks at what has come behind them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Unclosed(HashMap<Key, (String, String)>);

impl Unclosed {
    /// The row with its words as they are written.
    pub fn row(&mut self, mut row: SharedRow, from: Sources) -> SharedRow {
        if !from.is_open(&row.key) {
            self.0.remove(&row.key);
            return row;
        }
        let Some(shown) = words(&row.what) else {
            return row;
        };
        let written = match self.0.get(&row.key) {
            Some((last, written)) if last == shown => written.clone(),
            // The chat can have lost the entry already, while the page still draws it.
            _ => (from.text(&row.key))
                .and_then(|whole| written(shown, whole))
                .unwrap_or(shown)
                .to_owned(),
        };
        let shown = shown.to_owned();
        if written != shown {
            set_words(&mut row.what, written.clone());
        }
        self.0.insert(row.key.clone(), (shown, written));
        row
    }

    /// The rows of which more is written now, though not a word, with their words: the mark behind the last word has come, or the blank
    /// behind that. The shared rules give the same text for both, so for them nothing has changed.
    pub fn go_on(&mut self, from: Sources) -> Vec<(Key, String)> {
        let mut rows = Vec::new();
        for (key, (shown, last)) in &mut self.0 {
            let now = from.text(key).and_then(|whole| written(shown, whole));
            // The computer can also have stored it without its last blank. That's no reason to take it off the screen.
            if let Some(now) = now.filter(|now| !last.starts_with(now)) {
                now.clone_into(last);
                rows.push((key.clone(), now.to_owned()));
            }
        }
        rows
    }

    /// The text has ended without a word more, so its marks are really there, and the blanks aren't: `row` gets it as the shared rules gave it.
    pub fn ends(&mut self, row: &mut SharedRow) {
        if let Some((shown, written)) = self.0.remove(&row.key)
            && shown != written
        {
            set_words(&mut row.what, shown);
        }
    }

    /// The row isn't there any more.
    pub fn forget(&mut self, row: &Key) {
        self.0.remove(row);
    }
}

fn words(what: &What) -> Option<&str> {
    match what {
        What::Item(item) => match &**item {
            Item::Said(said) | Item::Reply(said) => Some(&said.markdown),
            Item::Commentary { text, .. } => Some(text),
            _ => None,
        },
        What::Entry(entry) => match &**entry {
            Entry::Reasoning(reasoning) => Some(&reasoning.text),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn set_words(what: &mut What, new: String) {
    match what {
        What::Item(item) => match Arc::make_mut(item) {
            Item::Said(said) | Item::Reply(said) => said.markdown = new,
            Item::Commentary { text, .. } => *text = new,
            _ => {}
        },
        What::Entry(entry) => {
            if let Entry::Reasoning(reasoning) = Arc::make_mut(entry) {
                reasoning.text = new;
            }
        }
        _ => {}
    }
}

/// How much of `whole` is in `shown`: without the marks that aren't written yet, and with the blanks behind the last word. `None` when
/// the two are different texts.
fn written<'a>(shown: &str, whole: &'a str) -> Option<&'a str> {
    let whole = whole.trim_start();
    in_words(shown, whole).or_else(|| {
        // Older computers include a leading number. Try its tail only when the
        // visible words don't match the whole entry text.
        let (_, tail) = whole.strip_prefix('§')?.split_once('§')?;
        in_words(shown, tail.trim_start())
    })
}

fn in_words<'a>(shown: &str, whole: &'a str) -> Option<&'a str> {
    let words = shown.trim_end();
    let rest = whole.strip_prefix(words).or_else(|| {
        // Only marks can have been added, and only at the end. So the long part before them is compared once.
        let sure = words.trim_end_matches(['*', '~', '`']);
        let mut rest = whole.strip_prefix(sure)?;
        for mark in words[sure.len()..].chars() {
            let Some(after) = rest.strip_prefix(mark) else {
                break;
            };
            rest = after;
        }
        Some(rest)
    })?;
    Some(&whole[..whole.len() - rest.trim_start().len()])
}

#[cfg(test)]
mod tests {
    use alfonso_chat::list::pace::Front;

    use super::written;

    #[test]
    fn what_was_added_goes_and_what_was_written_stays() {
        let whole = "\nA **bold *and* `code x` ~~gone~~ word** or `two`, **three** four";
        let words = whole.trim_start();
        for (end, _) in words.char_indices() {
            let shown = Front {
                id: "text",
                shown: end,
            }
            .draw(words);
            let its = written(&shown, whole).expect("the same text");
            // Marks and blanks that come next anyway may be there already. No word is, and none is missing.
            assert!(words.starts_with(its), "{its:?}");
            let bare = |text: &str| {
                text.trim_end()
                    .replace(['*', '~', '`'], "")
                    .trim_end()
                    .to_owned()
            };
            assert_eq!(bare(its), bare(&words[..end]));
        }
        assert_eq!(written("a `b`", "a `b` \n\nc"), Some("a `b` \n\n"));
        assert_eq!(written("another text**", "a **b c"), None);
    }
}
