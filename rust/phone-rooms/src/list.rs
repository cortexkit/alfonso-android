//! The rows of the list of rooms.

use std::{cmp::Reverse, collections::HashSet, sync::Arc};

use phone_merge::{Carried, ComputerKey, Keyed, Millis, RoomId};

use crate::{
    facts::{Fault, Making, RoomFacts, RoomKind, RoomState},
    reads::Reads,
};

/// The list of rooms as it's shown now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoomList {
    /// Rooms that the person has made and that don't exist yet, or never will. They stand on top.
    pub making: Vec<Making>,
    /// The channels, the one in which something happened last first, and those without a time last. Rooms of a kind that
    /// this version doesn't know are among them.
    pub channels: Vec<ListedRoom>,
    /// The meetings, in the same order.
    pub meetings: Vec<ListedRoom>,
    /// The channels and meetings that have ended, in the same order. They stand behind a tap.
    pub ended: Vec<ListedRoom>,
    /// The menu has a dot at "Rooms", because something names the person, in an ended room, too.
    pub has_dot: bool,
}

/// A row of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedRoom {
    /// The room.
    pub room: RoomId,
    /// The computer that serves it.
    pub computer: ComputerKey,
    /// When that computer has answered last, if it's silent.
    pub silent_since: Option<Millis>,
    /// The room's title.
    pub title: Option<Arc<str>>,
    /// What kind of room it is.
    pub kind: RoomKind,
    /// How it stands.
    pub state: RoomState,
    /// When something last happened in it.
    pub at: Option<Millis>,
    /// How many members the computer reported, including zero. `None` if it didn't say.
    pub member_count: Option<u64>,
    /// How many unread posts name the person. `None` for none, and where the computer doesn't count them.
    pub names_you: Option<Count>,
    /// How many posts are unread, those that name the person among them.
    pub unread: Option<Count>,
    /// Why it doesn't come together with its copies on the other computers. That has a line of its own.
    pub fault: Option<Fault>,
    /// Whether the person may post there now. `None` if the computer didn't say it readably.
    pub can_post: Option<bool>,
}

impl Keyed for ListedRoom {
    type Key = RoomId;
    fn key(&self) -> &RoomId {
        &self.room
    }
}

/// A number in a small badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Count {
    /// So many, from 1 to 99.
    Exactly(u8),
    /// "99+".
    Over99,
}

impl Count {
    /// `None` for 0.
    fn of(number: u64) -> Option<Self> {
        match u8::try_from(number) {
            Ok(0) => None,
            Ok(number) if number <= 99 => Some(Self::Exactly(number)),
            _ => Some(Self::Over99),
        }
    }
}

impl RoomList {
    /// Makes the list. `rooms` is what `phone-merge` has made of the lists of all computers, `making` what they say about
    /// rooms that are being made, and `reads` what the person has read since.
    pub fn new<C: Carried<Room = Arc<RoomFacts>>>(
        rooms: &[phone_merge::RoomRow<C>],
        making: &[Making],
        reads: &Reads,
    ) -> Self {
        let mut list = Self::default();
        // A room that exists isn't being made any more, whichever computer hasn't heard of it yet.
        let mut known: HashSet<&RoomId> = rooms.iter().map(|room| &room.room).collect();
        list.making = (making.iter())
            .filter(|making| known.insert(&making.room))
            .cloned()
            .collect();
        for room in rooms {
            let facts = &room.carry;
            let (unread, names_you) = reads.numbers(&room.room, facts, room.head_seq);
            let row = ListedRoom {
                room: room.room.clone(),
                computer: room.computer.clone(),
                silent_since: room.silent_since,
                title: facts.about.title.clone(),
                kind: facts.about.kind,
                state: facts.about.state,
                at: room.last_activity,
                member_count: facts.member_count,
                names_you: names_you.and_then(Count::of),
                unread: unread.and_then(Count::of),
                fault: facts.about.fault,
                can_post: facts.can_post,
            };
            list.has_dot |= row.names_you.is_some();
            let part = if row.state.has_ended() {
                &mut list.ended
            } else if row.kind == RoomKind::Meeting {
                &mut list.meetings
            } else {
                &mut list.channels
            };
            part.push(row);
        }
        for part in [&mut list.channels, &mut list.meetings, &mut list.ended] {
            // `None` is less than any moment. At the same moment the order of the merge stays.
            part.sort_by_key(|row| Reverse(row.at));
        }
        list
    }
}
