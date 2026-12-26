//! Where spoken words go in a field, and which parts of its text are spoken.

use serde::{Deserialize, Serialize};

use crate::events::RecordingId;

/// Which parts of a field's text came from recordings.
///
/// It's followed through every edit, so a message can say that it was spoken only as long as some of the spoken words are still
/// in it. When the person deletes all of them, it's a typed one.
///
/// All places and lengths are counted in UTF-16 units, as Android's fields count.
///
/// It's stored together with the draft of its field, in one write. Then a new start knows which recordings have their words in
/// the field already, and none is put in twice.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Spoken(Vec<Span>);

/// A part of the text that came from one recording. None is empty, and they stand in the order of the text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Span {
    recording: RecordingId,
    at: usize,
    length: usize,
}

/// Where words go in a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Insertion {
    /// The place in the text until now.
    pub at: usize,
    /// What goes in there: the words, with a blank on each side where one is missing.
    pub text: String,
    /// Behind the words, where the cursor goes.
    pub cursor: usize,
}

impl Insertion {
    /// The text with the words in it.
    pub fn put_into(&self, text: &str) -> String {
        let (before, after) = split(text, self.at);
        [before, &self.text, after].concat()
    }
}

impl Spoken {
    /// Nothing is spoken any more: the message was sent, or the field was cleared.
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// Says where these words of a recording go in this text, and notes that they are spoken. Whoever has the field then puts
    /// [`Insertion::text`] in, and that is no [`edited`](Self::edited).
    ///
    /// `None` when words of this recording stand there already. They never go in twice.
    pub fn insert(
        &mut self,
        recording: &RecordingId,
        words: &str,
        text: &str,
        cursor: usize,
    ) -> Option<Insertion> {
        if self.0.iter().any(|span| span.recording == *recording) {
            return None;
        }
        let words = words.trim();
        let (before, after) = split(text, cursor);
        let at = utf16(before);
        let is_missing = |beside: Option<char>| beside.is_some_and(|its| !its.is_whitespace());
        let blank = |is_missing| if is_missing { " " } else { "" };
        let in_front = blank(is_missing(before.chars().next_back()));
        let behind = blank(is_missing(after.chars().next()));
        let inserted = format!("{in_front}{words}{behind}");
        self.edited(at, 0, utf16(&inserted));
        let (start, length) = (at + in_front.len(), utf16(words));
        if length > 0 {
            let place = self.0.partition_point(|span| span.at < start);
            let span = Span {
                recording: recording.clone(),
                at: start,
                length,
            };
            // Words that go in between those of an earlier recording cut its part in two. Otherwise two parts would lie over each
            // other.
            if let Some(earlier) = place.checked_sub(1).map(|earlier| &mut self.0[earlier])
                && earlier.at + earlier.length > start
            {
                let rest = Span {
                    recording: earlier.recording.clone(),
                    at: start + length,
                    length: earlier.at + earlier.length - (start + length),
                };
                earlier.length = start - earlier.at;
                if rest.length > 0 {
                    self.0.insert(place, rest);
                }
            }
            self.0.insert(place, span);
        }
        Some(Insertion {
            at,
            text: inserted,
            cursor: start + length,
        })
    }

    /// The spoken parts of two texts that are joined into one. `self` belongs to the first text. The places of the other parts have to count
    /// from the beginning of the joined text.
    pub fn followed_by(mut self, mut behind: Self) -> Self {
        self.0.append(&mut behind.0);
        self
    }

    /// Something was changed in the field: from `at` on, `removed` units went, and `added` units stand in their place.
    ///
    /// What is typed at the edge of spoken words is typed, and what is changed in the middle of them belongs to them.
    pub fn edited(&mut self, at: usize, removed: usize, added: usize) {
        let end = at.saturating_add(removed);
        for span in &mut self.0 {
            let (start, stop) = (span.at, span.at + span.length);
            if end <= start {
                span.at = start - removed + added;
            } else if at >= stop {
            } else if start < at && end < stop {
                span.length = span.length - removed + added;
            } else if at <= start && end >= stop {
                span.length = 0;
            } else if at <= start {
                // The beginning of them went.
                span.at = at + added;
                span.length = stop - end;
            } else {
                // The end of them went.
                span.length = at - start;
            }
        }
        self.0.retain(|span| span.length > 0);
    }

    /// The same for whoever only has the whole text before and after. What is alike at the beginning and at the end has stayed, and
    /// the piece between is one [`edited`](Self::edited).
    pub fn changed(&mut self, before: &str, after: &str) {
        if self.0.is_empty() || before == after {
            return;
        }
        let alike = before.chars().zip(after.chars());
        let alike = alike.take_while(|(one, other)| one == other);
        let front: usize = alike.map(|(its, _)| its.len_utf8()).sum();
        let at = utf16(&before[..front]);
        let (before, after) = (&before[front..], &after[front..]);
        let alike = before.chars().rev().zip(after.chars().rev());
        let alike = alike.take_while(|(one, other)| one == other);
        let behind: usize = alike.map(|(its, _)| its.len_utf8()).sum();
        let removed = utf16(&before[..before.len() - behind]);
        let added = utf16(&after[..after.len() - behind]);
        self.edited(at, removed, added);
    }

    /// The recordings of all parts, for whoever doesn't have the text any more.
    pub fn all(&self) -> Vec<RecordingId> {
        let mut found: Vec<RecordingId> = Vec::new();
        for span in &self.0 {
            if !found.contains(&span.recording) {
                found.push(span.recording.clone());
            }
        }
        found
    }

    /// Whether nothing is spoken.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The recordings whose words still stand in this text. Blanks alone are no words.
    ///
    /// A message with this text that is sent now holds spoken words exactly when there is one.
    pub fn recordings(&self, text: &str) -> Vec<RecordingId> {
        let mut found: Vec<RecordingId> = Vec::new();
        for span in &self.0 {
            let (_, from) = split(text, span.at);
            let (its, _) = split(from, span.length);
            let has_words = its.chars().any(|its| !its.is_whitespace());
            if has_words && !found.contains(&span.recording) {
                found.push(span.recording.clone());
            }
        }
        found
    }

    /// Whether a message with this text that is sent now still holds spoken words.
    pub fn is_in(&self, text: &str) -> bool {
        !self.recordings(text).is_empty()
    }
}

fn utf16(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Cuts a text behind so many UTF-16 units, or at its end. A place in the middle of a character counts as behind it, because half a
/// character is none.
fn split(text: &str, units: usize) -> (&str, &str) {
    let mut left = units;
    for (at, its) in text.char_indices() {
        if left == 0 {
            return text.split_at(at);
        }
        left = left.saturating_sub(its.len_utf16());
    }
    (text, "")
}
