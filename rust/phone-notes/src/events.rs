//! What goes in and what comes out beside the page.

use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, QuestionId};
use serde::{Deserialize, Serialize};

use crate::anchor::{CannotQuote, Text};
use crate::opening::FromReview;
use crate::review::Kind;
use crate::spoken::Said;

macro_rules! name {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(Arc<str>);

        impl $name {
            /// The name as text.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<&str> for $name {
            fn from(text: &str) -> Self {
                Self(text.into())
            }
        }

        impl From<String> for $name {
            fn from(text: String) -> Self {
                Self(text.into())
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Debug::fmt(&*self.0, f)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

name!(
    /// A review: what a computer calls the notes on one document, with their answers.
    ReviewId
);
name!(
    /// A note in the list. It stays the same when a draft is sent.
    NoteKey
);
name!(
    /// Something that the person has begun to write: a note or an answer. The caller makes it up, at random, so that it
    /// never comes twice. For a note it goes to the computer, too (`clientNoteId`).
    DraftId
);
name!(
    /// The number of a set, by which the computer recognizes a repeat (`sendId`). The caller makes it up, at random, so
    /// that it never comes twice.
    SetNumber
);

impl NoteKey {
    /// The row of a note that this phone has begun, before it's sent and afterwards.
    pub fn of(draft: &DraftId) -> Self {
        Self(format!("c:{draft}").into())
    }
}

/// A call to a computer, from [`Action::Call`] to [`Event::Ended`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CallId(pub(crate) u64);

/// A write, from [`Action::Write`] to [`Event::Stored`] or [`Event::NotStored`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WriteId(pub(crate) u64);

/// Where the Fonso runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunsOn {
    /// The computer.
    pub computer: ComputerKey,
    /// How often the Fonso had moved when it came there. With the same number it has been there all the while. `None` if the
    /// computers don't count it.
    pub moves: Option<i64>,
}

/// A question where the Fonso runs, from [`Action::AskPlace`] to [`Event::Place`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlaceId(pub(crate) u64);

/// A document, whatever its version. It belongs to a Fonso and not to a computer: when the Fonso moves, the notes move
/// along.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Document {
    /// A file.
    File {
        /// The Fonso that gets the notes.
        fonso: FonsoId,
        /// The file's whole path.
        path: String,
    },
    /// Something attached to a question. The same thing on another question is another document, because its notes go to
    /// whoever has asked that question.
    Attachment {
        /// The question.
        question: QuestionId,
        /// The artifact's id.
        artifact: String,
    },
}

impl Document {
    /// A text that stands for this document and no other, to keep its records under.
    pub fn key(&self) -> String {
        let parts = match self {
            Self::File { fonso, path } => ["file", fonso.as_str(), path],
            Self::Attachment { question, artifact } => ["attachment", question.as_str(), artifact],
        };
        serde_json::json!(parts).to_string()
    }

    /// The document of a [`key`](Self::key).
    pub fn from_key(key: &str) -> Option<Self> {
        let [kind, whose, what]: [String; 3] = serde_json::from_str(key).ok()?;
        match kind.as_str() {
            "file" => Some(Self::File {
                fonso: whose.into(),
                path: what,
            }),
            "attachment" => Some(Self::Attachment {
                question: whose.into(),
                artifact: what,
            }),
            _ => None,
        }
    }
}

/// Everything that is known when the machine begins.
#[derive(Clone, Debug)]
pub struct Opening {
    /// Which document.
    pub document: Document,
    /// What the last [`Change::Written`] has kept for it.
    pub written: Option<Record>,
    /// What the last [`Change::Review`] of each of its reviews has kept.
    pub reviews: Vec<Record>,
}

/// Whether the computer that runs the Fonso can be talked to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It's there. To be said for each new session, also when there was one before.
    Here,
    /// It isn't.
    Away,
    /// The Fonso is moving to another computer. Nothing goes out until it has arrived.
    Moving,
}

