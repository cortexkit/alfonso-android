//! Every number of this crate.

/// So many blocks of a text are given out. Whoever wants the rest opens the text as a document.
pub const BLOCKS: usize = 400;

/// So many lines of a piece of code,
pub const LINES: usize = 200;

/// and so many rows of a table.
pub const ROWS: usize = 100;

/// The longest words on a badge, in characters, as the catalog of the tags has it.
pub(crate) const BADGE: usize = 64;

/// The longest title of a card.
pub(crate) const TITLE: usize = 200;

/// The longest line about a card, and the longest words under a picture.
pub(crate) const ABOUT: usize = 300;

/// A text that grows isn't looked at again further back than this, in bytes. It's longer than a mention or an issue with
/// everything beside it that could still change it.
pub(crate) const LOOKS_BACK: usize = 256;

/// The longest address that is looked for behind a link that was just closed, with its title.
pub(crate) const BEHIND_A_LINK: usize = 8 * 1024;

/// A shorter text can't be over any limit of the library except the one for tags, which it bears.
pub(crate) const MAY_BE_TOO_MUCH: usize = 4 * 1024;
