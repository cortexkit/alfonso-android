//! Every span of time and every size in this crate.

use chat_outbox::Millis;

const SECOND: Millis = 1_000;
const MINUTE: Millis = 60 * SECOND;
const HOUR: Millis = 60 * MINUTE;
const KIB: u64 = 1024;

/// A shorter recording is a tap that has taken too long, and nothing has happened.
pub(crate) const SHORTEST: Millis = 500;

/// The longest recording. The recorder counts the ten minutes itself, by the sound, and says how they have ended: with the finger on the
/// button it has let go. This is only the net under it, for a recorder that says nothing. A clock that runs out decides nothing for the
/// person, so what was said is offered then.
pub(crate) const LONGEST: Millis = 10 * MINUTE + 2 * SECOND;

/// No file is kept longer than this, whatever has become of its words.
pub(crate) const KEPT: Millis = 24 * HOUR;

/// A recording that was let go and is younger than this goes on by itself when the app starts again. With an older one, the
/// person may have typed the words meanwhile.
pub(crate) const GOES_ON: Millis = HOUR;

/// The computer has this long to answer again after a call that led to nothing, or to be there at all. After that the
/// person decides.
pub(crate) const PATIENCE: Millis = 30 * SECOND;

/// A job is asked how it is once in this time.
pub(crate) const LOOK_AGAIN: Millis = SECOND;

/// A job that isn't done after this is left to itself, and the person decides whether to go on waiting for it.
pub(crate) const JOB: Millis = 5 * MINUTE;

/// The largest piece that the service takes. The session with the computer can carry less.
pub(crate) const LARGEST_PIECE: u64 = 2 * 1024 * KIB;

/// So many bytes of a piece go as base64 in the JSON, when the session carries no bytes beside it. As base64 they are a
/// little under 64 KiB, which every session carries together with the rest of the call.
pub(crate) const PIECE_AS_TEXT: u64 = 47_613;

/// The bytes in front of the sound in the recorder's files.
pub(crate) const HEADER: u64 = 44;

/// The recorder writes 16,000 samples a second with 16 bits each.
const BYTES_IN_A_MILLISECOND: u64 = 32;

/// How long a recording with so many bytes is.
pub(crate) fn length_of(bytes: u64) -> Millis {
    let length = bytes.saturating_sub(HEADER) / BYTES_IN_A_MILLISECOND;
    Millis::try_from(length).unwrap_or(Millis::MAX)
}
