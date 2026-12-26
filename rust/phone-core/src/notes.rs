//! What goes between the screens and the page of a document's notes. The document itself has a page of its own, and this one
//! lies over it: the tints, the numbers, the sheet of a note and the bar.

use std::fmt;
use std::sync::Arc;

use phone_documents::{Marked, Spot};
use phone_notes::{
    Bar, CannotOpen, CannotShow, Document, Draft, DraftId, Earlier, Field, Kept, LastCopy, Marks,
    NotBegun, NoteKey, ReviewId, Row, RowWindow, SetNumber, Takes, Version, VersionNote, Writes,
};
use phone_views::{ComputerKey, FonsoId};

use crate::pages::PageNumber;

/// Whose notes are opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenNotes {
    /// Those on a file that a chat names, or on something that hangs on a question.
    On(Document),
    /// Those of a review, from an alert or from a question that wants a verdict on a document. The page says which document
    /// it is, as soon as that's known.
    Review {
        /// The review.
        review: ReviewId,
        /// The computer that has sent the alert or the question. It's asked first.
        sender: Option<ComputerKey>,
    },
}

/// What the person does on the page of a document's notes. The meaning of each stands at the event of the same name in
/// [`phone_notes::Event`], where nothing else is said.
#[derive(Clone, PartialEq)]
#[allow(
    missing_docs,
    reason = "each stands in phone_notes::Event under the same name"
)]
pub enum OnNotes {
    /// The person begins a note, on a version for which the page says [`TextIs::Shown`]. The sheet for it opens at once. If there can't be one, [`NotesAbout::not_begun`] says so.
    Begin {
        /// 128 random bits, or more, as text. It never comes twice.
        id: DraftId,
        kind: Writes,
        on: Selected,
        /// The version on the screen.
        version: Arc<str>,
    },
    /// Another kind for a note that isn't sent. Its words stay, also the new wording of a change that is no change for now.
    Kind {
        note: NoteKey,
        kind: Writes,
    },
    Answer {
        /// As for a note.
        id: DraftId,
        note: NoteKey,
    },
    Mark {
        note: NoteKey,
        mark: Marks,
    },
    /// After each keystroke, with the whole text of the field and the [edition](phone_notes::Row::edition) that the draft had on the
    /// screen.
    Typed {
        field: Field,
        edition: u32,
        text: String,
    },
    Discard(Draft),
    SheetClosed,
    Saw(NoteKey),
    /// "Send to Juniper".
    Send,
    TakeBack(SetNumber),
    Delete(SetNumber),
    TryNow,
    /// An earlier version from the strip, or "Show where this was". It's in [`View::Version`](crate::View::Version). Also
    /// "Try again" there, and the switch between the two ways to see it.
    OpenVersion {
        /// Its [`Version::number`].
        number: u64,
        /// How the person wants to see it.
        shows: VersionShows,
        /// The line that has to be on the screen, for "Show where this was".
        line: Option<u32>,
    },
    CloseVersion,
    /// The sheet of the version has scrolled near the end of its rows. It gets those from this place on.
    VersionRows {
        first: usize,
    },
}

/// Without what was typed.
impl fmt::Debug for OnNotes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Begin { .. } => "Begin",
            Self::Kind { .. } => "Kind",
            Self::Answer { .. } => "Answer",
            Self::Mark { .. } => "Mark",
            Self::Typed { .. } => "Typed",
            Self::Discard(_) => "Discard",
            Self::SheetClosed => "SheetClosed",
            Self::Saw(_) => "Saw",
            Self::Send => "Send",
            Self::TakeBack(_) => "TakeBack",
            Self::Delete(_) => "Delete",
            Self::TryNow => "TryNow",
            Self::OpenVersion { .. } => "OpenVersion",
            Self::CloseVersion => "CloseVersion",
            Self::VersionRows { .. } => "VersionRows",
        })
    }
}

/// A version of the document that is on the screen, as it lies on the phone. The page of the document says it, from inside the
/// core.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownText {
    /// The name of the finished file in the folder of documents.
    pub file: Arc<str>,
    /// The checksum of its bytes.
    pub version: Arc<str>,
    /// It's drawn as Markdown. Otherwise it stands there line by line.
    pub is_markdown: bool,
}

/// What a note is written on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Selected {
    /// Everything between two places on the screen, in either order.
    Between(Spot, Spot),
    /// The whole document.
    Whole,
}

/// What an earlier version is opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionShows {
    /// "As it was".
    AsItWas,
    /// "Changes since".
    Changes,
}

