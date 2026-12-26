//! An open room for whoever changes it: who is in it, how it stands, and what of the person's own changes waits there.
//!
//! It's made of the same answers as the page, so the two never say different things.

use std::sync::Arc;

use phone_merge::{ComputerKey, FonsoId, RoomId};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{
    answer::Member,
    facts::{Fault, HubTrouble, MakingState, RoomKind, RoomState, each},
    json::Members,
    room::Room,
    text,
};

/// The most changes of the person that are read out of one answer.
const PENDING: usize = 200;

/// An open room, as its computer has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRoom {
    /// The room.
    pub room: RoomId,
    /// The computer that it's read from. A change of the room goes there.
    pub computer: ComputerKey,
    /// Its title.
    pub title: Option<Arc<str>>,
    /// What kind of room it is.
    pub kind: RoomKind,
    /// How it stands.
    pub state: RoomState,
    /// Why it doesn't come together with its copies on the other computers.
    pub fault: Option<Fault>,
    /// Everybody in it, in the order of the computer. `None` until a reading has named all of them.
    pub members: Option<Arc<[RoomMember]>>,
    /// The person's changes that wait at the computer or were refused there. Their posts aren't among them, those are at the outbox.
    pub pending: Arc<[RoomPending]>,
    /// The person is present in it, and it goes on. So they can leave.
    pub may_leave: bool,
    /// The highest mark of [`Room::look_again`] after which a reading was asked for and has come. What stands here is at least as new.
    pub looked: u64,
}

/// Somebody in a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomMember {
    /// The program in which they are.
    pub harness: Arc<str>,
    /// Their session there. With the program it's how the room addresses them. A Fonso that has moved gets another one.
    pub session: Arc<str>,
    /// Which Fonso it is, if the computer says it.
    pub fonso: Option<FonsoId>,
    /// The name that the room has for them.
    pub name: Option<Arc<str>>,
    /// They lead the room.
    pub is_chair: bool,
    /// What they have said to their invitation.
    pub rsvp: Rsvp,
    /// They have come and haven't left.
    pub is_present: bool,
    /// It's the person.
    pub is_you: bool,
}

/// What somebody has said to an invitation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rsvp {
    /// Yes, or nobody had to ask them.
    #[default]
    Accepted,
    /// Nothing yet, or a word that this version doesn't know.
    Invited,
    /// No.
    Declined,
}

/// A change that the person wants of a room, and that isn't there yet or was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomPending {
    /// The id of the event that it will be. The receipt of the change names it, too.
    pub event: Option<Arc<str>>,
    /// The id of the person's command. `rooms.dismiss_rejected` has to name it.
    pub send_id: Option<Arc<str>>,
    /// What they want.
    pub what: PendingChange,
    /// How far it is.
    pub state: MakingState,
}

/// What the person wants of a room.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingChange {
    /// Somebody is to come into it.
    Invite {
        /// Which Fonso.
        fonso: Option<FonsoId>,
        /// The name that the invitation has shown.
        name: Option<Arc<str>>,
    },
    /// The person leaves it.
    Leave,
}

impl Rsvp {
    pub(crate) fn from_word(word: Option<&str>) -> Self {
        match word {
            None | Some("accepted") => Self::Accepted,
            Some("declined") => Self::Declined,
            Some(_) => Self::Invited,
        }
    }
}

impl RoomPending {
    /// All that isn't a post, of an answer or a notice. Each of these names all that there is, and nothing at all when there's none.
    pub(crate) fn read_all(from: &Members<'_>) -> Arc<[Self]> {
        let mut all: Vec<&RawValue> = from.list("pending").unwrap_or_default();
        all.truncate(PENDING);
        each(Some(all), |entry| Self::read(&entry)).0.into()
    }

    fn read(entry: &Members<'_>) -> Option<Self> {
        let what = match entry.text("kind").as_deref() {
            Some("invite") => {
                let whom = entry.object("invitee");
                let text = |name: &str| whom.as_ref().and_then(|whom| whom.text(name));
                PendingChange::Invite {
                    fonso: text("agentId").map(Into::into),
                    name: text("displayName").and_then(|name| text::name(&name)),
                }
            }
            Some("leave") => PendingChange::Leave,
            _ => return None,
        };
        Some(Self {
            event: entry.text("eventId").map(Into::into),
            send_id: entry.text("sendId").map(Into::into),
            what,
            state: MakingState::read(entry),
        })
    }
}

impl MakingState {
    /// The same words stand in every entry of `pending`, whatever it's about.
    pub(crate) fn read(entry: &Members<'_>) -> Self {
        match entry.text("state").as_deref() {
            Some("sending") => Self::OnItsWay {
                waits_for: entry
                    .has("waiting")
                    .then(|| HubTrouble::from_word(entry.text("waiting").as_deref())),
            },
            Some("rejected") => Self::Refused {
                reason: entry.text("reason").and_then(|reason| text::name(&reason)),
            },
            _ => Self::Unknown,
        }
    }
}

impl From<&Member> for RoomMember {
    fn from(member: &Member) -> Self {
        let address = &member.address;
        Self {
            harness: address.harness.clone(),
            session: address.session.clone(),
            fonso: address.fonso.clone(),
            name: member.name.clone(),
            is_chair: member.is_chair,
            rsvp: member.rsvp,
            is_present: member.is_present,
            is_you: address.is_the_persons(),
        }
    }
}

impl Room {
    /// Has who is in the room, and how it stands, read once more, also when nothing seems to have changed. For a change of the person
    /// whose end isn't known: only an answer that was asked for after it can say what became of it.
    ///
    /// `mark` is higher each time. [`OpenRoom::looked`] has it when such an answer is here.
    pub fn look_again(&mut self, mark: u64) {
        self.wants_mark = self.wants_mark.max(mark);
        self.look = true;
    }

    /// The room for whoever changes it. The names are those of the room, not of the phone.
    pub fn as_a_whole(&self) -> OpenRoom {
        let members = self.has_roster.then(|| {
            let members = self.roster.members.iter();
            members.map(RoomMember::from).collect::<Arc<[_]>>()
        });
        let mut all = members.iter().flat_map(|members| members.iter());
        let is_present = all.any(|member| member.is_you && member.is_present);
        OpenRoom {
            room: self.room.clone(),
            computer: self.computer.clone(),
            title: self.about.title.clone(),
            kind: self.about.kind,
            state: self.about.state,
            fault: self.about.fault,
            pending: self.pending.clone(),
            may_leave: is_present && !self.about.state.has_ended(),
            looked: self.looked,
            members,
        }
    }
}
