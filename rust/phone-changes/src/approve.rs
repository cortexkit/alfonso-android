//! The answer to an approval.
//!
//! What it says and what the computer's reply means is known to the page of the approval alone. Here it only goes its way
//! like every other tap: a storage order records that the answer is waiting, never its parameters. If a sealed answer is
//! repeated after a doubt, the approval page still owns the original envelope and gives it back here.

use std::fmt;

use phone_wire::Json;
use serde::Deserialize;
use serde_json::Value;
use serde_json::value::RawValue;

use crate::ends::{Done, Refused};
use crate::reading::{Read, object};
use crate::table::Stamp;

/// An answer to an approval, made by its page.
#[derive(Clone, PartialEq, Eq)]
pub struct Approve {
    /// The parameters of the call: a JSON object.
    pub params: Json,
}

/// Without the parameters, which say what the person has decided.
impl fmt::Debug for Approve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Approve(..)")
    }
}

impl Approve {
    pub(crate) fn params(&self, _: &Stamp) -> Value {
        // It was made as JSON, so it can always be read.
        serde_json::from_str(self.params.get()).unwrap_or_default()
    }

    /// Only whether the computer has said yes or no to the call. The page reads the reply itself.
    pub(crate) fn read(&self, raw: &RawValue) -> Read {
        #[derive(Deserialize)]
        struct Wire {
            ok: Option<bool>,
            code: Option<String>,
        }
        match object::<Wire>(raw) {
            Some(Wire { ok: Some(true), .. }) => Read::Done(Done::Plain),
            Some(Wire {
                code: Some(code), ..
            }) => Read::refused(Refused::with_code(code)),
            _ => Read::Unclear(None),
        }
    }
}
