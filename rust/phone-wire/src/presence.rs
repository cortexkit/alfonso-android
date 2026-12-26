//! `presence.report`: where the person is, as far as this phone can say it.
//!
//! Each computer decides whether an alert goes to the phone or to the screen beside the person, and needs this for it. It keeps
//! only the newest word of each device, in its memory, and only for a while. So a phone that has nothing more to say is forgotten.
//!
//! It has nothing to do with the `callosum.presence_…` operations, which ask the person to prove that they are there.

use serde_json::json;

/// The operation. Its parameters are those of [`person_is`].
pub const PRESENCE_REPORT: &str = "presence.report";

/// Each word holds for so long, in milliseconds. It's the longest time that a computer takes, and it counts by its own clock.
pub const PERSON_HOLDS: i64 = 120_000;

/// A computer refuses the whole word when an id in it is longer.
const LONGEST_ID: usize = 256;

/// Where the person is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PersonIs {
    /// They have the app in front of them.
    InFront {
        /// The id of the Fonso whose chat is on the screen, with nothing over it. `None` on every other page.
        chat_of: Option<String>,
    },
    /// They look at something else, or at nothing. The phone isn't locked.
    InBack,
    /// The phone's screen lock is closed, whatever is behind it.
    Locked,
}

/// The parameters of `presence.report`.
///
/// `shows_inline` is always empty: it would name what a chat shows by itself, so that no alert has to come for it, and this app
/// wants its alerts all the same. An id that the computer wouldn't take is left out, because otherwise it refuses everything.
pub fn person_is(person: &PersonIs) -> String {
    let (state, chat_of) = match person {
        PersonIs::InFront { chat_of } => ("active", chat_of.as_deref()),
        PersonIs::InBack => ("background", None),
        PersonIs::Locked => ("locked", None),
    };
    let mut params = json!({ "state": state, "shows_inline": [], "ttl_ms": PERSON_HOLDS });
    if let Some(id) = chat_of.filter(|id| is_an_id(id)) {
        params["focus"] = json!([id]);
    }
    params.to_string()
}

fn is_an_id(text: &str) -> bool {
    (1..=LONGEST_ID).contains(&text.len()) && text.bytes().all(|c| c.is_ascii_graphic())
}
