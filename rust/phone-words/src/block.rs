//! The finished form of a text: blocks, their words, and what lies over the words.
//!
//! Every place in the words is counted in units of UTF-16, as Android counts.

use std::cmp::Reverse;
use std::ops::Range;

use crate::Misled;
use crate::Target;
use crate::change::{Inside, inside};

/// Stands in the words for something that has none of its own there: a badge, the output of a tool, a source. The style over it says
/// what it is.
pub const OBJECT: char = occipital_blocks::OBJECT;

/// A text as a screen has it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// Its blocks, the first [`BLOCKS`](crate::BLOCKS) of them.
    pub blocks: Vec<Numbered>,
    /// How many there are, when that's more than are here.
    pub of: Option<u32>,
}

/// A block with the number by which changes name it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Numbered {
    /// It belongs to what begins at one place of the text, for as long as the text is shown. A later block always has a higher one,
    /// and the number of a block that has gone never comes back.
    pub number: u32,
    /// The block.
    pub block: Block,
}

/// One block of a text in Markdown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// Words.
    Paragraph(StyledText),
    /// A heading.
    Heading {
        /// From 1, the largest, to 6.
        level: u8,
        /// Its words.
        text: StyledText,
    },
    /// Code on lines of its own.
    Code {
        /// The first word after the opening fence, or empty.
        language: String,
        /// The code, without the break after its last line. At first nothing lies over it. Its [`Style::Ink`]s come later, as
        /// [`Change::Styles`](crate::Change::Styles) of this block alone.
        text: StyledText,
        /// How many lines it has, when that's more than are here.
        of: Option<u32>,
    },
    /// A list.
    List {
        /// The number of the first item. `None` for one with bullets.
        start: Option<u64>,
        /// Its items.
        items: Vec<ListItem>,
    },
    /// A quote, with blocks of its own.
    Quote(Vec<Block>),
    /// A table. Nothing is said about how wide a column is: that follows from the words as they are drawn.
    Table {
        /// How each column is set. A row may have fewer cells.
        columns: Vec<Align>,
        /// The row on top.
        head: Vec<StyledText>,
        /// The other rows.
        rows: Vec<TableRow>,
        /// How many of these there are, when that's more than are here.
        of: Option<u32>,
    },
    /// A line across the text.
    Rule,
    /// A note on a card of its own.
    Callout {
        /// What it means.
        tone: Tone,
        /// Its title.
        title: Option<StyledText>,
        /// What stands on it.
        blocks: Vec<Block>,
    },
    /// A card for a page of the web.
    LinkCard {
        /// Its whole address, which a tap opens.
        address: String,
        /// The part of it that names the computer.
        host: String,
        /// The title.
        title: StyledText,
        /// A line about it.
        about: Option<StyledText>,
        /// What to say before opening, when the title names another site than the address leads to.
        misled: Option<Misled>,
    },
    /// Something that this version of the app can't draw. The screen has the sentence that says so.
    NotDrawn {
        /// What it is.
        what: Undrawn,
        /// What was written under it, or what it shows in words.
        words: Option<StyledText>,
    },
    /// Something that this version doesn't know, with all of its words in their order.
    Other(Vec<StyledText>),
}

/// A piece of code somewhere in a block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code<'a> {
    /// The way to it, as in [`Change::Styles`](crate::Change::Styles).
    pub within: Vec<u32>,
    /// The language's word, or empty.
    pub language: &'a str,
    /// The code, as far as it's given out.
    pub text: &'a StyledText,
}

/// An item of a list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListItem {
    /// Whether its box is checked, for an item that has one.
    pub task: Option<bool>,
    /// What stands in it.
    pub blocks: Vec<Block>,
}

/// A row of a table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableRow {
    /// Its cells, perhaps fewer than the table has columns.
    pub cells: Vec<StyledText>,
}

/// How a column is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// Nothing is said about it.
    Unset,
    /// To the left.
    Left,
    /// In the middle.
    Center,
    /// To the right.
    Right,
}

/// What a piece of a text means, for its color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Nothing in particular.
    Neutral,
    /// Good to know.
    Info,
    /// It went well.
    Success,
    /// It needs a look.
    Warning,
    /// It went wrong, or can.
    Danger,
    /// Beside the point.
    Muted,
}

/// What this version can't draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undrawn {
    /// A picture.
    Picture,
    /// Several pictures together.
    Pictures,
    /// A map.
    Map,
    /// A chart.
    Chart,
}

/// Words as a person reads them, without the marks of Markdown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StyledText {
    /// The words. [`OBJECT`] stands for something that has none.
    pub text: String,
    /// What lies over them, by where it begins. They can lie over each other, and then the outer one comes first.
    pub styles: Vec<Styled>,
}

