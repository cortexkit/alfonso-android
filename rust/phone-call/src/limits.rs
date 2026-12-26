//! Every span of time and every size in this crate.
//!
//! - **A rule** decides how a call feels or what it costs. It may be changed for that.
//! - **A guard** only ends the wait for something that never answers. In a world that works it's never reached.

use crate::events::Millis;

pub(crate) const SECOND: Millis = 1_000;
pub(crate) const MINUTE: Millis = 60 * SECOND;
pub(crate) const DAY: Millis = 24 * 60 * MINUTE;

/// **Rule.** A permission is used for so long, counted from the moment at which its request left. The computer gives it for
/// 120 seconds and counts from when it handles the request. That is later, so the phone always stops first.
pub(crate) const PERMISSION: Millis = 110 * SECOND;

/// **Rule.** The permission is over at the computer after this time by itself, so nobody has to give it back any more.
pub(crate) const PERMISSION_AT_THE_COMPUTER: Millis = 120 * SECOND;

/// **Rule.** The next permission is asked for so long after the last request that was granted.
pub(crate) const RENEW: Millis = 60 * SECOND;

/// **Rule.** A renewal that brought nothing is tried again after so long.
pub(crate) const RENEW_AGAIN: Millis = 10 * SECOND;

/// **Guard.** Android and the person get so long to let the call begin: the question for the microphone stands on the screen
/// meanwhile.
pub(crate) const ANDROID: Millis = 2 * MINUTE;

/// **Rule.** The permission, the engine and the phone's offer have to be there after this time, or the call can't start. The
/// wait for a computer that isn't connected is part of it.
pub(crate) const PREPARING: Millis = 20 * SECOND;

/// **Guard.** The storage has written the line of a call after this time, or the call doesn't begin.
pub(crate) const STORING: Millis = 20 * SECOND;

/// **Rule.** The computer may take so long for the token, all tries together. It asks the provider in that time.
pub(crate) const TOKEN: Millis = 110 * SECOND;

/// **Rule.** One try for the token gets so long. The next one waits at the computer for the end of this one, so an impatient
/// phone gains nothing.
pub(crate) const TOKEN_TRY: Millis = 40 * SECOND;

/// **Rule.** The token is asked for at most so many times. A try that surely never left doesn't count.
pub(crate) const TOKEN_TRIES: u32 = 3;

/// **Rule.** The provider's `session.started` comes within this time after the token, or never.
pub(crate) const JOINING: Millis = 15 * SECOND;

/// **Rule.** One send of a change gets so long.
pub(crate) const SEND: Millis = 15 * SECOND;

/// **Guard.** A question or a change counts as lost when its end isn't reported so long after its time was over.
pub(crate) const REPORT: Millis = 30 * SECOND;

/// **Rule.** The pause before something of the beginning is tried again.
pub(crate) const SOON: Millis = SECOND;

/// **Rule.** A call without a word ends after this time.
pub(crate) const SILENCE: Millis = MINUTE;

/// **Rule.** A call that is on hold costs money too, so it ends after this time.
pub(crate) const HOLD: Millis = MINUTE;

/// **Rule.** No call is longer.
pub(crate) const LONGEST: Millis = 60 * MINUTE;

/// **Rule.** The pauses before a watch that has ended is opened again. The last one stays.
pub(crate) const WATCH_PAUSES: [Millis; 4] = [SECOND, 2 * SECOND, 5 * SECOND, 10 * SECOND];

/// **Rule.** The computer says that it doesn't know the call. It's asked once more after this pause, because the watch is
/// opened right behind the token and may have been faster.
pub(crate) const UNKNOWN_CALL_AGAIN: Millis = 2 * SECOND;

/// **Guard.** A camera that hasn't started after this time doesn't.
pub(crate) const CAMERA: Millis = 10 * SECOND;

/// **Rule.** The page of a call that was running says "ended" for so long and then closes.
pub(crate) const FAREWELL: Millis = 2 * SECOND;

/// **Rule.** The first pause before an end is reported again. It doubles each time up to [`LONGEST_END_PAUSE`], and a new
/// session ends it.
pub(crate) const FIRST_END_PAUSE: Millis = 2 * SECOND;

/// **Rule.** See [`FIRST_END_PAUSE`].
pub(crate) const LONGEST_END_PAUSE: Millis = 5 * MINUTE;

/// **Rule.** The end of a call is owed for so long, like every other small thing that the phone owes a computer.
pub(crate) const END_LIFE: Millis = 7 * DAY;

/// **Rule.** The computer takes no longer time of the camera. No call comes near it.
pub(crate) const LONGEST_VIDEO: Millis = DAY;

// ---- Google's voices ----

