//! Every span of time, and how much of anything is taken from outside.

use crate::events::Millis;

/// While a program is being installed and somebody sees it, its state is read so often.
pub(crate) const WHILE_INSTALLING: Millis = 1_000;
/// After this time the answer to a reading isn't needed any more.
pub(crate) const READING: Millis = 10_000;

/// A whole answer in bytes. The longest that was recorded has 1,100.
pub(crate) const ANSWER: usize = 1024 * 1024;
/// The programs of one computer.
pub(crate) const PROGRAMS: usize = 64;
/// The sign-ins of one program.
pub(crate) const SIGN_INS: usize = 256;
/// A name or a version in bytes.
pub(crate) const NAME: usize = 200;
/// A reason in characters. It can have a path in it.
pub(crate) const REASON: usize = 500;
