//! What "Show all" opens: a copy of what a row had at that moment. The chat goes on without it.

use std::collections::HashMap;

use phone_words::{Align, Around, Block, Named, StyledText, TableRow, Tags, Written};

use crate::events::Repository;

/// What of a row is opened alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AllOf {
    /// A long piece of code or a long table.
    Block {
        /// The number of the block.
        block: u32,
        /// The way to a block inside of it, as in [`phone_words::Change`].
        within: Vec<u32>,
    },
    /// Everything that the Fonso has written in the row.
    Reply,
}

/// What the row had when it was opened. Reading it again takes a moment, so [`read`](Self::read) is for a thread that may take its time.
#[derive(Clone)]
pub struct RowCopy {
    /// The language's word of a piece of code, as the Fonso has written it.
    pub language: Option<String>,
    /// It's a table.
    pub is_a_table: bool,
    pub(crate) source: String,
    pub(crate) tags: Tags,
    /// The place of the block, and the way inside. `None` for all of them.
    pub(crate) place: Option<(usize, Vec<u32>)>,
    pub(crate) called: Called,
}

/// Without the words.
impl std::fmt::Debug for RowCopy {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("RowCopy").finish_non_exhaustive()
    }
}

/// Who was called how at that moment.
#[derive(Clone, Default)]
pub(crate) struct Called {
    pub names: HashMap<String, Named>,
    pub repository: Option<Repository>,
    pub links_ids: bool,
}

/// The whole of something, for a page of its own.
#[derive(Clone, Debug, PartialEq)]
pub enum WholeText {
    /// A piece of code.
    Code(String),
    /// A table.
    Table {
        /// How each column is set.
        columns: Vec<Align>,
        /// The names of the columns.
        head: Vec<StyledText>,
        /// All rows.
        rows: Vec<TableRow>,
    },
    /// The blocks of a reply.
    Reply(Vec<Block>),
}

impl RowCopy {
    /// Copies a block from finished Markdown that has no room names. The preview decides what can be opened. The document reader
    /// parses the source on its own thread so that other commands can go on while it reads.
    pub fn from_written(source: &str, shown: &Written, block: u32, within: &[u32]) -> Option<Self> {
        Self::from_finished(source, shown, block, within, Called::default())
    }

    /// The same kind of snapshot for a post, with the room's names at the time of the tap.
    pub fn from_room(
        source: &str,
        shown: &Written,
        block: u32,
        within: &[u32],
        names: HashMap<String, Named>,
    ) -> Option<Self> {
        let called = Called {
            names,
            links_ids: true,
            ..Called::default()
        };
        Self::from_finished(source, shown, block, within, called)
    }

    fn from_finished(
        source: &str,
        shown: &Written,
        block: u32,
        within: &[u32],
        called: Called,
    ) -> Option<Self> {
        let place = shown
            .blocks
            .binary_search_by_key(&block, |its| its.number)
            .ok()?;
        let (language, is_a_table) = match shown.blocks[place].block.inside(within)? {
            Block::Code { language, of, .. }
                if of.is_some() || language.eq_ignore_ascii_case("mermaid") =>
            {
                ((!language.is_empty()).then(|| language.clone()), false)
            }
            Block::Table { of: Some(_), .. } => (None, true),
            _ => return None,
        };
        Some(Self {
            language,
            is_a_table,
            source: source.to_owned(),
            tags: Tags::None,
            place: Some((place, within.to_vec())),
            called,
        })
    }

    /// Reads the text once more, with nothing left out. `None` when there's no code and no table at that place.
    pub fn read(&self) -> Option<WholeText> {
        let Self {
            source,
            tags,
            place,
            called,
            ..
        } = self;
        let Some((number, within)) = place else {
            let blocks = phone_words::whole_reply(source, *tags, called);
            return Some(WholeText::Reply(blocks));
        };
        match phone_words::whole(source, *tags, called, *number, within)? {
            Block::Code { text, .. } => Some(WholeText::Code(text.text)),
            Block::Table {
                columns,
                head,
                rows,
                ..
            } => Some(WholeText::Table {
                columns,
                head,
                rows,
            }),
            _ => None,
        }
    }
}

impl WholeText {
    /// Its words for the clipboard and for another app.
    pub fn plain(&self) -> String {
        match self {
            Self::Code(text) => text.clone(),
            Self::Table {
                columns,
                head,
                rows,
            } => phone_words::table(columns, head, rows),
            Self::Reply(blocks) => phone_words::plain(blocks),
        }
    }
}

impl Around for Called {
    fn who(&self, name: &str) -> Option<Named> {
        self.names.get(&name.to_lowercase()).cloned()
    }

    fn repository(&self) -> Option<(&str, &str, &str)> {
        let its = self.repository.as_ref()?;
        Some((&its.host, &its.owner, &its.name))
    }

    fn links_ids(&self) -> bool {
        self.links_ids
    }
}