/// Something that lies over some of the words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Styled {
    /// Which words, in units of UTF-16.
    pub letters: Range<u32>,
    /// What it is.
    pub style: Style,
}

/// What lies over words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Style {
    /// Bold.
    Strong,
    /// Italic.
    Emphasis,
    /// Struck through.
    Strikethrough,
    /// Code among words.
    Code,
    /// A link that leads somewhere. One that leads nowhere is only words.
    Link {
        /// Where. It's never [`Target::Nothing`]. Whether a file, an artifact or a question can be opened just now is known elsewhere.
        target: Target,
        /// The address stands in the text by itself.
        bare: bool,
    },
    /// Somebody is named, with the sign `@` among the words.
    Mention(Named),
    /// A badge, over one [`OBJECT`].
    Badge {
        /// Its words.
        words: String,
        /// What it means.
        tone: Tone,
    },
    /// Words in a color.
    Toned(Tone),
    /// What a tool has said is meant here, over one [`OBJECT`]. The phone doesn't show it.
    ToolOutput,
    /// The sentence before it comes from a source, over one [`OBJECT`]. The phone doesn't show it.
    Source,
    /// A part of a piece of code, for its color.
    Ink(Ink),
}

/// What a part of a piece of code means, for its color. The apps on the computers color their code by the same sixteen, so a line looks
/// the same everywhere. What has none is drawn as the text of the code: names of variables, for example.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ink {
    /// Words of the language, tags of a markup, selectors of CSS, and where a link leads.
    Keyword,
    /// A text in quotes.
    String,
    /// Numbers, yes and no, other constants, and the names of labels and namespaces.
    Number,
    /// Remarks.
    Comment,
    /// Types, classes and components.
    Type,
    /// Functions where they are called or written.
    Function,
    /// Members of a record, and the keys of JSON.
    Property,
    /// Brackets, commas and the signs before the items of a list.
    Punctuation,
    /// Lines that are new, in a change.
    Inserted,
    /// Lines that have gone.
    Deleted,
    /// What a function is given, where it's written. **Nobody gives it out today:** on the computer it has the color of the text, and a
    /// part that looks like the text would only cost time. It's here so that it can get a color.
    Parameter,
    /// A heading in Markdown.
    Heading,
    /// The words of a link in Markdown.
    Link,
    /// Signs that calculate or compare.
    Operator,
    /// A pattern for a search.
    Regex,
    /// Attributes of a markup, and classes of CSS.
    Attribute,
}

/// Who is named by a mention.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Named {
    /// The Fonso with this id. Its picture is known by the id.
    Fonso(String),
    /// The person who holds the phone.
    You,
    /// Everybody in the room.
    Everybody,
}

impl StyledText {
    /// Words with nothing over them.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            styles: Vec::new(),
        }
    }

    /// Puts words with what lies over them behind the first `from` units of these, in the place of whatever stands there now. What
    /// ends before that place stays, and everything else that lies over the words is named by `styles`.
    ///
    /// `known` is a place in this text that isn't behind `from`, in bytes and in units. The search for `from` begins there.
    pub(crate) fn goes_on(
        &mut self,
        known: (usize, u32),
        from: u32,
        words: &str,
        styles: &[Styled],
    ) -> bool {
        let (bytes, units) = known;
        let Some(at) = byte_at(&self.text[bytes..], from - units) else {
            return false;
        };
        let at = bytes + at;
        self.text.truncate(at);
        self.text.push_str(words);
        self.styles.retain(|its| its.letters.end < from);
        self.styles.extend_from_slice(styles);
        in_order(&mut self.styles);
        true
    }
}

impl From<String> for StyledText {
    fn from(text: String) -> Self {
        Self::plain(text)
    }
}

impl Written {
    /// Where its links lead, each once, in their order. For the steps of a text that grows there's
    /// [`Change::targets`](crate::Change::targets).
    pub fn targets(&self) -> Vec<&Target> {
        let texts = self.blocks.iter().flat_map(|its| its.block.texts());
        targets(texts.flat_map(|text| &text.styles))
    }
}

pub(crate) fn targets<'a>(styles: impl Iterator<Item = &'a Styled>) -> Vec<&'a Target> {
    let mut found = Vec::new();
    for its in styles {
        if let Style::Link { target, .. } = &its.style
            && !found.contains(&target)
        {
            found.push(target);
        }
    }
    found
}

/// By where they begin, the outer one first.
pub(crate) fn in_order(styles: &mut [Styled]) {
    styles.sort_by_key(|its| (its.letters.start, Reverse(its.letters.end)));
}

/// How long a text is for the screen.
pub(crate) fn units(text: &str) -> u32 {
    let units: usize = text.chars().map(char::len_utf16).sum();
    u32::try_from(units).unwrap_or(u32::MAX)
}

