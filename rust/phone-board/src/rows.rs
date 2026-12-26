//! What comes out: the finished rows and the few facts beside them.

use std::sync::Arc;

use phone_merge::{FonsoId, Millis, QuestionId};
use phone_words::StyledText;

/// Something the Fonso wrote itself.
///
/// It's shown as it stands and never becomes a part of the app's own sentences unmarked. Everything else that comes out
/// of this crate is a code, a number or a moment, and the screen has the sentences for it. The text is shared, so a copy
/// costs nothing worth counting.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OwnWords(Arc<str>);

impl OwnWords {
    /// The words as the Fonso wrote them.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for OwnWords {
    fn from(text: String) -> Self {
        Self(text.into())
    }
}

/// A whole board for one moment, and for what the phone knows then. See [`Board::page`](crate::Board::page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The lanes in which something goes on, in the order in which they are read: first those that wait for the person,
    /// then those with something overdue, then the others, and in each group the one that changed last comes first.
    pub lanes: Vec<Lane>,
    /// The lanes in which nothing will happen for more than a day, in the same order.
    pub later: Vec<LaterLane>,
    /// How many lanes the computer sent that this version of the app can't read. The person has to be told, because
    /// each of them is a thread that may wait for them.
    pub unreadable_lanes: u32,
    /// The work that runs for [`lanes`](Self::lanes) now: work for workers first, then consults, then everything else.
    /// Work that belongs to several lanes counts once, and work for a lane in [`later`](Self::later) doesn't count.
    pub running: Vec<Running>,
    /// The next moment at which the page is another one although nothing has happened. It's always later than the moment
    /// this page was made for, and until then the page stays the same. `None` if time alone changes nothing any more.
    pub changes_at: Option<Millis>,
}

/// One thread that the Fonso works on, with everything that a screen shows of it, open or folded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lane {
    /// Its id. No other lane of the board has the same.
    pub id: Arc<str>,
    /// Its title.
    pub title: OwnWords,
    /// What the Fonso says about where it stands, with the links in it.
    pub status: Option<Arc<StyledText>>,
    /// When it last changed. `None` if the computer didn't say it readably.
    pub changed_at: Option<Millis>,
    /// Whether it's open until the person folds it.
    pub starts_open: bool,
    /// Whether one of its items waits for the person. An item that waits for a question which they have
    /// [put off](Parked) doesn't count.
    pub waits_for_you: bool,
    /// How many of its items are overdue. An item that is late and waits for the person counts as well, although its
    /// bead says only the latter.
    pub overdue: u32,
    /// How many of its items are finished. They are the first ones in [`items`](Self::items).
    pub finished: u32,
    /// How many of its items can't be read by this version of the app. They aren't in [`items`](Self::items), and nobody
    /// knows whether they are finished.
    pub unreadable_items: u32,
    /// The work that runs for it now, in the order of [`Page::running`].
    pub running: Arc<[Running]>,
    /// The finished items first, then the others, both in the order of the board.
    pub items: Arc<[Item]>,
}

/// A lane that has time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaterLane {
    /// The lane.
    pub lane: Lane,
    /// The earliest moment for which something in it is announced.
    pub next: Millis,
}

/// One step of a thread.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Its id. No other item of the lane has the same.
    pub id: Arc<str>,
    /// What it's about, with the links in it. They are the Fonso's own words, as [`OwnWords`] are.
    pub text: Arc<StyledText>,
    /// How it stands.
    pub bead: Bead,
    /// The one line below it.
    pub meta: Meta,
    /// What the wait in [`meta`](Self::meta) waits for in the end, if that is something else than it says itself.
    pub chain_end: Option<ChainEnd>,
    /// What the Fonso wants to do afterwards. A finished item has none here.
    pub follow_up: Option<Arc<StyledText>>,
}

/// How an item stands. Of all that apply, it's the one that comes first here, except [`Unknown`](Self::Unknown): what
/// this version of the app doesn't know can still wait for the person or be overdue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bead {
    /// Finished.
    Done,
    /// Only the person can bring it on.
    WaitsForYou,
    /// Its time is over.
    Overdue,
    /// In work.
    Active,
    /// It waits for something or somebody else than the person, or for a question that the person has put off.
    WaitsForOther,
    /// Not begun.
    Pending,
    /// Not finished, and this version of the app can't say more: it doesn't know the item's state, or can't read what
    /// the item waits for, which could be the person.
    Unknown,
}

/// The line below an item. It says one thing, the most important one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Meta {
    /// It waits.
    Waits {
        /// For whom or what.
        target: Target,
        /// Since when.
        since: Option<Millis>,
    },
    /// The item still names a wait, but there is nothing left to wait for. It stays like that until the Fonso clears it.
    WaitEnded {
        /// For whom or what it waited.
        target: Target,
        /// Since when that is over.
        since: Option<Millis>,
        /// What it waited for was taken away and not finished.
        removed: bool,
    },
    /// It should be finished at a certain moment.
    Due {
        /// The moment.
        at: Millis,
        /// The moment is over.
        overdue: bool,
    },
    /// When it last changed.
    ChangedAt(Millis),
    /// Nothing. Always so for a finished item.
    Nothing,
}

/// For whom or what an item waits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// For the person's answer.
    YourAnswer {
        /// The question, if the wait names one. A tap can open it.
        question: Option<QuestionId>,
        /// The person has put the question off, so nothing is needed from them now. Never for a wait that has ended.
        parked: Option<Parked>,
    },
    /// For something outside, in the Fonso's own words.
    Described(OwnWords),
    /// For something outside, and the Fonso hasn't said what.
    Outside,
    /// For another Fonso, or one of its items.
    Fonso(WhichFonso),
    /// For work that was given to a worker.
    Worker,
    /// For a consult.
    Consult,
    /// For an automatic check of code.
    Ci,
    /// For a certain time.
    Timer,
    /// For something on GitHub.
    GitHub,
    /// For something in a Git repository.
    Git,
    /// For something with a file.
    File,
    /// For an automatic watcher of another kind.
    Watcher,
}

/// A question that the person has put off: "answer later". It's still open, and the Fonso still waits for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parked {
    /// Since when. `None` if the computer didn't say it readably, and it's put off all the same.
    pub since: Option<Millis>,
}

/// Another Fonso, as far as it's known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhichFonso {
    /// Its id, for its picture. Never to be shown itself.
    pub id: Option<FonsoId>,
    /// Its name. `None` if neither the board nor the phone knows one. It's never an id.
    pub name: Option<Arc<str>>,
}

/// What stands at the end of a chain: the item waits for something that waits itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainEnd {
    /// For what the last one of the chain waits.
    pub target: ChainTarget,
    /// Since when it does.
    pub since: Option<Millis>,
}

/// What a chain can end at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChainTarget {
    /// An open question to the person.
    Question {
        /// The question.
        question: QuestionId,
        /// As in [`Target::YourAnswer`].
        parked: Option<Parked>,
    },
    /// A Fonso.
    Fonso(WhichFonso),
}

/// Work of one kind that runs now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Running {
    /// The kind.
    pub kind: WorkKind,
    /// How many.
    pub count: u32,
}

/// What kind of work was given away.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorkKind {
    /// Work for a worker.
    Worker,
    /// A consult.
    Consult,
    /// Something that this version of the app has no name for, in the computer's word.
    Other(Arc<str>),
}
