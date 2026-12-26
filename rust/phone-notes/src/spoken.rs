//! Words that the person has said into a note or an answer. They come when a computer has turned the recording into text, and by then the
//! page may be closed.

use phone_voice::{RecordingId, Spoken};
use serde::{Deserialize, Serialize};

use crate::events::{Field, Record};
use crate::machine::Notes;
use crate::written::Written;

/// The words of a recording.
#[derive(Clone, PartialEq, Eq)]
pub struct Said {
    /// The recording.
    pub recording: RecordingId,
    /// Its words.
    pub words: String,
    /// Where they go, in UTF-16 units. `None` for the end.
    pub cursor: Option<usize>,
}

/// Without the words.
impl std::fmt::Debug for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Said({}, {} bytes)", self.recording, self.words.len())
    }
}

/// What is known about the speech in one field of a draft.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Speech {
    /// Which parts of the words came from recordings.
    pub spoken: Spoken,
    /// The person has said something for this field, and its words haven't come yet.
    pub is_waited_for: bool,
}

impl Speech {
    pub fn is_nothing(&self) -> bool {
        *self == Self::default()
    }
}

impl Written {
    /// The words of a field, its speech, and the edition of its draft. `None` when there's no such draft any more.
    pub fn field_mut(
        &mut self,
        field: &Field,
    ) -> Option<(&mut std::sync::Arc<str>, &mut Speech, &mut u32)> {
        match field {
            Field::Words(key) => {
                let note = self.notes.iter_mut().find(|note| note.key() == *key)?;
                Some((&mut note.text, &mut note.speech, &mut note.edition))
            }
            Field::Wording(key) => {
                let note = self.notes.iter_mut().find(|note| note.key() == *key)?;
                let wording = note.wording.as_mut().or(note.aside.as_mut())?;
                Some((wording, &mut note.wording_speech, &mut note.edition))
            }
            Field::Answer(id) => {
                let answer = self.answers.iter_mut().find(|answer| answer.id == *id)?;
                Some((&mut answer.text, &mut answer.speech, &mut answer.edition))
            }
        }
    }

    /// Puts words into a field. `false` when there's no such draft any more.
    pub fn says(&mut self, field: &Field, said: &Said) -> bool {
        let Some((text, speech, edition)) = self.field_mut(field) else {
            return false;
        };
        speech.is_waited_for = false;
        let cursor = said.cursor.unwrap_or(usize::MAX);
        let place = (speech.spoken).insert(&said.recording, &said.words, text, cursor);
        if let Some(place) = place {
            *text = place.put_into(text).into();
            *edition += 1;
        }
        true
    }

    /// The recordings whose words stand in a draft.
    fn recordings(&self) -> Vec<RecordingId> {
        let notes = self.notes.iter().flat_map(|note| {
            let wording = note.any_wording().map_or("", |wording| &**wording);
            let mut its = note.speech.spoken.recordings(&note.text);
            its.extend(note.wording_speech.spoken.recordings(wording));
            its
        });
        let answers = self.answers.iter();
        let answers = answers.flat_map(|answer| answer.speech.spoken.recordings(&answer.text));
        notes.chain(answers).collect()
    }
}

impl Record {
    /// Puts the words of a recording into a field of a document whose page is closed. `None` when there's no such draft any more, or
    /// when this can't be read.
    ///
    /// An open page gets them with [`Event::Spoken`](crate::Event::Spoken).
    pub fn with_words(&self, field: &Field, said: &Said) -> Option<Self> {
        let mut written = Written::read(self)?;
        written.says(field, said).then(|| written.record())?
    }

    /// The recordings whose words stand in it: first those in drafts, and then those that have gone out with a set.
    pub fn recordings(&self) -> (Vec<RecordingId>, Vec<RecordingId>) {
        let Some(written) = Written::read(self) else {
            return Default::default();
        };
        let mut gone = Vec::new();
        for set in written.all_sets() {
            let its = Written {
                notes: set.notes.clone(),
                answers: set.answers.clone(),
                ..Written::default()
            };
            gone.extend(its.recordings());
        }
        (written.recordings(), gone)
    }
}

impl Notes {
    /// The fields of all drafts, each with the [edition](crate::Row::edition) of its draft, and whether words are
    /// [to come](crate::Event::Waits).
    pub fn takes_words(&self) -> Vec<(Field, u32, bool)> {
        let notes = self.written.notes.iter().flat_map(|note| {
            let (edition, waits) = (note.edition, note.speech.is_waited_for);
            let words = (Field::Words(note.key()), edition, waits);
            let waits = note.wording_speech.is_waited_for;
            let wording = note.any_wording();
            let wording = wording.map(|_| (Field::Wording(note.key()), edition, waits));
            [Some(words), wording].into_iter().flatten()
        });
        let answers = self.written.answers.iter().map(|answer| {
            let field = Field::Answer(answer.id.clone());
            (field, answer.edition, answer.speech.is_waited_for)
        });
        notes.chain(answers).collect()
    }

    /// The recordings whose words stand in a draft.
    pub fn recordings(&self) -> Vec<RecordingId> {
        self.written.recordings()
    }

    /// Everything that the person has written is on the storage.
    pub fn is_kept(&self) -> bool {
        self.saver.is_kept() && !self.saver.is_out()
    }
}
