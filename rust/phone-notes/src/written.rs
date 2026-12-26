//! What a person has written and the computer hasn't: drafts, and the sets that are on their way.

use std::sync::Arc;

use phone_merge::{ComputerKey, Millis, QuestionId};
use serde::{Deserialize, Serialize};

use crate::anchor::Passage;
use crate::events::{
    CallId, Draft, DraftId, NoteKey, Record, Request, ReviewId, SetNumber, Writes,
};
use crate::limits::pause;
use crate::page::{Count, NotSent, Problem};
use crate::review::{Kind, Note, State};
use crate::spoken::Speech;
use crate::turn::Turn;

/// The number of the form in which it's kept. It goes up when an older app couldn't read the new one.
const FORM: u32 = 1;

/// A note.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct WrittenNote {
    pub id: DraftId,
    /// The order in which things were begun.
    pub nth: u64,
    pub kind: Kind,
    /// As it was marked, for good. What it's looked for by never changes with the versions it was found in.
    #[serde(default)]
    pub passage: Option<Passage>,
    /// The version that it was marked in.
    pub version: Arc<str>,
    pub text: Arc<str>,
    #[serde(default)]
    pub wording: Option<Arc<str>>,
    /// The new wording of a change that the person has made another kind of note of. It's never sent, and comes back when the note is
    /// a change again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aside: Option<Arc<str>>,
    #[serde(default)]
    pub problem: Option<Problem>,
    /// See [`Row::edition`](crate::Row::edition).
    #[serde(default)]
    pub edition: u32,
    #[serde(default, skip_serializing_if = "Speech::is_nothing")]
    pub speech: Speech,
    /// The same for the new wording.
    #[serde(default, skip_serializing_if = "Speech::is_nothing")]
    pub wording_speech: Speech,
    /// In a set: the passage as it stood in the version that was shown when the set was made.
    #[serde(default)]
    pub sent_as: Option<Passage>,
}

impl WrittenNote {
    pub fn key(&self) -> NoteKey {
        NoteKey::of(&self.id)
    }

    /// The person has said something for it, and the words haven't come yet.
    pub fn waits_for_words(&self) -> bool {
        self.speech.is_waited_for || self.wording.is_some() && self.wording_speech.is_waited_for
    }

    /// Nobody has typed anything, and no spoken words are on their way. A new wording that lies aside counts, because somebody has typed
    /// it.
    pub fn is_blank(&self) -> bool {
        let waits = self.speech.is_waited_for || self.wording_speech.is_waited_for;
        !waits && self.is_as_it_was(self.any_wording()) && self.text.trim().is_empty()
    }

    /// It says something as the kind that it is now.
    pub fn has_words(&self) -> bool {
        !self.is_as_it_was(self.wording.as_ref()) || !self.text.trim().is_empty()
    }

    /// The new wording, also one that lies aside.
    pub fn any_wording(&self) -> Option<&Arc<str>> {
        self.wording.as_ref().or(self.aside.as_ref())
    }

    /// This is still the wording with which a change begins, or there's none.
    fn is_as_it_was(&self, wording: Option<&Arc<str>>) -> bool {
        match (wording, &self.passage) {
            (Some(wording), Some(passage)) => wording == passage.exact(),
            (wording, _) => wording.is_none(),
        }
    }

    /// Makes another kind of it. `false` when it can't be one.
    pub fn becomes(&mut self, kind: Writes) -> bool {
        let new = kind.as_kind();
        if new == self.kind {
            return false;
        }
        if kind == Writes::Change {
            let Some(passage) = &self.passage else {
                return false;
            };
            self.wording = Some((self.aside.take()).unwrap_or_else(|| passage.exact().clone()));
        } else if let Some(wording) = self.wording.take() {
            self.aside = Some(wording);
        }
        self.kind = new;
        // It's another note now, so what was wrong with it may be gone. The computer says it again if not.
        self.problem = None;
        true
    }

    pub fn passage_to_send(&self) -> Option<&Passage> {
        self.sent_as.as_ref().or(self.passage.as_ref())
    }
}

