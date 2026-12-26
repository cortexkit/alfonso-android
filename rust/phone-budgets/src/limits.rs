//! How much of anything is taken from outside. A computer that sends more is broken, and the phone has little memory.

/// A whole answer in bytes.
pub(crate) const ANSWER: usize = 8 * 1024 * 1024;
/// A name in characters. A longer one is cut where the reader sees it.
pub(crate) const NAME: usize = 200;
/// The limits reached that are kept and shown, the newest ones.
pub(crate) const REACHED: usize = 50;
/// The pages of events that are read one after the other. A service that goes round in circles would never end. What is left
/// comes with the next reply, because the cursor stays.
pub(crate) const PAGES: u32 = 100;
