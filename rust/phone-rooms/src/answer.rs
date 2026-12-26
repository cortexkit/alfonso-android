//! What an answer of `rooms.read_for_user` and a notice of `rooms.posts_watch` say.

use std::{collections::HashSet, sync::Arc};

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    event::{Address, Event},
    facts::{About, HubTrouble, each},
    json::{Members, Unexpected},
    open::{RoomPending, Rsvp},
    text,
};

/// The most members of a room that are held. Beyond them, names come only from the phone and from the posts themselves.
const MEMBERS: usize = 1_000;

/// A program, and a session in it.
type Session = (Arc<str>, Arc<str>);

/// What answers and notices have in common.
#[derive(Clone, Debug)]
pub(crate) struct Standing {
    pub can_post: Option<bool>,
    /// What waits there of the person's changes, or was refused. Never left as it was either.
    pub pending: Arc<[RoomPending]>,
    /// Never left as it was: a computer that says nothing about the hub says that nothing is wrong.
    pub hub: Option<HubTrouble>,
}

/// An answer of `rooms.read_for_user`.
#[derive(Debug)]
pub(crate) struct Answer {
    pub sent: Sent,
    pub standing: Standing,
    pub head: u64,
    pub about: About,
    pub members: Option<Arc<[Member]>>,
}

/// The events of an answer or a notice, in the order of their numbers.
#[derive(Debug)]
pub(crate) struct Sent {
    pub events: Vec<Event>,
    /// Up to where the computer says that this goes.
    pub served: Option<u64>,
}

/// A notice of `rooms.posts_watch`.
#[derive(Debug)]
pub(crate) enum Notice {
    Changes(Sent, Standing),
    /// Something that the notice doesn't bring itself. The number is the last one that has to be read.
    Resync(u64),
    /// Something of a later version that names no number.
    Nothing,
}

/// Somebody in the room.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Member {
    pub address: Address,
    pub name: Option<Arc<str>>,
    pub is_chair: bool,
    pub rsvp: Rsvp,
    /// They have come and haven't left. Whoever has left stays a member.
    pub is_present: bool,
}

impl Answer {
    /// `after` is the number after which the question asked.
    pub(crate) fn read(bytes: &[u8], after: u64) -> Result<Self, Unexpected> {
        let from = Members::of_answer(bytes)?;
        let snapshot = (from.object("snapshot"))
            .ok_or_else(|| Unexpected::new("no `snapshot` in the answer"))?;
        let head = (snapshot.number("headSeq"))
            .ok_or_else(|| Unexpected::new("no `headSeq` in the snapshot"))?;
        let room = snapshot.object("room");
        let present = (snapshot.list("enteredMembers"))
            .map(|present| each(Some(present), |one| Address::read(&one)).0)
            .map(|present| (present.into_iter()).map(|one| (one.harness, one.session)))
            .map(HashSet::from_iter);
        Ok(Self {
            sent: Sent::read(&from, after)?,
            standing: Standing::read(&from),
            head,
            about: room.map(|room| About::read(&room)).unwrap_or_default(),
            members: (snapshot.list("members")).map(|mut members| {
                members.truncate(MEMBERS);
                let read = |member| Member::read(&member, present.as_ref());
                each(Some(members), read).0.into()
            }),
        })
    }
}

impl Notice {
    pub(crate) fn read(bytes: &[u8], after: u64) -> Result<Self, Unexpected> {
        let from = Members::of_answer(bytes)?;
        if from.text("kind").as_deref() == Some("changes") {
            return Ok(Self::Changes(
                Sent::read(&from, after)?,
                Standing::read(&from),
            ));
        }
        Ok(from.number("servedSeq").map_or(Self::Nothing, Self::Resync))
    }
}

impl Standing {
    fn read(from: &Members<'_>) -> Self {
        Self {
            can_post: from.truth("canPost"),
            pending: RoomPending::read_all(from),
            hub: from.has("hub").then(|| {
                let state = from.object("hub").and_then(|hub| hub.text("state"));
                HubTrouble::from_word(state.as_deref())
            }),
        }
    }
}

impl Sent {
    fn read(from: &Members<'_>, after: u64) -> Result<Self, Unexpected> {
        let events = (from.list("events"))
            .ok_or_else(|| Unexpected::new("the list `events` is missing or not a list"))?;
        Ok(Self {
            events: numbered(events, after),
            served: from.number("servedSeq"),
        })
    }

    /// The number of the last event, or 0.
    pub(crate) fn last(&self) -> u64 {
        self.events.last().map_or(0, |event| event.seq)
    }

    /// The highest number that this surely goes up to, or `None` without events: the computers then name none, or one that
    /// says nothing.
    pub(crate) fn through(&self) -> Option<u64> {
        let last = self.events.last()?.seq;
        Some(self.served.map_or(last, |served| served.max(last)))
    }
}

/// Reads the events after `after`. One without a readable number gets the one behind its neighbour before it, so that it
/// leaves a row and not a hole that is asked for again and again.
fn numbered(all: Vec<&RawValue>, after: u64) -> Vec<Event> {
    let read: Vec<(Option<u64>, Event)> = all.into_iter().map(Event::read).collect();
    let mut events: Vec<Event> = Vec::with_capacity(read.len());
    let mut before = after;
    for (seq, mut event) in read {
        event.seq = seq.unwrap_or(before + 1);
        before = event.seq.max(before);
        events.push(event);
    }
    // The first one of a number counts, and one that has its own number comes before one that got it.
    let mut taken: Vec<Event> = Vec::with_capacity(events.len());
    events.sort_by_key(|event| (event.seq, event.id.is_none()));
    for event in events {
        if event.seq > after && taken.last().is_none_or(|last| last.seq != event.seq) {
            taken.push(event);
        }
    }
    taken
}

impl Member {
    /// `present` has the program and the session of everybody who is there. An older computer doesn't say it, and then everybody is.
    fn read(from: &Members<'_>, present: Option<&HashSet<Session>>) -> Option<Self> {
        let mut address = Address::read(&from.object("identity")?)?;
        address.fonso = (address.fonso).or_else(|| from.text("agentId").map(Into::into));
        let session = (address.harness.clone(), address.session.clone());
        Some(Self {
            address,
            is_chair: from.text("role").as_deref() == Some("chair"),
            rsvp: Rsvp::from_word(from.text("rsvp").as_deref()),
            is_present: present.is_none_or(|present| present.contains(&session)),
            name: from.text("displayName").and_then(|name| text::name(&name)),
        })
    }
}