/// The content of [`View::Notes`](crate::View::Notes), or what has changed in it.
///
/// Whoever has the last state puts each part that is there into its place. A document can have hundreds of notes, and with
/// one more letter only one row comes.
#[derive(Clone, Debug, PartialEq)]
pub struct NotesNews {
    /// Each input on this page gives it back.
    pub number: PageNumber,
    /// Everything is in it. Whatever the screen had before is gone.
    pub is_whole: bool,
    /// Which document it is.
    pub opened: OpenedNotes,
    /// The few facts beside the notes.
    pub about: NotesAbout,
    /// The bar at the bottom.
    pub bar: Bar,
    /// The keys of all notes in their order, if it's another one. The number of a note on the screen is its place in it.
    pub order: Option<Vec<NoteKey>>,
    /// The notes that are new or others than before.
    pub rows: Vec<NoteRow>,
    /// The earlier versions for the strip, if they are others.
    pub versions: Option<Vec<Version>>,
}

/// Which document the notes are on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenedNotes {
    /// The review is being read.
    Looking,
    /// This one. The app opens it, unless it's the page that the person came from.
    On {
        /// The document.
        document: Document,
        /// The Fonso that gets the notes.
        fonso: Option<FonsoId>,
        /// The version that the last notes were sent on, if a review has said it.
        version: Option<Arc<str>>,
    },
    /// There is none.
    Cannot(CannotOpen),
}

/// The small facts of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotesAbout {
    /// Whether the version on the screen is ready for notes.
    pub text: TextIs,
    /// Whether notes can be written at all.
    pub takes: Takes,
    /// Whether the notes from before are known.
    pub earlier: Earlier,
    /// Whether what was typed is on the storage.
    pub kept: Kept,
    /// The copy of the document that is shown when the document itself isn't there any more.
    pub last_copy: Option<LastCopy>,
    /// The note at which a page begins that was opened from a review, for example by an alert that the Fonso has answered: the
    /// first one with something new. It's said once the answers are there, and stays the same as long as the page is open.
    pub begins_at: Option<NoteKey>,
    /// The note that [`OnNotes::Begin`] has begun last, by the id that the screen has given it: its sheet opens on the row with this key.
    /// The row can come a moment later.
    pub begun: Option<(DraftId, NoteKey)>,
    /// Why the last note wasn't begun. It's gone with the next one.
    pub not_begun: Option<(DraftId, NotBegun)>,
}

/// Whether the core has the version that is on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextIs {
    /// The page of the document isn't open, or its text isn't there yet.
    None,
    /// It's being read.
    Coming,
    /// It's this one, and the tints belong to it.
    Shown(Arc<str>),
    /// The file on the phone isn't what it was said to be, or it's no text.
    CannotRead,
}

/// One note, and where the screen tints its passage.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteRow {
    /// The note.
    pub row: Arc<Row>,
    /// The parts of the drawn text that belong to its passage. Its number stands beside the first one. Empty when the
    /// passage isn't in this version.
    pub tint: Arc<[Marked]>,
}

/// The content of [`View::Version`](crate::View::Version). Always whole.
#[derive(Clone, Debug, PartialEq)]
pub struct VersionPage {
    /// The number of the page of notes that it lies over.
    pub number: PageNumber,
    /// The version. `None` when the sheet is closed.
    pub open: Option<OpenVersion>,
}

/// An earlier version that is open.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenVersion {
    /// Which one.
    pub version: Version,
    /// What it's opened for.
    pub shows: VersionShows,
    /// What there is of it.
    pub state: VersionIs,
}

/// What there is of an earlier version.
#[derive(Clone, Debug, PartialEq)]
pub enum VersionIs {
    /// It's being loaded or compared.
    Coming,
    /// There is no text, for this reason. The notes on it are in [`Version::notes`].
    Cannot {
        /// Why no copy can be shown.
        reason: CannotShow,
        /// Another attempt can have a different result.
        can_pass: bool,
    },
    /// Rows of it.
    Rows {
        /// So many there are in all.
        count: usize,
        /// Some of them, to be put at their place.
        window: RowWindow,
        /// The notes that were written on it, in the order of their numbers in the rows.
        notes: Vec<VersionNote>,
    },
    /// "Nothing changed since this version."
    Unchanged,
    /// "This file is too long to show line by line on the phone."
    TooLong {
        /// The notes that were written on it.
        notes: Vec<VersionNote>,
    },
}