/// An answer to a note.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct WrittenAnswer {
    pub id: DraftId,
    pub nth: u64,
    /// Notes are counted anew in each review, so the note's id says nothing without it.
    pub review: ReviewId,
    pub note: Arc<str>,
    pub text: Arc<str>,
    #[serde(default)]
    pub problem: Option<Problem>,
    /// See [`AnswerRow::edition`](crate::AnswerRow::edition).
    #[serde(default)]
    pub edition: u32,
    #[serde(default, skip_serializing_if = "Speech::is_nothing")]
    pub speech: Speech,
    /// The note as it was, to show what the words are about when the note isn't there any more.
    pub about: Arc<Note>,
}

impl WrittenAnswer {
    /// It has words, and no others are to come.
    pub fn is_ready(&self) -> bool {
        !self.speech.is_waited_for && !self.text.trim().is_empty()
    }

    /// The same as [`WrittenNote::is_blank`].
    pub fn is_blank(&self) -> bool {
        !self.speech.is_waited_for && self.text.trim().is_empty()
    }
}

/// A mark on a note.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct WrittenMark {
    pub nth: u64,
    pub review: ReviewId,
    pub note: Arc<str>,
    pub state: State,
    #[serde(default)]
    pub problem: Option<Problem>,
    pub about: Arc<Note>,
}

/// What goes to one review in one call: all of it is taken or nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Set {
    pub number: SetNumber,
    #[serde(default)]
    pub notes: Vec<WrittenNote>,
    #[serde(default)]
    pub answers: Vec<WrittenAnswer>,
    #[serde(default)]
    pub marks: Vec<WrittenMark>,
    /// The version of the document that the notes are about.
    #[serde(default)]
    pub version: Option<Arc<str>>,
    /// The review that it goes to, if that was known when the set was made.
    #[serde(default)]
    pub review: Option<ReviewId>,
    /// The call, byte for byte. Once it's here it never changes: the computer refuses another content under the same
    /// number, and takes the same content only once.
    #[serde(default)]
    pub request: Option<Request>,
    #[serde(skip)]
    pub run: Run,
}

/// What is only known while the app runs.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Run {
    /// The number that the [`Saver`](crate::saver::Saver) gave the record when the set last changed. Once that state of
    /// the record is on the storage, the set is, too.
    pub state: u64,
    /// The set was on the storage once.
    pub is_kept: bool,
    /// A try has ended without an answer, or the app has ended meanwhile. No later "it didn't run" takes that back.
    pub is_in_doubt: bool,
    /// The call that hasn't ended yet, the moment from which it counts as lost, and the event after which it was made.
    pub out: Option<(CallId, Millis, u64)>,
    pub tries: u32,
    pub not_before: Millis,
    /// The computer that the last call went to.
    pub sent_to: Option<ComputerKey>,
    /// The computer has refused the last try because the Fonso is just moving.
    pub is_frozen: bool,
    /// When the person has tapped "Send". `None` for a set of an earlier run of the app.
    pub since: Option<Millis>,
    /// For a set that was taken: the answers under their new ids.
    pub taken_as: Vec<Arc<str>>,
    /// For a set that was taken: when. A review that was asked for before may lack it.
    pub taken_at: u64,
    /// For a set that was taken: the whole review was read at or after it, so the review shows all of it.
    pub is_shown: bool,
}

impl Run {
    /// The last try was in vain, and the next one comes after a pause.
    pub fn waits(&mut self, turn: &Turn) {
        self.tries += 1;
        self.not_before = turn.after(pause(self.tries));
    }
}

