//! A revoke that another page orders, for something that it shows itself, such as a plugin of a Fonso. That page asks the person
//! and reads its own list afterwards. What goes to the computer and what its answer means stands in this crate alone.

use crate::{
    asking::End,
    revoke::{Outcome, outcome_for, params_for, refusal},
    rows::{NotRevoked, TheirWords},
};

/// What became of such a revoke, as far as the computer has said it. Whether the thing is really over is said by the list of the
/// page that ordered it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Became {
    /// It's over, or it was over before.
    Over {
        /// Something that was begun before still ends.
        stopping: bool,
        /// The module's own sentence.
        message: Option<TheirWords>,
    },
    /// The computer has saved it, and the module hasn't done it yet.
    Pending {
        /// The module's own sentence.
        message: Option<TheirWords>,
    },
    /// Nobody knows it.
    NotKnown,
    /// Surely nothing was sent.
    NotSent,
    /// It's still allowed.
    NotRevoked(NotRevoked),
}

/// The parameters of `permissions.revoke` for a permission of the computer that the call goes to.
pub fn revoke_params(module: &str, id: &str) -> String {
    params_for(module, id)
}

/// What the end of such a call means. An answer that can't be read, or that is about another permission, says nothing.
pub fn revoke_became(module: &str, id: &str, end: End<'_>) -> Became {
    let outcome = match end {
        End::Answer(body) => outcome_for(module, id, body).unwrap_or(Outcome::NotKnown),
        End::Refused(code) => Outcome::NotRevoked(refusal(Some(code))),
        End::NotSent => return Became::NotSent,
        End::NotKnown => Outcome::NotKnown,
    };
    match outcome {
        Outcome::Revoked { stopping, message } => Became::Over { stopping, message },
        Outcome::Pending { message } => Became::Pending { message },
        Outcome::NotKnown => Became::NotKnown,
        Outcome::NotRevoked(why) => Became::NotRevoked(why),
    }
}