/// **Rule.** A pass counts as valid for so long from the moment at which its request left, when nobody knows how the computer's
/// clock stands against the phone's. The computer gives it for about a minute.
pub(crate) const PASS: Millis = MINUTE;

/// **Rule.** The next pass is asked for halfway between the last answer and its end, and never sooner than so long after the
/// answer. A renewal that brought nothing goes again so long after it was sent, and has that time for its answer.
pub(crate) const PASS_AGAIN: Millis = 10 * SECOND;

/// **Rule.** The computer has to confirm within this time that the call has begun.
pub(crate) const ATTACHING: Millis = 15 * SECOND;

/// **Rule.** It's told so often at most that the call has begun, with the same bytes each time.
pub(crate) const ATTACH_TRIES: u32 = 3;

/// **Rule.** One of these tries gets so long.
pub(crate) const ATTACH_TRY: Millis = 5 * SECOND;

/// **Rule.** A lost connection to Google has to be back after this time, all tries together.
pub(crate) const AGAIN: Millis = 30 * SECOND;

/// **Rule.** One try to connect again gets so long.
pub(crate) const AGAIN_TRY: Millis = 10 * SECOND;

/// **Rule.** The pauses between the tries to connect again. There is one try more than pauses.
pub(crate) const AGAIN_PAUSES: [Millis; 2] = [SECOND, 3 * SECOND];

/// **Rule.** A connection whose channel takes no message for so long counts as lost.
pub(crate) const STALL: Millis = 5 * SECOND;

/// **Rule.** Google's voice gets the answer to a question after this time at the latest. Later it begins to invent things.
pub(crate) const QUESTION: Millis = 15 * SECOND;

/// **Rule.** The pause before a question goes again whose result is only for the next one. Nobody waits for it.
pub(crate) const KEPT_AGAIN: Millis = 5 * SECOND;

/// **Rule.** A question waits so long for a session with the computer before the voice hears that there's none.
pub(crate) const UNREACHED: Millis = 5 * SECOND;

/// **Rule.** What waits for a report goes so long after the first thing that waits.
pub(crate) const REPORT_AFTER: Millis = 10 * SECOND;

/// **Rule.** A report that wasn't acknowledged goes again so long after it was sent, and has that time for its answer.
pub(crate) const REPORT_AGAIN: Millis = 10 * SECOND;

/// **Rule.** Google gets so long for its last count after the phone has said that the call is over.
pub(crate) const LAST_COUNT: Millis = 3 * SECOND;

/// The computer takes no more counts of the cost in one report.
pub(crate) const COUNTS_IN_A_REPORT: usize = 64;

/// The computer takes no more lines in one report.
pub(crate) const LINES_IN_A_REPORT: usize = 256;

/// The computer takes no longer report, in bytes.
pub(crate) const LARGEST_REPORT: usize = 262_144;

/// The end of a call carries no more reports.
pub(crate) const REPORTS_IN_THE_END: usize = 64;

/// The end of a call is no longer than this, in bytes.
pub(crate) const LARGEST_END: usize = 1_048_576;

/// The computer takes no longer text in one line, in bytes.
pub(crate) const LONGEST_LINE: usize = 16_384;

/// The computer takes no longer id of a question, in bytes.
pub(crate) const LONGEST_QUESTION_ID: usize = 256;

/// The computer takes no longer arguments of a question, in bytes.
pub(crate) const LARGEST_ARGUMENTS: usize = 65_536;

/// The computer gives no longer id to what is to be said, in bytes.
pub(crate) const LONGEST_SAY_ID: usize = 128;

/// The longest card id that can be an approval to open, in bytes. It only keeps nonsense out: the page of the approval reads
/// the card itself from the computer and checks what it gets.
pub(crate) const LONGEST_CARD_ID: usize = 256;

/// No address for Google is longer, in bytes.
pub(crate) const LONGEST_ADDRESS: usize = 2_048;

/// The level of a sound from which on somebody counts as heard, where 1 is the loudest. See
/// [`Event::Heard`](crate::Event::Heard).
pub const HEARD: f32 = 0.02;

/// The computer takes no larger offer, and gives no larger answer.
pub(crate) const LARGEST_SDP: usize = 65_536;

/// How many letters of what was said last the page shows.
pub(crate) const SHOWN_LETTERS: usize = 160;

/// How far into the shown text a word may still be left out, so that it begins with a whole one. A text without a blank up to
/// there, as in Japanese, is cut between two letters.
pub(crate) const CUT_WORD: usize = 40;

/// The wait after so many tries that led to nothing: `first`, then twice as long each time, up to `longest`.
pub(crate) fn growing(first: Millis, longest: Millis, tries: u32) -> Millis {
    (first << tries.saturating_sub(1).min(16)).min(longest)
}