impl Set {
    pub fn new(number: SetNumber) -> Self {
        Self {
            number,
            notes: Vec::new(),
            answers: Vec::new(),
            marks: Vec::new(),
            version: None,
            review: None,
            request: None,
            run: Run::default(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.count().is_empty()
    }

    pub fn count(&self) -> Count {
        Count {
            notes: self.notes.len(),
            answers: self.answers.len(),
            marks: self.marks.len(),
        }
    }

    /// It may be on the computer already, or may still get there.
    pub fn may_have_arrived(&self) -> bool {
        self.run.is_in_doubt || self.run.out.is_some()
    }
}

/// Notes that go with a question's answer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Verdict {
    pub set: Set,
    /// The question whose answer they go with.
    #[serde(with = "as_text")]
    pub question: QuestionId,
    /// The notes were given to whoever sends the question's answer. From then on only
    /// [`Event::VerdictEnded`](crate::Event::VerdictEnded) or the review itself says what has become of them.
    pub is_handed_over: bool,
    /// The numbers of the sets that have to be taken before it.
    #[serde(skip)]
    pub after: Vec<SetNumber>,
    #[serde(skip)]
    pub was_said: bool,
    #[serde(skip)]
    pub is_unsure: bool,
    /// The question was read at this event, and can't say more. A review that was asked for at or after it says what has become
    /// of the notes.
    #[serde(skip)]
    pub read_at: Option<u64>,
    /// It was still open then.
    #[serde(skip)]
    pub was_open: bool,
}

/// Everything of one document.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Written {
    #[serde(default)]
    pub notes: Vec<WrittenNote>,
    #[serde(default)]
    pub answers: Vec<WrittenAnswer>,
    #[serde(default)]
    pub marks: Vec<WrittenMark>,
    /// The oldest first. They go strictly one after the other.
    #[serde(default)]
    pub sets: Vec<Set>,
    #[serde(default)]
    pub verdict: Option<Verdict>,
    #[serde(default, with = "not_sent")]
    pub not_sent: Option<NotSent>,
    #[serde(default)]
    pub last: u64,
    /// Sets that were taken and that the kept review doesn't show yet.
    ///
    /// In the record, one that had a call of its own is an ordinary set: if the app ends now, it goes once more, and the
    /// computer recognizes it. One that went with a question's answer stays here, because it must never go by itself.
    #[serde(default)]
    pub taken: Vec<Set>,
}

/// A `QuestionId` has no written form of its own, so it is kept as text.
mod as_text {
    use phone_merge::QuestionId;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(value: &QuestionId, to: S) -> Result<S::Ok, S::Error> {
        value.as_str().serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<QuestionId, D::Error> {
        String::deserialize(from).map(Into::into)
    }
}

mod not_sent {
    use super::{NotSent, Problem};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(value: &Option<NotSent>, to: S) -> Result<S::Ok, S::Error> {
        (value.as_ref())
            .map(|value| (&value.problem, value.is_marked))
            .serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Option<NotSent>, D::Error> {
        let value: Option<(Problem, bool)> = Option::deserialize(from)?;
        Ok(value.map(|(problem, is_marked)| NotSent { problem, is_marked }))
    }
}

#[derive(Serialize)]
struct Kept<'a> {
    form: u32,
    #[serde(flatten)]
    written: &'a Written,
}

#[derive(Deserialize)]
struct Form {
    form: u32,
}

impl Written {
    /// Reads what was kept. `None` if it's of a newer form or damaged; then it must stay as it is.
    pub fn read(record: &Record) -> Option<Self> {
        let Form { form } = serde_json::from_slice(record.bytes()).ok()?;
        if form != FORM {
            return None;
        }
        let mut written: Self = serde_json::from_slice(record.bytes()).ok()?;
        for set in &mut written.sets {
            set.run.is_kept = true;
            // The call was written down right before it went out. Nobody knows how far it got.
            set.run.is_in_doubt = set.request.is_some();
        }
        if let Some(verdict) = &mut written.verdict {
            verdict.was_said = verdict.is_handed_over;
            verdict.is_unsure = verdict.is_handed_over;
        }
        if let Some(verdict) = written.verdict.take_if(|verdict| !verdict.is_handed_over) {
            written.comes_back(verdict.set);
        }
        Some(written)
    }

    /// What is to be kept of it. `None` if there's nothing.
    pub fn record(&self) -> Option<Record> {
        let mut kept = self.clone();
        kept.notes.retain(|note| !note.is_blank());
        kept.answers.retain(|answer| !answer.is_blank());
        let (again, taken) = std::mem::take(&mut kept.taken)
            .into_iter()
            .partition(|set| set.request.is_some());
        kept.taken = taken;
        let again: Vec<Set> = again;
        kept.sets.splice(0..0, again);
        let is_empty = kept.notes.is_empty()
            && kept.answers.is_empty()
            && kept.marks.is_empty()
            && kept.sets.is_empty()
            && kept.taken.is_empty()
            && kept.verdict.is_none()
            // This one alone says that the document takes no notes, also at the next opening.
            && kept.not_sent.as_ref().is_none_or(|not_sent| not_sent.problem != Problem::NotText);
        if is_empty {
            return None;
        }
        let kept = Kept {
            form: FORM,
            written: &kept,
        };
        // Nothing in it can fail to be written as JSON: all keys are texts.
        serde_json::to_vec(&kept).ok().map(Record)
    }

