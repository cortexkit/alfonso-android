//! A tapped "A confirmation is waiting".
//!
//! It only says which request should come first. It never makes, answers or unlocks one, and what the person reads after a tap
//! that leads to nothing comes from the computer's own word.

use phone_approval::Millis;
use serde_json::Value;

use crate::events::{StatusEnd, StatusId};
use crate::request::Request;

pub(crate) struct Alert {
    pub computer: String,
    pub reference: String,
    pub expires_at_ms: Millis,
    pub tapped: Millis,
    /// The computer was asked about it. That happens once.
    pub has_looked: bool,
    /// The question that is out, and until when an answer to it is waited for.
    pub status: Option<(StatusId, Millis)>,
}

impl Alert {
    pub fn is_about(&self, request: &Request) -> bool {
        self.computer == request.computer
            && request.asked.as_ref().is_some_and(|asked| {
                asked.reference.as_ref() == Some(&self.reference)
                    && asked.expires_at_ms == Some(self.expires_at_ms)
            })
    }
}

/// How a request stands, by the computer's word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    Open,
    Ended,
    /// Also when there was no answer, or one that nobody understands. **It doesn't mean that the request has ended.**
    NotKnown,
}

impl Stands {
    pub fn read(end: &StatusEnd) -> Self {
        let StatusEnd::Replied(body) = end else {
            return Self::NotKnown;
        };
        let reply: Option<Value> = serde_json::from_slice(&body.0).ok();
        match reply.as_ref().and_then(|reply| reply["state"].as_str()) {
            Some("open") => Self::Open,
            Some("ended") => Self::Ended,
            _ => Self::NotKnown,
        }
    }
}
