//! The way of a revoke to its computer, and of its end back to the page of the permissions.
//!
//! The page has asked the person, and knows what the answer means. Here the call only becomes a tap like that of any other page,
//! with a number that nobody gives again. **It leaves the phone once.** After a doubt the library asks the computer what became
//! of it, and then the page reads the list. After an end of the app nothing is sent again either: no page is open then that could
//! want it, and the next list says how things stand.

use phone_changes::{Answer, End, Revoke, Tap};
use phone_permissions::{Call, CallId};
use phone_views::{ComputerKey, Json, Now};
use serde_json::value::RawValue;

use super::taps::{Owner, PageTap};
use super::{Do, Doing};

/// How a revoke has ended. The page of the permissions reads an answer itself.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum RevokeEnd {
    Answered(Vec<u8>),
    /// The computer has refused the whole call with this code.
    Refused(String),
    /// Surely nothing has reached the computer.
    NotSent,
    NotKnown,
}

impl Doing {
    /// The person wants a permission ended on one computer.
    pub(super) fn revokes(&mut self, call: Call, now: Now) {
        let params = RawValue::from_string(call.params).ok().map(Json::from);
        let Some((params, computer)) = params.zip(self.number_of(&call.computer)) else {
            return self.act(Do::Revoked(call.id, call.computer, RevokeEnd::NotSent));
        };
        let tap = PageTap {
            id: self.ids.next(),
            owner: Owner::Revoke(call.id, call.computer),
            computer,
            fonso: None,
            tap: Tap::Revoke(Revoke { params }),
            at: None,
            until: None,
            settles: None,
        };
        self.page_taps(tap, now);
    }

    /// `answer` is what the computer has said to it, if anything has come.
    pub(super) fn revoke_ended(
        &mut self,
        call: CallId,
        computer: ComputerKey,
        end: &End,
        answer: Option<&Answer>,
    ) {
        let end = match (end, answer) {
            (End::NotSent | End::TakenBack, _) => RevokeEnd::NotSent,
            (_, Some(Answer::Body(body))) => RevokeEnd::Answered(body.clone()),
            (_, Some(Answer::Refused { code, .. })) => RevokeEnd::Refused(code.clone()),
            // Without a line on the storage nothing leaves.
            (End::Refused(_), None) => RevokeEnd::NotSent,
            (End::Done(_) | End::MaybeArrived { .. }, None) => RevokeEnd::NotKnown,
        };
        self.act(Do::Revoked(call, computer, end));
    }
}
