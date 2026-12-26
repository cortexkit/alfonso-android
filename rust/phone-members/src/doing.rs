//! What was tapped in a room, until the room itself has said what became of it.
//!
//! **Nothing here changes who is in a room.** The members are those that the room names, and this only knows what is under way, what
//! the computer has answered, and when that is over.

use std::sync::Arc;

use phone_merge::{FonsoId, RoomId};
use phone_rooms::{OpenRoom, RoomMember};

use crate::{
    events::{Around, TapId},
    limits::Millis,
    page::{Deed, Named},
};

/// What was tapped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// Something with a note of its own.
    Deed(Deed, Option<Named>),
    Repair,
}

/// One tap.
#[derive(Debug)]
pub(crate) struct Doing {
    pub id: TapId,
    pub room: RoomId,
    pub what: What,
    pub stage: Stage,
}

/// How far it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// It has no end yet.
    Out,
    /// It's done on its computer. The room has until then to show it.
    Done(Millis),
    /// The computer holds it, and the hub hasn't said yes. The same.
    Sending(Millis),
    /// Nobody knows it. An answer of the room that was asked for with this mark says it, whenever that comes.
    NotKnown(u64),
}

/// What the room has said to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Said {
    /// It is as the person wanted it.
    Yes,
    /// It has said how it stands, and it isn't.
    No,
    /// It hasn't had the time.
    Nothing,
}

impl Doing {
    pub(crate) fn is(&self, deed: Deed) -> bool {
        matches!(&self.what, What::Deed(its, _) if *its == deed)
    }

    pub(crate) fn whom(&self) -> Option<&Named> {
        match &self.what {
            What::Deed(_, whom) => whom.as_ref(),
            What::Repair => None,
        }
    }

    pub(crate) fn is_about(&self, deed: Deed, fonso: &FonsoId) -> bool {
        self.is(deed)
            && self
                .whom()
                .is_some_and(|its| its.fonso.as_ref() == Some(fonso))
    }

    /// What this room, which is the one of the tap, says to it now.
    pub(crate) fn heard(&self, room: Option<&OpenRoom>, around: &Around, now: Millis) -> Said {
        if room.is_some_and(|room| self.is_so(room, around)) {
            return Said::Yes;
        }
        let is_over = match self.stage {
            Stage::Out => false,
            Stage::Done(until) | Stage::Sending(until) => until <= now,
            Stage::NotKnown(mark) => room.is_some_and(|room| room.looked >= mark),
        };
        if is_over { Said::No } else { Said::Nothing }
    }

    fn is_so(&self, room: &OpenRoom, around: &Around) -> bool {
        let (deed, whom) = match &self.what {
            What::Repair => return room.fault.is_none(),
            What::Deed(deed, whom) => (deed, whom),
        };
        if *deed == Deed::End {
            return room.state.has_ended();
        }
        let Some(members) = &room.members else {
            return false;
        };
        let fonso = whom.as_ref().and_then(|whom| whom.fonso.as_ref());
        let its = || {
            let mut members = members.iter();
            members.find(|its| fonso.is_some() && who(its, around).as_ref() == fonso)
        };
        match deed {
            Deed::Invite => its().is_some(),
            // Somebody who has only left is still a member.
            Deed::Remove => its().is_none(),
            Deed::Leave => !members.iter().any(|its| its.is_you && its.is_present),
            Deed::End => false,
        }
    }
}

/// Which Fonso a member is. Some computers name it, others only its session.
pub(crate) fn who(member: &RoomMember, around: &Around) -> Option<FonsoId> {
    if member.is_you {
        return None;
    }
    let by_session = || {
        let is_it = |(harness, session): &(String, String)| {
            **harness == *member.harness && **session == *member.session
        };
        let mut fonsos = around.fonsos.iter();
        let its = fonsos.find(|its| its.session.as_ref().is_some_and(is_it))?;
        Some(its.id.clone())
    };
    member.fonso.clone().or_else(by_session)
}

/// The same for the page: two members never have the same one.
pub(crate) fn key_of(member: &RoomMember) -> Arc<str> {
    format!("{}\n{}", member.harness, member.session).into()
}
