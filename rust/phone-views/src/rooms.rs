//! The list of rooms, and how far the person has read each of them.
//!
//! What a row means is decided in [`phone_rooms`]; here the rows of the computers come together with what the person has read
//! since, and become one page.

use std::{mem, sync::Arc};

use phone_merge::{ComputerKey, Keyed, RoomId, RoomRow};
use phone_rooms::{ListedRoom, Making, MarkRead, Reads, RoomList};

use crate::{
    computers::{ComputerName, Computers},
    facts::Facts,
    input::Reach,
    page::{ListChange, Page, Row},
};

/// What is new in the list of rooms.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomsNews {
    /// All rooms, those of one part together, in the order of [`RoomPart`].
    pub rooms: ListChange<RoomLine>,
    /// What stands beside them.
    pub facts: RoomListFacts,
}

/// One line of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomLine {
    /// In which part it stands.
    pub part: RoomPart,
    /// The room.
    pub room: RoomEntry,
    /// The computer that it's read from. `None` while only one is paired, because there is nothing to tell apart.
    pub computer: Option<Arc<ComputerName>>,
}

/// The parts of the list, from top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RoomPart {
    /// It's being made, or was refused.
    Making,
    /// Channels, and rooms of a kind that this version of the app doesn't know.
    Channels,
    /// Meetings.
    Meetings,
    /// Channels and meetings that have ended. They stand behind a tap.
    Ended,
}

/// A room in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomEntry {
    /// It doesn't exist yet, or never will. It can't be opened.
    Making(Making),
    /// A room.
    Room(ListedRoom),
}

impl Keyed for RoomLine {
    type Key = RoomId;
    fn key(&self) -> &RoomId {
        match &self.room {
            RoomEntry::Making(making) => &making.room,
            RoomEntry::Room(room) => &room.room,
        }
    }
}

impl Row for RoomLine {
    fn for_a_tap(&self) -> Self {
        self.clone()
    }
}

/// What stands beside the list of rooms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoomListFacts {
    /// Some computer has said which rooms it has, now or before the start of the app. Before that, an empty list doesn't say
    /// that there is none.
    pub is_read: bool,
    /// Every paired computer answers, and has said it since the start of the app. Only then an empty list means "no room".
    pub is_whole: bool,
    /// A paired computer answers, or is there in a moment. Otherwise no list is on its way, and whoever waits for the first one waits for a
    /// computer to come back.
    pub may_come: bool,
}

/// Everything about the list of rooms.
pub(crate) struct Rooms {
    page: Page<RoomLine, RoomListFacts>,
    reads: Reads,
    /// The rows of a computer, or what the person has read, are others than those that the page was made of.
    pub is_stale: bool,
    has_dot: bool,
}

impl Default for Rooms {
    fn default() -> Self {
        Self {
            page: Page::new(RoomListFacts::default()),
            reads: Reads::default(),
            is_stale: true,
            has_dot: false,
        }
    }
}

impl Rooms {
    /// Something in a room names the person, and they haven't read it.
    pub(crate) fn has_dot(&self) -> bool {
        self.has_dot
    }

    pub(crate) fn set_facts(&mut self, facts: RoomListFacts) {
        self.page.set_facts(facts);
    }

    /// The row of a room.
    pub(crate) fn listed(&self, id: &RoomId) -> Option<&ListedRoom> {
        self.page.rows().iter().find_map(|line| match &line.room {
            RoomEntry::Room(room) if room.room == *id => Some(room),
            _ => None,
        })
    }

    /// Makes the page anew if it has to be. `making` has what the computers say about rooms that are being made.
    pub(crate) fn make(
        &mut self,
        rooms: &[RoomRow<Facts>],
        making: impl Iterator<Item = Making>,
        computers: &Computers<'_>,
        facts: RoomListFacts,
    ) {
        self.page.set_facts(facts);
        if !mem::take(&mut self.is_stale) {
            return;
        }
        let list = RoomList::new(rooms, &making.collect::<Vec<_>>(), &self.reads);
        self.has_dot = list.has_dot;
        let name = |key: &ComputerKey| {
            let computer = computers.find(key).filter(|_| computers.are_several());
            computer.map(|computer| computer.name.clone())
        };
        let making = list.making.into_iter().map(|making| RoomLine {
            part: RoomPart::Making,
            computer: name(&making.computer),
            room: RoomEntry::Making(making),
        });
        let part = |part, rooms: Vec<ListedRoom>| rooms.into_iter().map(move |room| (part, room));
        let there = part(RoomPart::Channels, list.channels)
            .chain(part(RoomPart::Meetings, list.meetings))
            .chain(part(RoomPart::Ended, list.ended));
        let there = there.map(|(part, room)| RoomLine {
            part,
            computer: name(&room.computer),
            room: RoomEntry::Room(room),
        });
        self.page.set_rows(making.chain(there).collect());
    }

    /// How many posts of this room are unread, as the list shows it.
    pub(crate) fn unread(&self, row: &RoomRow<Facts>) -> Option<u64> {
        self.reads.numbers(&row.room, &row.carry, row.head_seq).0
    }

    /// The person has read a room up to here. Gives what its computer has to hear.
    pub(crate) fn seen(
        &mut self,
        read: phone_rooms::ReadTo,
        row: Option<&RoomRow<Facts>>,
    ) -> Option<MarkRead> {
        let mark = self.reads.seen(read, row.map(|row| &*row.carry))?;
        self.is_stale = true;
        Some(mark)
    }

    /// What computers have to hear once more, because they had less of a room than was read when they heard it first.
    pub(crate) fn tell_again(&mut self, rooms: &[RoomRow<Facts>]) -> Vec<(ComputerKey, MarkRead)> {
        let reads = &mut self.reads;
        let marks = rooms.iter().filter_map(|row| {
            let mark = reads.tell_again(&row.room, &row.computer, row.head_seq)?;
            Some((row.computer.clone(), mark))
        });
        marks.collect()
    }

    /// A computer has answered a [`MarkRead`]. One that can't be read says nothing, and then the numbers wait for the next
    /// list.
    pub(crate) fn is_told(&mut self, answer: &[u8]) {
        self.is_stale |= self.reads.answered(answer).is_ok();
    }

    /// A computer isn't paired any more.
    pub(crate) fn forget_computer(&mut self, computer: &ComputerKey) {
        self.reads.is_gone(computer);
        self.is_stale = true;
    }

    /// A computer has refused it.
    pub(crate) fn is_refused(&mut self, room: &RoomId) {
        self.reads.refused(room);
        self.is_stale = true;
    }

    pub(crate) fn has_news(&self) -> bool {
        self.page.has_news()
    }

    /// What is new, also if there is nothing: another part of the same page can have news.
    pub(crate) fn take(&mut self, revision: u64) -> RoomsNews {
        let (rooms, facts) = self.page.take_as(revision);
        RoomsNews { rooms, facts }
    }

    pub(crate) fn start_over(&mut self) {
        self.page.start_over();
    }

    /// See [`Views::compared`](crate::Views::compared).
    pub(crate) fn compared(&self) -> u64 {
        self.page.compared()
    }
}

/// Whether a computer that stands like this counts for "every computer has said it".
pub(crate) fn answers(reach: Reach) -> bool {
    reach == Reach::Answering
}
