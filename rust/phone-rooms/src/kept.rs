//! What is kept of a room on the disk: its newest events, who is in it, and what it is. The caller stores the bytes.
//!
//! It's a page to look at until the computer has answered, and saves reading it again. So it holds nothing that isn't on the
//! computer, and whatever is wrong with it, an empty room is as good.

use std::sync::Arc;

use phone_merge::RoomId;
use serde::{Deserialize, Serialize};

use crate::{answer::Member, event::Event, facts::About, room::Room};

/// Raised when an older version of the app couldn't read what this one writes, or the other way round.
const VERSION: u32 = 2;

const EVENTS: usize = 50;

/// Ten rooms are kept, and the file that they share has other things to hold.
const BYTES: usize = 128_000;

/// If the members take more than this, only those are kept whose names the page needs.
const BYTES_OF_MEMBERS: usize = 32_000;

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Kept {
    version: u32,
    room: String,
    pub computer: String,
    pub about: About,
    pub can_post: Option<bool>,
    pub has_all_members: bool,
    pub members: Arc<[Member]>,
    /// The events have every number after this one up to `through`, or it has none.
    pub after: u64,
    pub through: u64,
    pub events: Vec<Event>,
}

pub(crate) fn write(room: &Room) -> Option<Vec<u8>> {
    let (first, through) = room.spans.last()?;
    let events = room
        .events
        .range(first..=through)
        .map(|(_, held)| &held.event);
    let newest: Vec<&Event> = events.rev().take(EVENTS).collect();
    let mut kept = Kept {
        version: VERSION,
        room: room.room.as_str().to_owned(),
        computer: room.computer.as_str().to_owned(),
        about: room.about.clone(),
        can_post: room.can_post,
        has_all_members: room.knows_all_members(),
        members: room.roster.members.clone(),
        after: first - 1,
        through,
        events: Vec::new(),
    };
    if serde_json::to_vec(&kept.members).ok()?.len() > BYTES_OF_MEMBERS {
        kept.members = room.roster.named_by(newest.iter().copied());
        kept.has_all_members = false;
    }
    let mut left = BYTES.checked_sub(serde_json::to_vec(&kept).ok()?.len())?;
    let mut taken = Vec::with_capacity(newest.len());
    for event in newest {
        // One more for the comma.
        let bytes = serde_json::to_vec(event).ok()?.len() + 1;
        match left.checked_sub(bytes) {
            Some(rest) => left = rest,
            None => break,
        }
        taken.push(event.clone());
    }
    taken.reverse();
    let is_whole = taken.len() == room.events.range(first..=through).count();
    if !is_whole {
        // What lies before the oldest one that is kept is as if it had never been read.
        kept.after = taken.first()?.seq - 1;
    }
    kept.events = taken;
    serde_json::to_vec(&kept).ok()
}

pub(crate) fn read(bytes: &[u8], room: &RoomId) -> Option<Kept> {
    if bytes.len() > BYTES {
        return None;
    }
    let kept: Kept = serde_json::from_slice(bytes).ok()?;
    let mut before = kept.after;
    let is_in_order = kept.events.iter().all(|event| {
        let comes_after = event.seq > before;
        before = event.seq;
        comes_after
    });
    let is_right = kept.version == VERSION
        && kept.room == room.as_str()
        && kept.after < kept.through
        && before <= kept.through
        && is_in_order;
    is_right.then_some(kept)
}
