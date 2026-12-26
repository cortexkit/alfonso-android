//! Ending something that somebody may do without asking.
//!
//! What it names and what the computer's reply means is known to the page of the permissions alone. Here it only goes its way
//! like every other tap: with a line, in its lane, and once.

use std::fmt;

use phone_wire::Json;
use serde_json::Value;
use serde_json::value::RawValue;

use crate::ends::Done;
use crate::reading::Read;
use crate::table::Stamp;

/// Ends a permission on one computer, as its page wants it.
#[derive(Clone, PartialEq, Eq)]
pub struct Revoke {
    /// The parameters of the call: a JSON object.
    pub params: Json,
}

/// Without the parameters: an id can hold the name of a key or an address.
impl fmt::Debug for Revoke {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Revoke(..)")
    }
}

impl Revoke {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        // It was made as JSON, so it can always be read.
        serde_json::from_str(self.params.get()).unwrap_or_default()
    }

    /// The computer has answered, and that is all that has to be known here. The page reads the word itself, also one that says
    /// that nothing was revoked.
    pub(crate) fn read(&self, _: &RawValue) -> Read {
        Read::Done(Done::Plain)
    }
}