/// A kind of note that a person writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writes {
    /// "Comment".
    Comment,
    /// "Ask".
    Question,
    /// "Suggest change". Its new wording begins with the old words.
    Change,
}

impl Writes {
    pub(crate) fn as_kind(self) -> Kind {
        match self {
            Self::Comment => Kind::Comment,
            Self::Question => Kind::Question,
            Self::Change => Kind::Change,
        }
    }
}

/// What a note is written on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum On {
    /// These bytes of the source.
    Passage(Range<usize>),
    /// The whole document.
    Whole,
}

/// A mark that a person sets on a note. "Won't fix" isn't one of them: only a Fonso says that, with its reason, and the
/// page shows both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marks {
    /// "Reopen".
    Open,
    /// "Mark done".
    Done,
}

/// A field in which a person types.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    /// The words of a note. For a change it's the reason, which can be left out.
    Words(NoteKey),
    /// The new wording of a change. Nothing in it means: delete the passage.
    Wording(NoteKey),
    /// An answer.
    Answer(DraftId),
}

/// Something that a person has written and not sent.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Draft {
    /// A note.
    Note(NoteKey),
    /// An answer.
    Answer(DraftId),
    /// The mark on this note.
    Mark(NoteKey),
}

/// Something that has happened.
///
/// An event about something that is over changes nothing, and neither does a tap on something that the page doesn't offer.
#[derive(Clone, Debug)]
pub enum Event {
    /// The computer that runs the Fonso now. It's the only one that is asked and that gets the notes.
    Computer {
        /// Its key.
        computer: ComputerKey,
        /// Whether it's there.
        standing: Standing,
    },
    /// The page is opened. If it wasn't opened by a path or an attachment but from a review itself, that is said with it,
    /// and the notes go into that review.
    Open {
        /// The review, for a page from an alert or from a question that has one.
        review: Option<FromReview>,
    },
    /// The page is on the screen and the app in front, or not any more.
    Shown(bool),
    /// The page is closed. What is on its way goes on.
    Close,
    /// This version of the document is shown now.
    Text(Text),
    /// An alert has come for this document or its review.
    Alert,

    /// The person begins a note.
    Begin {
        /// A new id.
        id: DraftId,
        /// Its kind.
        kind: Writes,
        /// What it's on.
        on: On,
        /// The version that the person has marked the passage in.
        version: Arc<str>,
    },
    /// The person makes another kind of a note that isn't sent. Its words and its passage stay. What a change has beyond them, the
    /// new wording, is kept while it's another kind, and is there again when it's a change again. A note on the whole document
    /// can't become a change.
    Kind {
        /// The note.
        note: NoteKey,
        /// What it is from now on.
        kind: Writes,
    },
    /// The person begins an answer to a note.
    Answer {
        /// A new id.
        id: DraftId,
        /// The note.
        note: NoteKey,
    },
    /// The person marks a note. The mark that the note has already takes back a mark that isn't sent.
    Mark {
        /// The note.
        note: NoteKey,
        /// The mark.
        mark: Marks,
    },
    /// The text in a field has changed.
    Typed {
        /// The field.
        field: Field,
        /// The [edition](crate::Row::edition) that the draft had on the screen. If the app has put words there since, nothing
        /// happens, and the page brings the screen the newer text.
        edition: u32,
        /// The whole text.
        text: String,
    },
    /// Put the words of a recording into this field. Nothing happens when there's no such draft any more, or when they stand there
    /// already. The next [`Action::Write`] has them.
    Spoken {
        /// The field.
        field: Field,
        /// The words.
        said: Said,
    },
    /// The person has said something for this field, and its words are to come, or they aren't any more. Until then the draft stays,
    /// also without words, and doesn't go with the others.
    Waits {
        /// The field.
        field: Field,
        /// Whether words are to come.
        waits: bool,
    },
    /// The person throws something away that isn't sent.
    Discard(Draft),
    /// The sheet is closed. What has no words is no draft.
    SheetClosed,
    /// The person has the note with its answers before them, as they are now.
    Saw(NoteKey),

