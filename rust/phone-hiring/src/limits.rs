//! Every number of this crate.

/// The longest description of what a Fonso is in charge of, in Unicode scalars, which is what the service counts.
pub(crate) const PURPOSE: usize = 500;

/// The longest name.
pub(crate) const NAME: usize = 24;

/// The longest reply that goes with a "no", in Unicode scalars.
pub const REPLY: usize = 2_000;

/// What goes to Android's saved state is never longer. Android ends an app whose state is too long, and all its pages share
/// about a megabyte.
pub(crate) const SAVED: usize = 64 * 1024;