/// The byte at which this unit of UTF-16 begins. `None` inside of a sign and behind the end.
pub(crate) fn byte_at(text: &str, unit: u32) -> Option<usize> {
    // Most texts have only letters of one byte, and then there's nothing to look for.
    if text.is_ascii() {
        return (unit as usize <= text.len()).then_some(unit as usize);
    }
    let mut units = 0;
    for (at, sign) in text.char_indices() {
        if units >= unit {
            return (units == unit).then_some(at);
        }
        units += sign.len_utf16() as u32;
    }
    (units == unit).then_some(text.len())
}

impl Block {
    /// Its texts in the order in which one reads, those of blocks inside included.
    pub fn texts(&self) -> Vec<&StyledText> {
        let mut out = Vec::new();
        self.each_text(&mut |text| out.push(text));
        out
    }

    pub(crate) fn each_text<'a>(&'a self, to: &mut dyn FnMut(&'a StyledText)) {
        match self {
            Self::Paragraph(text) | Self::Heading { text, .. } | Self::Code { text, .. } => {
                to(text);
            }
            Self::List { items, .. } => {
                for block in items.iter().flat_map(|item| &item.blocks) {
                    block.each_text(to);
                }
            }
            Self::Quote(blocks) => {
                for block in blocks {
                    block.each_text(to);
                }
            }
            Self::Table { head, rows, .. } => {
                head.iter().for_each(&mut *to);
                rows.iter().flat_map(|row| &row.cells).for_each(to);
            }
            Self::Rule => {}
            Self::Callout { title, blocks, .. } => {
                title.iter().for_each(&mut *to);
                for block in blocks {
                    block.each_text(to);
                }
            }
            Self::LinkCard { title, about, .. } => {
                to(title);
                about.iter().for_each(to);
            }
            Self::NotDrawn { words, .. } => words.iter().for_each(to),
            Self::Other(texts) => texts.iter().for_each(to),
        }
    }

    /// The block to which this way leads, as in [`Change`](crate::Change). Itself for an empty one.
    pub fn inside(&self, within: &[u32]) -> Option<&Block> {
        match inside(self, within)? {
            Inside::Block(block) => Some(block),
            Inside::Blocks(_) => None,
        }
    }

    /// The pieces of code in it, itself or inside, in their order.
    pub fn codes(&self) -> Vec<Code<'_>> {
        fn all<'a>(blocks: &'a [Block], within: &mut Vec<u32>, out: &mut Vec<Code<'a>>) {
            for (nth, block) in blocks.iter().enumerate() {
                within.push(nth as u32);
                one(block, within, out);
                within.pop();
            }
        }
        fn one<'a>(block: &'a Block, within: &mut Vec<u32>, out: &mut Vec<Code<'a>>) {
            match block {
                Block::Code { language, text, .. } => out.push(Code {
                    within: within.clone(),
                    language,
                    text,
                }),
                Block::List { items, .. } => {
                    for (nth, item) in items.iter().enumerate() {
                        within.push(nth as u32);
                        all(&item.blocks, within, out);
                        within.pop();
                    }
                }
                Block::Quote(blocks) | Block::Callout { blocks, .. } => all(blocks, within, out),
                _ => {}
            }
        }
        let mut out = Vec::new();
        one(self, &mut Vec::new(), &mut out);
        out
    }

    /// How many units of UTF-16 its words have.
    pub fn letters(&self) -> u32 {
        let mut letters = 0;
        self.each_text(&mut |text| letters += units(&text.text));
        letters
    }

    /// About how many bytes it takes on its way to a screen.
    pub fn weight(&self) -> usize {
        let mut bytes = 32;
        self.each_text(&mut |text| bytes += weight_of(&text.text, &text.styles));
        match self {
            Self::List { items, .. } => bytes + 16 * items.len(),
            Self::LinkCard {
                address, misled, ..
            } => bytes + 2 * address.len() + weight_of_misled(misled),
            _ => bytes,
        }
    }
}

pub(crate) fn weight_of(text: &str, styles: &[Styled]) -> usize {
    let styles = styles.iter().map(|its| match &its.style {
        Style::Link { target, .. } => 32 + weight_of_target(target),
        Style::Badge { words, .. } => 32 + words.len(),
        _ => 24,
    });
    16 + text.len() + styles.sum::<usize>()
}

fn weight_of_target(target: &Target) -> usize {
    match target {
        Target::Web { address, misled } => address.len() + weight_of_misled(misled),
        Target::Artifact { id, words } => id.len() + words.as_ref().map_or(0, |s| s.len()),
        Target::Question(it) => it.len(),
        Target::File { path, .. } => path.len(),
        Target::Nothing => 0,
    }
}

fn weight_of_misled(misled: &Option<Misled>) -> usize {
    misled.as_ref().map_or(0, |its| {
        its.says.len() + its.leads.len() + its.address.len()
    })
}
