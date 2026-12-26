//! What goes in and what comes out.

use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_views::{Face, Mood, Picture};

use crate::sizes::{Sizes, Use};

/// The name of a finished picture's file, without a folder.
pub type FileName = Arc<str>;

/// What a genome is known by. It stands for the genome, its kind and its version together.
pub type Fingerprint = Arc<str>;

/// A Fonso's color: red, green and blue.
pub type Color = [u8; 3];

/// What a picture is drawn from. A copy shares the bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct Genome(Arc<Vec<u8>>);

impl From<Vec<u8>> for Genome {
    fn from(bytes: Vec<u8>) -> Self {
        Self(Arc::new(bytes))
    }
}

impl Deref for Genome {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0
    }
}

/// Its length only. Sixteen thousand numbers help nobody.
impl fmt::Debug for Genome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Genome({} bytes)", self.len())
    }
}

/// The body of an answer, as it came.
#[derive(Clone, PartialEq, Eq)]
pub struct Body(pub Vec<u8>);

/// Its length only.
impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Body({} bytes)", self.0.len())
    }
}

/// One call to a computer that asks for genomes, from [`Action::Look`] to [`Event::Looked`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LookId(pub(crate) u64);

/// A kind of picture that this version of the drawing library knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    /// Its name, as the computers call it, such as `creature.classic`.
    pub name: String,
    /// Its versions that can be drawn.
    pub versions: Vec<u32>,
}

/// How much is done for a want.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
    /// It's fetched and drawn if it isn't there. This is for what the person sees, or will see in a moment.
    Make,
    /// It's shown if it's there, and nothing is done for it. This is for all others that have a row, so that a quick
    /// swipe through a long dock shows the faces that lie on the disk.
    IfThere,
}

/// A row that shows the picture of a Fonso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Want {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Where the picture stands. A Fonso has one want for each place; of two, the first one counts.
    pub place: Use,
    /// The facts about its picture.
    pub picture: Arc<Picture>,
    /// How it looks now.
    pub mood: Mood,
    /// What is done for it.
    pub effort: Effort,
}

/// How a drawing has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// The file is there, whole and under its name.
    Written {
        /// The color of the genome, if it was worked out along with the picture.
        color: Option<Color>,
    },
    /// The picture couldn't be written, because the storage is full or has refused. Nothing is there under its name.
    NotWritten {
        /// The color of the genome, if it was worked out along with the picture.
        color: Option<Color>,
    },
    /// The library has refused, or it has panicked. The same input would give the same end, so it isn't tried again before
    /// the next start.
    CannotBeDrawn,
}

/// Something that has happened.
///
/// An event about something that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// All rows that show a picture. Those to [make](Effort::Make) come in this order. It's always the whole list, and the
    /// same one once more costs nothing worth counting.
    Wants(Vec<Want>),
    /// The pictures have other sizes from now on, because the person has changed the size of what is on the screen.
    Sizes(Sizes),

    /// The computer answers, in a session that has just begun.
    Answers(ComputerKey),
    /// The computer doesn't answer any more, or its session is over. Everything that was asked in it is over, too.
    Silent(ComputerKey),
    /// The computer has another list of names than before.
    NamesChanged(ComputerKey),
    /// A call has ended: with this answer, or with `None` if it was refused, too slow or failed.
    Looked(LookId, Option<Body>),

    /// A genome that was made on this phone, see [`Creature`](crate::Creature). It's drawn like one that a computer has sent, and a
    /// want for it names no computer.
    Made(Fingerprint, Genome),
    /// The answer to [`Action::ReadGenome`]. `None` if the store doesn't have it or can't read it.
    GenomeRead(Fingerprint, Option<Genome>),
    /// The answer to [`Action::KeepGenome`]: whether it's in the store.
    GenomeKept(Fingerprint, bool),

    /// The answer to [`Action::Draw`].
    Drawn(FileName, Drawn),
    /// The answer to [`Action::FindColor`]. `None` if the library has refused or has panicked.
    ColorFound(Fingerprint, Option<Color>),
    /// Somebody wanted to read this file, and it isn't there any more or isn't a picture. Android may empty the folder
    /// whenever the phone is full.
    FileGone(FileName),

    /// The person wants the room back. Every file goes that no row shows just now. **The caller deletes all genomes of the store itself**
    /// before anything else is read or written there; here they only count as gone. The colors stay, because they are only in memory.
    Clear,

    /// The app is on the screen.
    Front,
    /// The app has left the screen.
    Back,
    /// Nothing but the time. To be sent when [`Pictures::wake_at`](crate::Pictures::wake_at) has come, after everything
    /// else that waits.
    Tick,
}

/// One call to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The service on the computer.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// What the library has to draw, and where it goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawing {
    /// The name that the file gets when it's whole.
    pub file: FileName,
    /// What it's drawn from.
    pub genome: Genome,
    /// The kind of the genome.
    pub kind: Arc<str>,
    /// The version of the kind.
    pub version: u32,
    /// How the Fonso looks.
    pub mood: Mood,
    /// The length of an edge.
    pub pixels: u32,
    /// With the shadow on the ground, or without it.
    pub shadow: bool,
    /// Whether the color of the genome has to be worked out along with it, because nobody knows it yet.
    pub with_color: bool,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// This row shows this from now on. Said only when it differs from before. A row that was never named here has nothing
    /// to show, and one whose want has gone gets an empty face, if it had another one.
    Show {
        /// The Fonso.
        fonso: FonsoId,
        /// Where the picture stands.
        place: Use,
        /// What to show.
        face: Face,
    },

    /// Ask a computer for genomes, beside everything else. Answered with [`Event::Looked`].
    Look {
        /// The number of this call.
        look: LookId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        call: Call,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },

    /// Read this genome from the store. Answered with [`Event::GenomeRead`].
    ReadGenome(Fingerprint),
    /// Write this genome into the store. Answered with [`Event::GenomeKept`].
    KeepGenome(Fingerprint, Genome),
    /// Write this color beside its genome. If the genome isn't in the store, there's nothing to do.
    KeepColor(Fingerprint, Color),
    /// Delete this genome and its color.
    DeleteGenome(Fingerprint),

    /// Draw this and write it. Answered with [`Event::Drawn`]. Nothing else is drawn before that.
    Draw(Drawing),
    /// Find out the color of a genome, without drawing. It's for the same thread as [`Draw`](Self::Draw), and nothing else
    /// is given to it before [`Event::ColorFound`].
    FindColor {
        /// What the genome is known by.
        fingerprint: Fingerprint,
        /// The genome.
        genome: Genome,
        /// The kind of the genome.
        kind: Arc<str>,
        /// The version of the kind.
        version: u32,
    },
    /// Delete these files. No row names one of them any more.
    DeleteFiles(Vec<FileName>),
}