    pub fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    /// Whether this id is used for something that isn't sent.
    pub fn knows(&self, id: &DraftId) -> bool {
        self.all_notes().any(|note| note.id == *id)
            || self.answers.iter().any(|answer| answer.id == *id)
            || (self.all_sets()).any(|set| set.answers.iter().any(|answer| answer.id == *id))
    }

    /// Every set: the ones that were taken, those that are on their way, and the one with a question's answer.
    pub fn all_sets(&self) -> impl Iterator<Item = &Set> {
        (self.taken.iter())
            .chain(&self.sets)
            .chain(self.verdict.iter().map(|verdict| &verdict.set))
    }

    fn all_notes(&self) -> impl Iterator<Item = &WrittenNote> {
        self.notes
            .iter()
            .chain(self.all_sets().flat_map(|set| &set.notes))
    }

    /// The set wasn't taken. Everything in it is a draft again.
    pub fn comes_back(&mut self, set: Set) {
        self.notes.extend(set.notes.into_iter().map(|mut note| {
            note.sent_as = None;
            note
        }));
        self.answers.extend(set.answers);
        self.marks.extend(set.marks);
        self.notes.sort_by_key(|note| note.nth);
        self.answers.sort_by_key(|answer| answer.nth);
        self.marks.sort_by_key(|mark| mark.nth);
    }

    /// The person has changed or thrown away a draft. If that was the last one with a problem, the refusal that
    /// [`Bar::not_sent`](crate::Bar::not_sent) tells of is dealt with.
    pub fn is_mended(&mut self) {
        let has_problem = self.notes.iter().any(|note| note.problem.is_some())
            || self.answers.iter().any(|answer| answer.problem.is_some())
            || self.marks.iter().any(|mark| mark.problem.is_some());
        let has_drafts =
            !self.notes.is_empty() || !self.answers.is_empty() || !self.marks.is_empty();
        if let Some(not_sent) = &self.not_sent {
            let is_over = if not_sent.is_marked {
                !has_problem
            } else {
                !has_drafts && not_sent.problem != Problem::NotText
            };
            if is_over {
                self.not_sent = None;
            }
        }
    }

    pub fn mark_mut(&mut self, review: &ReviewId, note: &str) -> Option<&mut WrittenMark> {
        (self.marks.iter_mut()).find(|mark| mark.review == *review && *mark.note == *note)
    }

    pub fn throws_away(&mut self, draft: &Draft, named: Option<(ReviewId, Arc<str>)>) -> bool {
        let before = (self.notes.len(), self.answers.len(), self.marks.len());
        match draft {
            Draft::Note(key) => self.notes.retain(|note| note.key() != *key),
            Draft::Answer(id) => self.answers.retain(|answer| answer.id != *id),
            Draft::Mark(_) => {
                if let Some((review, note)) = named {
                    (self.marks).retain(|mark| mark.review != review || mark.note != note);
                }
            }
        }
        before != (self.notes.len(), self.answers.len(), self.marks.len())
    }
}

/// How much of a document's notes a computer hasn't got, for whoever has only the record. It's asked at a start, and
/// before a computer is unpaired.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unsent {
    /// Written and not sent.
    pub drafts: Count,
    /// Sent and not taken yet. As long as there are any, the document needs a machine, also without a page.
    pub on_their_way: Count,
}

impl Unsent {
    /// Both together.
    pub fn all(&self) -> Count {
        let mut all = self.drafts;
        all.add(self.on_their_way);
        all
    }
}

impl Record {
    /// What is unsent in a record of [`Change::Written`](crate::Change::Written). `None` if it can't be read.
    pub fn unsent(&self) -> Option<Unsent> {
        let written = Written::read(self)?;
        let mut unsent = Unsent {
            drafts: Count {
                notes: written.notes.len(),
                answers: written.answers.len(),
                marks: written.marks.len(),
            },
            on_their_way: Count::default(),
        };
        let verdict = written.verdict.iter().map(|verdict| &verdict.set);
        for set in written.sets.iter().chain(verdict) {
            unsent.on_their_way.add(set.count());
        }
        Some(unsent)
    }
}

impl Count {
    /// Adds each kind to its own.
    pub fn add(&mut self, other: Self) {
        self.notes += other.notes;
        self.answers += other.answers;
        self.marks += other.marks;
    }
}