    /// The person sends everything that is ready.
    Send(SetNumber),
    /// The person answers a question about this document, and what [`Notes::with_an_answer`] names goes along. The answer to
    /// this is one [`Action::HandOver`] or one [`Action::VerdictStays`].
    ///
    /// [`Notes::with_an_answer`]: crate::Notes::with_an_answer
    Verdict {
        /// A new number.
        number: SetNumber,
        /// The question. After a start of the app, [`Way::Unsure`](crate::Way::Unsure) names it, because only it can say then what has
        /// become of the notes.
        question: QuestionId,
        /// The review that the question itself names. The computer puts the notes there, and that isn't always the review on
        /// the page: two questions about one document have a review each.
        review: ReviewId,
    },
    /// What has become of the answer that the notes went with. To be said also when it wasn't sent at all, and after a
    /// start for each [`Way::Unsure`](crate::Way::Unsure), when the question was read.
    VerdictEnded(SetNumber, VerdictEnd),
    /// The person takes back a set that surely hasn't left. Everything in it is a draft again.
    TakeBack(SetNumber),
    /// The person deletes a set that may have arrived, with its words. It isn't repeated any more.
    Delete(SetNumber),
    /// The person wants it to be tried now.
    TryNow,

    /// A call has ended. Each one ends once.
    Ended(CallId, CallEnd),
    /// The answer to [`Action::AskPlace`]: where the Fonso runs now, or `None` if nobody could say it or its computer isn't
    /// paired with this phone.
    Place(PlaceId, Option<RunsOn>),
    /// The write is on the storage.
    Stored(WriteId),
    /// The write has failed, and nothing of it is on the storage.
    NotStored(WriteId),
    /// Nothing but the time. To be sent when [`Notes::wake_at`](crate::Notes::wake_at) has come, and only when no other
    /// event waits: it ends the wait for an answer.
    Tick,
}

/// What has become of a question's answer that notes went with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerdictEnd {
    /// The computer has recorded it.
    Taken,
    /// It surely hasn't.
    NotTaken,
    /// Nobody knows it, and the question was read since: it's open. A question can be opened again after an answer, so even
    /// that proves nothing. The review decides, and until it has come the notes stay in doubt.
    Open,
    /// The same, and the question isn't open any more. That can have been this answer or somebody else's, or the question is
    /// gone. The review decides here, too.
    Over,
    /// Nobody knows.
    Unknown,
}

/// How a call has ended.
#[derive(Clone, PartialEq, Eq)]
pub enum CallEnd {
    /// The service has answered, and this is the body as it came.
    Answered(Vec<u8>),
    /// The service has refused it.
    Refused(Refusal),
    /// It surely didn't run.
    DidNotRun,
    /// Nobody knows whether it ran.
    Unknown,
}

/// Without what stands in it.
impl fmt::Debug for CallEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Answered(body) => write!(f, "Answered({} bytes)", body.len()),
            Self::Refused(refusal) => write!(f, "Refused({refusal:?})"),
            Self::DidNotRun => f.write_str("DidNotRun"),
            Self::Unknown => f.write_str("Unknown"),
        }
    }
}

/// A refusal as the service has said it, or [`too_long_for_the_way`](Self::too_long_for_the_way).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The code. It alone decides, never the message.
    pub code: String,
    /// Its `detail`, as JSON, if there is one.
    pub detail: Option<String>,
}

/// See [`Refusal::too_long_for_the_way`].
pub(crate) const TOO_LONG_FOR_THE_WAY: &str = "too_long_for_the_way";

