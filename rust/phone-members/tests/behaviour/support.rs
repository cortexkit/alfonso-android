//! A phone with two computers, five Fonsos and an open room.

use std::sync::Arc;

use phone_changes::Tap;
use phone_members::*;
use phone_rooms::{MakingState, PendingChange, RoomMember, RoomPending};

pub const STUDIO: &str = "studio";
pub const LAPTOP: &str = "laptop";
pub const ROOM: &str = "rm_plan";

/// What everything begins with. The clock of the phone doesn't begin at 0.
pub const START: Millis = 1_000;

pub fn everything() -> Offers {
    Offers {
        create: Some(true),
        invite: Some(true),
        remove: Some(true),
        leave: Some(true),
        end: Some(true),
        repair: Some(true),
    }
}

pub fn computer(key: &str, answers: bool) -> Computer {
    Computer {
        key: key.into(),
        answers,
        offers: everything(),
    }
}

/// Its id is its name in small letters.
pub fn fonso(name: &str, on: &str) -> Fonso {
    Fonso {
        id: name.to_lowercase().into(),
        name: Some(name.into()),
        on: Some(on.into()),
        session: Some(("h".to_owned(), format!("ses-{}", name.to_lowercase()))),
    }
}

pub fn named(name: &str) -> Named {
    Named {
        fonso: Some(name.to_lowercase().into()),
        name: Some(name.into()),
    }
}

/// A member as a computer names one that is no chair and is there.
pub fn member(name: &str) -> RoomMember {
    RoomMember {
        harness: "h".into(),
        session: format!("ses-{}", name.to_lowercase()).into(),
        fonso: Some(name.to_lowercase().into()),
        name: Some(name.into()),
        is_chair: false,
        rsvp: Rsvp::Accepted,
        is_present: true,
        is_you: false,
    }
}

pub fn you() -> RoomMember {
    RoomMember {
        harness: "ck-operator".into(),
        session: "operator".into(),
        fonso: None,
        name: Some("Robin".into()),
        is_you: true,
        ..member("Robin")
    }
}

/// The channel "Release planning" on studio, with these members and the person.
pub fn open_room(names: &[&str]) -> OpenRoom {
    let mut members: Vec<RoomMember> = names.iter().map(|name| member(name)).collect();
    members.push(you());
    OpenRoom {
        room: ROOM.into(),
        computer: STUDIO.into(),
        title: Some("Release planning".into()),
        kind: RoomKind::Channel,
        state: RoomState::Active,
        fault: None,
        members: Some(members.into()),
        pending: Arc::new([]),
        may_leave: true,
        looked: 0,
    }
}

pub fn invite(name: &str, state: MakingState) -> RoomPending {
    RoomPending {
        event: Some(format!("ev-{name}").into()),
        send_id: Some(format!("send-{name}").into()),
        what: PendingChange::Invite {
            fonso: Some(name.to_lowercase().into()),
            name: Some(name.into()),
        },
        state,
    }
}

pub fn receipt(state: &str) -> String {
    format!(r#"{{"result":{{"roomId":"{ROOM}","eventId":"ev-1","state":"{state}"}}}}"#)
}

pub fn rejected(reason: &str, event: &str) -> String {
    format!(r#"{{"roomId":"{ROOM}","eventId":"{event}","state":"rejected","reason":"{reason}"}}"#)
}

pub const fn refused(code: &str) -> End<'_> {
    End::Refused { code, detail: None }
}

pub struct Phone {
    pub members: Members,
    pub now: Millis,
    pub around: Around,
}

impl Phone {
    /// With both computers, and without a room.
    pub fn new() -> Self {
        let fonsos = [
            fonso("Moss", STUDIO),
            fonso("juniper", STUDIO),
            fonso("Alder", LAPTOP),
            fonso("Birch", STUDIO),
        ];
        let mut phone = Self {
            members: Members::new(),
            now: START,
            around: Around {
                computers: vec![computer(STUDIO, true), computer(LAPTOP, true)],
                fonsos: fonsos.into(),
                room: None,
            },
        };
        phone.looks_around();
        phone
    }

    /// With the page of this room open.
    pub fn in_a_room(room: OpenRoom) -> Self {
        let mut phone = Self::new();
        let id = room.room.clone();
        phone.has(room);
        assert_eq!(phone.hears(Event::Open(Open::Room(id))), []);
        phone
    }

    pub fn hears(&mut self, event: Event<'_>) -> Vec<Order> {
        self.members.handle(event, self.now)
    }

    pub fn does(&mut self, did: Did) -> Vec<Order> {
        self.hears(Event::Did(did))
    }

    /// Does something that leads to exactly one tap.
    pub fn taps(&mut self, did: Did) -> (TapId, ComputerKey, Tap) {
        match self.does(did).pop() {
            Some(Order::Tap { id, computer, tap }) => (id, computer, *tap),
            other => panic!("no tap: {other:?}"),
        }
    }

    /// The tap ends, and the room is read once more with the mark that this gives.
    pub fn ends(&mut self, id: TapId, end: End<'_>) -> u64 {
        match &self.hears(Event::Ended(id, end))[..] {
            [Order::Read { room, mark }] => {
                assert_eq!(room.as_str(), ROOM);
                *mark
            }
            other => panic!("the room isn't read: {other:?}"),
        }
    }

    pub fn looks_around(&mut self) -> Vec<Order> {
        self.hears(Event::Around(self.around.clone()))
    }

    /// The room was read, and has this.
    pub fn has(&mut self, room: OpenRoom) -> Vec<Order> {
        self.around.room = Some(Arc::new(room));
        self.looks_around()
    }

    /// Lets the time pass, and ticks when that was asked for.
    pub fn waits(&mut self, span: Millis) {
        let until = self.now + span;
        while let Some(at) = self.members.wake_at().filter(|at| *at <= until) {
            self.now = self.now.max(at);
            assert_eq!(self.hears(Event::Tick), []);
            assert!(self.members.wake_at().is_none_or(|next| next > self.now));
        }
        self.now = until;
    }

    pub fn form(&self) -> NewRoomPage {
        match self.members.page() {
            Some(Page::NewRoom(page)) => page,
            other => panic!("not the sheet: {other:?}"),
        }
    }

    pub fn room(&self) -> RoomPage {
        match self.members.page() {
            Some(Page::Room(page)) => page,
            other => panic!("not a room: {other:?}"),
        }
    }

    pub fn note(&self) -> Option<(Deed, How)> {
        self.room().note.map(|note| (note.deed, note.how))
    }

    /// The names of the members, in their order.
    pub fn names(&self) -> Vec<String> {
        let members = self.room().members.expect("the members");
        let name = |row: MemberRow| match row.is_you {
            true => "You".to_owned(),
            false => row.name.expect("a name").to_string(),
        };
        members.into_iter().map(name).collect()
    }

    /// What "Remove" is at this one.
    pub fn remove_at(&self, name: &str) -> Act {
        let members = self.room().members.expect("the members");
        let mut its = members
            .iter()
            .filter(|row| row.name.as_deref() == Some(name));
        its.next().expect("they are in it").remove
    }
}
