//! Every span and every limit of this crate.

use phone_merge::Millis;

const SECOND: Millis = 1_000;

/// So many calls that aren't on the screen are prepared in one turn.
///
/// What's on the screen is always prepared whole, because it has to be there before the first drawing. The thread that does it
/// serves the connections and the person's taps, too, and on a cheap phone one card can take some milliseconds.
pub(crate) const BESIDE_IN_A_TURN: usize = 8;

/// So many calls before the first and after the last one on the screen are prepared.
pub(crate) const AROUND: usize = 20;

/// A chat isn't drawn before its cards were read from the phone's store, but it doesn't wait for them longer than this.
pub(crate) const STORE: Millis = 50;

/// So many pins stand in one question at most. The service refuses more.
pub(crate) const PINS: usize = 64;

/// So many templates are asked for at the same time at one computer.
pub(crate) const TEMPLATES: usize = 4;

/// After this time the answer to a question isn't needed any more.
pub(crate) const CALL: Millis = 30 * SECOND;

/// The end of a call is always reported. This only keeps a pin from being left alone for ever if the caller loses a report.
pub(crate) const REPORT: Millis = 10 * SECOND;

/// So many views are kept in the store. All makers together have about fifty.
pub(crate) const VIEWS: usize = 256;

/// When the templates in memory have more bytes than this together, only those stay that a row or a page needs. Fifty of today
/// have 200 KB.
pub(crate) const MEMORY: usize = 4 * 1024 * 1024;

/// The longest answer that is looked at, in bytes.
pub(crate) const ANSWER: usize = 1024 * 1024;

/// How many signs a text of one line has at most. The library's catalog of parts allows a title no more.
pub(crate) const TITLE: usize = 200;
/// A line below a title.
pub(crate) const DETAIL: usize = 300;
/// A small label.
pub(crate) const LABEL: usize = 64;
/// A short piece of code, and a cell of a table.
pub(crate) const CELL: usize = 256;

/// A text in the box below a row has so many signs at most. More never fits into three lines.
pub(crate) const BELOW: usize = 600;
/// The box below a row has so many lines at most.
pub(crate) const BELOW_LINES: u32 = 3;
/// Lines of so many columns stay one line on every phone, in the largest font that this app is made for.
pub(crate) const SHORT: usize = 28;

/// So many lines of a source text, of changes or of matches stand on one page.
pub(crate) const LINES: usize = 2_000;
/// A line of a source text has so many signs at most. Nobody reads a longer one, and drawing it takes long.
pub(crate) const LINE: usize = 2_000;
/// So many rows of a table or a list stand on one page.
pub(crate) const ROWS: usize = 500;
/// So many columns a table has at most.
pub(crate) const COLUMNS: usize = 8;

/// A page of a tool whose maker has drawn none has so many lines of text at most, all of its parts together.
///
/// A maker's page can't become larger than what the library lets a template write. These pages are made from the call itself,
/// which can hold megabytes, and a phone has to lay out all of it before the first showing.
pub(crate) const TOOL_LINES: usize = LINES;
/// The same in bytes, because a single line can be as long as the whole text. It's as much as Copy takes at once.
pub(crate) const TOOL_TEXT: usize = 256 * 1024;
/// Such a page has so many parts at most. A call can name thousands of files or notes, each of which is a part.
pub(crate) const TOOL_PARTS: usize = 500;
/// A longer JSON text isn't laid out, because that needs a second one of its size in memory.
pub(crate) const LAID_OUT: usize = ANSWER;