impl Refusal {
    /// The way to the computer carries no call as long as this one, so it hasn't left. It says nothing about an earlier try of
    /// the same call: in another session the way can have been wider. A service that says `too_large` knows whether it has
    /// taken the set before.
    pub fn too_long_for_the_way() -> Self {
        Self {
            code: TOO_LONG_FOR_THE_WAY.to_owned(),
            detail: None,
        }
    }
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Store this, whole or not at all, and answer with [`Event::Stored`] or [`Event::NotStored`]. Writes are stored in
    /// the order given.
    Write(Write),
    /// Send this to the computer, once, and answer with [`Event::Ended`].
    Call(Call),
    /// A computer says that something isn't there which this phone knew. Everything may have moved along with the Fonso, so
    /// find out which computer runs it now, by a question that goes out **after this moment** (`agent.where_many`), and
    /// answer with [`Event::Place`]. What was known before doesn't count. A newer one takes the place of an older one.
    AskPlace {
        /// Its number.
        number: PlaceId,
        /// The Fonso. `None` for an attachment whose review isn't known: then it's the one that has asked the question.
        fonso: Option<FonsoId>,
    },
    /// No note was begun.
    NotBegun {
        /// The id that it would have had.
        id: DraftId,
        /// Why.
        why: NotBegun,
    },
    /// Send the question's answer now, with this as its `reviewRound`.
    HandOver {
        /// The number of [`Event::Verdict`].
        number: SetNumber,
        /// The JSON, or `None` when there are no notes to go along.
        review_round: Option<String>,
    },
    /// Don't send the question's answer. The answers and marks that have to go before it were refused, or this phone
    /// couldn't write down that it sends. The bar says what is wrong.
    VerdictStays(SetNumber),
}

/// Why no note was begun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotBegun {
    /// The passage can't be quoted.
    Passage(CannotQuote),
    /// Another version is shown by now.
    OtherVersion,
    /// This document takes no notes, or the words that were kept can't be read.
    TakesNone,
    /// A change needs a passage.
    WholeDocument,
}

/// One write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    /// Its number.
    pub number: WriteId,
    /// What it changes.
    pub change: Change,
}

/// What is kept for a document. The document is its key in both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// What the person has written, in the place of what was kept before. `None` deletes it. It belongs where the words of
    /// a person are kept, and not in a cache.
    Written(Option<Record>),
    /// The last state of a review, in the place of what was kept for the same review. `None` deletes it. It may be lost.
    Review {
        /// Which one.
        review: ReviewId,
        /// Its state.
        record: Option<Record>,
    },
}

/// Something kept, in this crate's own form. It has private words in it.
#[derive(Clone, PartialEq, Eq)]
pub struct Record(pub(crate) Vec<u8>);

/// Without what stands in it.
impl fmt::Debug for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Record({} bytes)", self.0.len())
    }
}

impl Record {
    /// Takes over what was kept, whatever it is.
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self(bytes.into())
    }

    /// What has to be stored.
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// A call to a computer.
#[derive(Clone, PartialEq, Eq)]
pub struct Call {
    /// Its number, for [`Event::Ended`].
    pub number: CallId,
    /// The computer it goes to.
    pub computer: ComputerKey,
    /// The operation and its parameters.
    pub request: Request,
}

impl fmt::Debug for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Call({}, {}, {:?})",
            self.number.0, self.computer, self.request
        )
    }
}

/// What is asked of a computer.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    /// The operation.
    pub(crate) operation: Arc<str>,
    /// The parameters.
    pub(crate) params: Arc<str>,
}

impl Request {
    /// The service on the computer.
    pub fn service(&self) -> &'static str {
        phone_wire::services::PREFRONTAL
    }

    /// The operation.
    pub fn operation(&self) -> &str {
        &self.operation
    }

    /// The parameters: the text of a JSON object. It has to go out exactly so.
    pub fn params(&self) -> &str {
        &self.params
    }

    /// It changes something on the computer. Then it needs a line in the send log, a place among the other changes, and an
    /// honest [`CallEnd::Unknown`]. Everything else is a reading.
    pub fn is_change(&self) -> bool {
        matches!(self.operation(), "review.create" | "review.round")
    }
}

/// Without the parameters, which can hold words of the person.
impl fmt::Debug for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {} bytes", self.operation, self.params.len())
    }
}
