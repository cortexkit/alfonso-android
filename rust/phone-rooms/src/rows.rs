//! What comes out for one room: the finished rows and the few facts beside them.

use std::sync::Arc;

use phone_merge::{FonsoId, Keyed, Millis, QuestionId};
use phone_words::Written;
use serde::{Deserialize, Serialize};

use crate::{
    event::as_text,
    facts::{Fault, HubTrouble, RoomKind, RoomState},
    text::Words,
};

/// One room as it's shown now. See [`Room::page`](crate::Room::page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The room's title.
    pub title: Option<Arc<str>>,
    /// What kind of room it is. Unknown until the room was read for the first time; the list knows it before.
    pub kind: RoomKind,
    /// How it stands. The same holds for this.
    pub state: RoomState,
    /// Why it doesn't come together with its copies on the other computers.
    pub fault: Option<Fault>,
    /// Why the hub can't be reached for the moment. Only rooms that several computers share have this.
    pub hub: Option<HubTrouble>,
    /// The name that the room has for the person. Their own posts and quotes can stand under it.
    pub person: Option<Arc<str>>,
    /// Whether the person may post now, and agree to a post. `None` while no computer has said it.
    pub can_post: Option<bool>,
    /// The rows, the oldest first.
    pub rows: Vec<Row>,
    /// A reading has said that there is nothing to show. Without rows and without this, the room is still being read.
    pub is_empty: bool,
    /// The computer has newer events than the last row, and they are on their way.
    pub is_behind: bool,
}

/// One row. Each event has a row of its own, also when several look like one group: a group in one row could be taller than
/// several screens. Only quiet lines of the same kind stand together in one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// What the row is known by. It never changes, and no other row of the room has the same.
    pub key: RowKey,
    /// The moment of the event, for the line of a new day above it, which only the screen can draw: a day begins at another
    /// moment in each time zone. The line "New" has the moment of the post below it. `None` for a gap, and if the computer
    /// didn't say it readably.
    pub at: Option<Millis>,
    /// The number of the newest event that this row shows, for [`Room::read_to`](crate::Room::read_to). `None` for a gap
    /// and for the line "New".
    pub seq: Option<u64>,
    /// What it shows.
    pub what: Shown,
}

impl Keyed for Row {
    type Key = RowKey;
    fn key(&self) -> &RowKey {
        &self.key
    }
}

/// What a [`Row`] is known by.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RowKey {
    /// An event, by its number. For several in one line it's the first one.
    Event(u64),
    /// A post of the person, by the id of their command. The post had the same key while it was still on its way, so its row
    /// stays when it arrives.
    Sent(Arc<str>),
    /// Posts that aren't here, by the number of the last one held before them. 0 is the room's beginning.
    Gap(u64),
    /// The line "New".
    New,
}

/// What a row shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// A post.
    Post(Box<PostRow>),
    /// One quiet line.
    Happened(Happened),
    /// A post or something else that this version can't read. The person is told that something stands here.
    Unreadable {
        /// Whose it is, as far as that can be read.
        author: Author,
    },
    /// "Earlier posts": there may be more here, and the phone hasn't read them. [`Room::older`](crate::Room::older) does.
    Gap {
        /// They are being read or will be next.
        is_coming: bool,
    },
    /// Everything below is what the person hadn't read when they opened the room. It never moves.
    New,
}

/// A post.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostRow {
    /// Its number, which names it in an answer or an agreement.
    pub seq: u64,
    /// Its id, the same on every computer. A post that is still on its way has it, too.
    pub event_id: Option<Arc<str>>,
    /// The id of the person's command, only for their own posts. The phone's own record of the post has the same.
    pub send_id: Option<Arc<str>>,
    /// Who wrote it.
    pub author: Author,
    /// It's the first of its group. Then the face, the name and, except for the person's own, the time stand above it. Once
    /// a post was the first one, it stays that.
    pub begins: bool,
    /// It's the last of its group. The person's own posts have the time below it.
    pub ends: bool,
    /// What it says, as its author wrote it. Empty if it says nothing.
    pub words: Words,
    /// The same as it's drawn. Making the page again doesn't make it again.
    pub written: Arc<Written>,
    /// The words go on, and are too many to be shown.
    pub is_cut: bool,
    /// It names the person. A post to everybody doesn't.
    pub names_you: bool,
    /// It woke everybody whom it names.
    pub is_urgent: bool,
    /// The post that it answers, unless that one stands directly above.
    pub answers: Option<Answers>,
    /// The person's own words that it quotes. The computer has checked each of them against its own records, so they can
    /// be shown as the person's.
    pub quotes: Arc<[Quote]>,
    /// How many more quotes it has that this version can't read.
    pub unreadable_quotes: u32,
    /// Who agreed, each of them once, in the order in which they did.
    pub agreed: Vec<Agreement>,
    /// The person has agreed.
    pub you_agreed: bool,
}

