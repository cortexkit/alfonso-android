//! Whether the phone stands beside a Fonso's name.

use phone_wire::services::{COLLICULUS, PREFRONTAL, STRIATUM};

use crate::events::{CallNumber, ComputerId};

/// Every operation that a call needs from its computer. One that can't be ended isn't begun.
pub const NEEDED: [(&str, &str); 6] = [
    (COLLICULUS, "realtime.call_ended"),
    (COLLICULUS, "realtime.token"),
    (COLLICULUS, "realtime.watch"),
    (PREFRONTAL, "head_reader.end"),
    (PREFRONTAL, "head_reader.grant"),
    (STRIATUM, "route.select"),
];

/// What a call with Google's voices needs besides. Which voices a Fonso has shows only when the call is being made, so a computer
/// without these still offers calls. See [`Event::CarriesGoogle`](crate::Event::CarriesGoogle).
pub const NEEDED_FOR_GOOGLE: [(&str, &str); 3] = [
    (COLLICULUS, "realtime.call_report"),
    (COLLICULUS, "realtime.call_started"),
    (COLLICULUS, "realtime.tool_call"),
];

/// What the app knows about a Fonso and the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    /// The computer that lists the Fonso.
    pub computer: ComputerId,
    /// Where the Fonso is.
    pub place: Place,
    /// The computer offers all that is [`NEEDED`] to this phone.
    pub has_operations: bool,
    /// The phone has a microphone.
    pub has_microphone: bool,
    /// A voice message is being recorded, or the person dictates. There's only one microphone.
    pub is_recording: bool,
}

/// Where a Fonso is, by the lists of the computers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// It runs on this computer.
    Here,
    /// It's on its way from one computer to another.
    Moving,
    /// It runs somewhere else, or nobody can say where.
    Elsewhere,
}

/// Why no call is offered. The first of these that holds is told.
///
/// That a setting keeps the voice at home and that a Fonso can't talk isn't among them: the phone hears of both only from the
/// answer to a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotOffered {
    /// The phone can't take part in any call.
    NoMicrophone,
    /// The computer isn't connected.
    NotConnected,
    /// The computer can't do it, or doesn't let this phone.
    ComputerCannot,
    /// The Fonso is moving to another computer.
    Moving,
    /// The Fonso doesn't run on this computer.
    NotHere,
    /// This call is running already. It may be with this very Fonso.
    InACall(CallNumber),
    /// The microphone is in use for something else of this app.
    Recording,
}

pub(crate) fn offered(
    facts: &Facts,
    is_connected: bool,
    running: Option<CallNumber>,
) -> Result<(), NotOffered> {
    if !facts.has_microphone {
        return Err(NotOffered::NoMicrophone);
    }
    if !is_connected {
        return Err(NotOffered::NotConnected);
    }
    if !facts.has_operations {
        return Err(NotOffered::ComputerCannot);
    }
    match facts.place {
        Place::Here => {}
        Place::Moving => return Err(NotOffered::Moving),
        Place::Elsewhere => return Err(NotOffered::NotHere),
    }
    if let Some(call) = running {
        return Err(NotOffered::InACall(call));
    }
    if facts.is_recording {
        return Err(NotOffered::Recording);
    }
    Ok(())
}
