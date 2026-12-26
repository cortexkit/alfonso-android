//! What Kotlin sends, read into the types of the core.

use std::fmt;

use phone_core::{Command, CommandId, Kind, Signal, View};
use phone_flat as flat;
use phone_flat::flatbuffers;

use crate::generated::read;
use crate::phone::{Arrived, Opening};

/// Bytes from Kotlin that can't be read. Both sides are built together, so it's always a mistake in the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Malformed;

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bytes from Kotlin that can't be read")
    }
}

impl std::error::Error for Malformed {}

/// The bytes as a table of the schema, once everything in them is checked.
fn root<'a, T>(bytes: &'a [u8]) -> Result<T::Inner, Malformed>
where
    T: flatbuffers::Follow<'a> + flatbuffers::Verifiable + 'a,
{
    // What the library says about the place isn't kept: it could quote the bytes.
    flatbuffers::root::<T>(bytes).map_err(|_| Malformed)
}

/// Reads what is needed to open a core.
pub fn opening(bytes: &[u8]) -> Result<Opening, Malformed> {
    read::opening(root::<flat::Opening<'_>>(bytes)?)
}

/// Reads a signal.
pub fn signal(bytes: &[u8]) -> Result<Signal, Malformed> {
    read::signal(root::<flat::Signal<'_>>(bytes)?)
}

/// Reads what Google has brought.
pub fn arrived(bytes: &[u8]) -> Result<Arrived, Malformed> {
    read::arrived(root::<flat::Arrived<'_>>(bytes)?)
}

/// Reads the name of a page that has to come whole. No bytes mean none.
pub fn view(bytes: &[u8]) -> Result<Option<View>, Malformed> {
    if bytes.is_empty() {
        return Ok(None);
    }
    read::view(root::<flat::View<'_>>(bytes)?).map(Some)
}

/// Reads a command. What can't be read becomes [`Kind::Malformed`] under its number, so that the core refuses it by name.
///
/// The number comes beside the bytes, because it has to be known in any case.
pub fn command(id: CommandId, bytes: &[u8]) -> Command {
    let read = root::<flat::Command<'_>>(bytes).and_then(read::command);
    read.map(|command| Command { id, ..command })
        .unwrap_or(Command {
            id,
            again: false,
            computer: None,
            seen_revision: None,
            kind: Kind::Malformed,
        })
}