/// The session in which a post was written, and the machine on which that was then. A file that the post names is there, wherever its author
/// is by now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrittenIn<'a> {
    /// The id of the machine, as the computers name each other.
    pub machine: &'a str,
    /// The program that ran the author. Empty if the post doesn't say it.
    pub harness: &'a str,
    /// Its session there.
    pub session: &'a str,
}

/// Somebody in the room.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Author {
    /// Who it is.
    pub who: Who,
    /// The name to show. `None` if nobody knows one. It's never an id.
    pub name: Option<Arc<str>>,
}

/// Who somebody in a room is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    /// The person, from whichever device.
    You,
    /// Somebody else.
    Member {
        /// The Fonso, for its face, if the room says which one it is.
        fonso: Option<FonsoId>,
    },
    /// Nobody: the room itself did it.
    Room,
    /// The computer didn't say it readably.
    Unknown,
}

/// The post that another one answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answers {
    /// Its number. [`Room::go_to`](crate::Room::go_to) leads there.
    pub seq: u64,
    /// What is known of it.
    pub post: Answered,
}

/// What is known of a post that is answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answered {
    /// It's here.
    Here {
        /// Who wrote it.
        author: Author,
        /// Its beginning on one line, at most 90 characters.
        beginning: Arc<str>,
    },
    /// It's older than what is held, or in a gap. A tap fetches it.
    NotHere,
    /// There is no post under this number, or none that can be read.
    Gone,
}

/// The person's own words in a post, from the records of the computer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quote {
    /// They answered a question.
    Answer {
        /// The question. A tap can open it.
        #[serde(with = "as_text")]
        question_id: Option<QuestionId>,
        /// Its words.
        question: Option<Arc<str>>,
        /// The answer. For a form it's a list that the computer made of all answers.
        answer: Arc<str>,
        /// The answers to a form, one by one. Empty for other questions.
        form: Arc<[FormAnswer]>,
        /// When.
        at: Option<Millis>,
        /// Where, if the computer has recorded it in a word that this version knows.
        channel: Option<Channel>,
    },
    /// They asked back or explained something, and that is no answer.
    Clarification {
        /// The question it's about.
        #[serde(with = "as_text")]
        question_id: Option<QuestionId>,
        /// Its words.
        question: Option<Arc<str>>,
        /// What they said.
        words: Arc<str>,
        /// When.
        at: Option<Millis>,
        /// Where, as in [`Answer`](Self::Answer).
        channel: Option<Channel>,
    },
    /// They wrote it in a chat.
    Message {
        /// What they wrote.
        words: Arc<str>,
    },
}

/// The answer to one question of a form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormAnswer {
    /// The question's title.
    pub title: Arc<str>,
    /// What stands below the title.
    pub subtitle: Option<Arc<str>>,
    /// The choices that the person took. `None` if they wrote something themselves: that stands only in the common
    /// [`answer`](Quote::Answer::answer).
    pub chosen: Option<Arc<[Arc<str>]>>,
}

/// Where the person said something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    /// On the phone.
    Phone,
    /// In the app on a computer.
    Desktop,
    /// In one of the apps, and nobody has recorded in which.
    Apps,
}

/// Somebody agreed to a post.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agreement {
    /// Who.
    pub author: Author,
    /// What they added.
    pub note: Option<Arc<str>>,
    /// When.
    pub at: Option<Millis>,
}

/// What a quiet line says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Happened {
    /// They came in.
    Came(Names),
    /// Somebody invited others.
    Invited {
        /// Who did.
        by: Author,
        /// Whom.
        whom: Names,
    },
    /// They went.
    Left(Names),
    /// The person has taken them out of the room.
    Removed(Names),
    /// The meeting began.
    Began,
    /// The room was ended.
    Ended(Author),
    /// The meeting was called off.
    Cancelled(Author),
    /// Somebody agreed, and not to one post.
    Agreed(Agreement),
}

/// Several people in one line, each of them once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// The first ones.
    pub first: Vec<Author>,
    /// How many there are beside them.
    pub others: u32,
}
