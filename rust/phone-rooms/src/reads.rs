//! How far the person has read each room, and the numbers of the list until the computer knows it, too.

use std::collections::HashMap;

use phone_merge::{ComputerKey, RoomId};
use serde::Serialize;

use crate::{
    facts::RoomFacts,
    json::{Members, Unexpected},
    room::ReadTo,
};

/// The call that tells a computer how far the person has read. It's owed: it goes out some time, and a later one for the same
/// room takes its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkRead {
    /// The room.
    pub room: RoomId,
    /// The number of the last event that was read.
    pub through: u64,
}

impl MarkRead {
    /// The operation of the service `prefrontal`.
    pub const OPERATION: &'static str = "rooms.mark_read";

    /// The parameters: the text of a JSON object.
    pub fn params(&self) -> String {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Params<'a> {
            room_id: &'a str,
            through_seq: u64,
        }
        let params = Params {
            room_id: self.room.as_str(),
            through_seq: self.through,
        };
        // A text and a number can always be written.
        serde_json::to_string(&params).unwrap_or_default()
    }
}

/// What the person has read while the app runs, for all rooms.
#[derive(Clone, Debug, Default)]
pub struct Reads(HashMap<RoomId, State>);

#[derive(Clone, Debug)]
struct State {
    through: u64,
    /// Until the computer has said something newer.
    shown: Option<Shown>,
    /// The computer that has heard it last, and how far the room went there at that moment.
    told: (ComputerKey, u64),
    /// That computer has taken less than what was read, because it had less.
    is_short: bool,
}

#[derive(Clone, Copy, Debug)]
struct Shown {
    /// What the computer's row said when the person read on: unread posts, and those that name the person.
    row: (u64, u64),
    /// What stands there instead.
    instead: (u64, u64),
    /// How far the room went then. Once it goes further, there is something that nobody has read.
    head: u64,
    /// The computer knows how far the person has read.
    is_answered: bool,
}

impl Reads {
    /// The person has read a room up to here. Gives the call to send, or `None` if they had read as far already: it only
    /// goes up.
    ///
    /// `row` is the room's row as the list has it from the computer. Its numbers change with this at once.
    pub fn seen(&mut self, read: ReadTo, row: Option<&RoomFacts>) -> Option<MarkRead> {
        let ReadTo {
            room,
            computer,
            through,
            head,
            left,
        } = read;
        // If the room ends before what was read, that was in a log which nobody serves any more. Held against the new one,
        // it would keep the room unread until the app starts anew.
        let before = (self.0.get(&room)).filter(|it| head.is_none_or(|head| it.through <= head));
        if through == 0 || before.is_some_and(|before| before.through >= through) {
            return None;
        }
        let row = row.and_then(numbers);
        let shown = match (row, left) {
            (Some(row), Some(left)) => Some(Shown {
                row,
                // Reading can't make them more. If it seems so, the list hasn't heard of the newest posts yet.
                instead: (left.0.min(row.0), left.1.min(row.1)),
                head: head.unwrap_or(0),
                is_answered: false,
            }),
            // Nobody can say how many are left. So the numbers wait for the computer.
            _ => None,
        };
        let state = State {
            through,
            shown,
            told: (computer, head.unwrap_or(0)),
            is_short: false,
        };
        self.0.insert(room.clone(), state);
        Some(MarkRead { room, through })
    }

    /// The list has a row of this room, with this computer and this [`head_seq`](phone_merge::RoomRow::head_seq). Gives the
    /// call to send once more, if the last one has said too little.
    ///
    /// A computer takes no more than it has. If it lagged behind when it heard how far the person had read, it has noted less.
    /// So it hears it again as soon as it has come far enough, and so does another one that serves the room now. Each head of a
    /// computer leads to one call at most, or one that always answers less would be told for ever.
    pub fn tell_again(
        &mut self,
        room: &RoomId,
        computer: &ComputerKey,
        head: u64,
    ) -> Option<MarkRead> {
        let state = self.0.get_mut(room).filter(|state| state.is_short)?;
        let (told, told_head) = &state.told;
        let has_come = head >= state.through && head != *told_head;
        if told == computer && !has_come {
            return None;
        }
        state.told = (computer.clone(), head);
        state.is_short = false;
        Some(MarkRead {
            room: room.clone(),
            through: state.through,
        })
    }

    /// The computer has answered a [`MarkRead`]. Its numbers are shown from now on, until its list says something new.
    ///
    /// # Errors
    ///
    /// [`Unexpected`] if the answer can't be read. The numbers then stay until the list says something new.
    pub fn answered(&mut self, answer: &[u8]) -> Result<(), Unexpected> {
        let answer = Members::of_answer(answer)?;
        let room =
            (answer.text("roomId")).ok_or_else(|| Unexpected::new("no `roomId` in the answer"))?;
        let Some(state) = self.0.get_mut(&RoomId::from(room)) else {
            return Ok(());
        };
        let read = answer.number("readSeq");
        let is_to_the_last = read.is_some_and(|through| through >= state.through);
        state.is_short = read.is_some() && !is_to_the_last;
        let unread = answer.number("unreadCount");
        if let (true, Some(unread), Some(shown)) = (is_to_the_last, unread, &mut state.shown) {
            let names_person = answer.number("mentionCount").unwrap_or(0);
            shown.instead = (unread, names_person);
            shown.is_answered = true;
        }
        Ok(())
    }

    /// The computer has refused it for good. Its numbers count again, and reading the same post once more gives the call
    /// again.
    pub fn refused(&mut self, room: &RoomId) {
        self.0.remove(room);
    }

    /// This computer isn't paired any more. How far the person had read the rooms that it served is forgotten, because it may
    /// never have heard of it: the numbers of the computer that serves such a room now count again, and reading the same post
    /// once more gives the call for that one.
    pub fn is_gone(&mut self, computer: &ComputerKey) {
        self.0.retain(|_, state| state.told.0 != *computer);
    }

    /// How many posts of a room are unread, and how many of those name the person, as the list shows them now. `None` where
    /// the computer doesn't count.
    ///
    /// `head` is the row's [`head_seq`](phone_merge::RoomRow::head_seq), 0 if the computer doesn't say. The numbers alone can't
    /// tell an old row from a new one: after one post that was read and one that wasn't, it's "1" both times.
    pub fn numbers(&self, room: &RoomId, row: &RoomFacts, head: u64) -> (Option<u64>, Option<u64>) {
        let shown = self.0.get(room).and_then(|state| state.shown);
        let Some((shown, now)) = shown.zip(numbers(row)) else {
            return (row.unread, row.names_person);
        };
        // Without a head nobody can say whether something is new. A number too many is better than a post that nobody hears of.
        if shown.is_answered && (head == 0 || head > shown.head) {
            return (row.unread, row.names_person);
        }
        let new = (now.0.checked_sub(shown.row.0)).zip(now.1.checked_sub(shown.row.1));
        match new {
            // Either nothing new, or posts that came before the computer has heard how far the person had read. It counts
            // them on top of those that the person has read.
            Some(new) if new == (0, 0) || !shown.is_answered => {
                (Some(shown.instead.0 + new.0), Some(shown.instead.1 + new.1))
            }
            _ => (row.unread, row.names_person),
        }
    }
}

fn numbers(row: &RoomFacts) -> Option<(u64, u64)> {
    Some((row.unread?, row.names_person.unwrap_or(0)))
}
