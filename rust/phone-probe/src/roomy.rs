//! Making a room, inviting and removing a Fonso, leaving a room and ending one. Each is one tap of the core, as a screen could give it.
//!
//! **A repair has no command here.** It can keep a room on one computer for good, and a script would do that to a real one.

use phone_core::phone_changes::{CreateRoom, Done, EndRoom, Invite, Leave, Member, Remove, Tap};
use phone_core::{CommandId, ComputerKey, End as Ended, Kind};
use serde_json::json;

use crate::lines::{End, InARoom, MakeRoom, OnRoom, Refusal};
use crate::phone::{Phone, refusal_code};

/// A change of a room that hasn't ended.
pub struct Rooming {
    on: OnRoom,
    /// The tap, once it's given.
    command: Option<CommandId>,
}

impl Rooming {
    pub fn new(on: OnRoom) -> Self {
        Self { on, command: None }
    }

    pub fn goes_on(&mut self, phone: &mut Phone) -> Option<End> {
        let Some(command) = self.command else {
            // Until the phone names the computer and every Fonso, a person couldn't tap this either.
            let computer = match computer_named(phone, self.on.computer())? {
                Ok(computer) => computer,
                Err(why) => return Some(Err(why)),
            };
            let tap = self.tap(phone)?;
            self.command = Some(phone.asks(Some(computer), Kind::Tap(tap)));
            return None;
        };
        Some(match phone.take_end(command)? {
            Ended::Did(Done::Room { room, finished }) => {
                Ok(json!({ "room": room, "finished": finished }))
            }
            end => Err(Refusal::new(refusal_code(&end), "it wasn't done")),
        })
    }

    /// `None` while the phone doesn't know one of the Fonsos yet.
    fn tap(&self, phone: &Phone) -> Option<Tap> {
        let member = |named: &String| {
            let row = phone.pages.fonso_named(named)?;
            Some(Member::Id(row.fonso.as_str().to_owned()))
        };
        Some(match &self.on {
            OnRoom::Make(MakeRoom {
                title,
                fonsos,
                open,
                ..
            }) => Tap::CreateRoom(CreateRoom {
                title: title.as_str().into(),
                members: fonsos.iter().map(member).collect::<Option<_>>()?,
                open: *open,
            }),
            OnRoom::Invite(InARoom { room, .. }, fonso) => Tap::Invite(Invite {
                room: room.clone(),
                member: member(fonso)?,
            }),
            OnRoom::Remove(InARoom { room, .. }, fonso) => Tap::Remove(Remove {
                room: room.clone(),
                member: member(fonso)?,
            }),
            OnRoom::Leave(InARoom { room, .. }) => Tap::Leave(Leave { room: room.clone() }),
            OnRoom::End(InARoom { room, .. }) => Tap::EndRoom(EndRoom { room: room.clone() }),
        })
    }
}

/// The paired computer with this name, or the only one. `None` while the phone hasn't said which ones there are.
fn computer_named(phone: &Phone, named: Option<&str>) -> Option<Result<ComputerKey, Refusal>> {
    let paired = &phone.pages.app.as_ref()?.computers;
    if paired.is_empty() {
        return None;
    }
    let its = match named {
        Some(named) => paired.iter().find(|row| *row.name.name == *named),
        None if paired.len() > 1 => None,
        None => paired.first(),
    };
    let which = || Refusal::new("which_computer", "\"computer\" has to name a paired one");
    Some(its.map(|row| row.key.clone()).ok_or_else(which))
}
