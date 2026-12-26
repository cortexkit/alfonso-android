//! What goes between the commands and the screen: what the person does, and what they see.

use std::fmt;

use phone_commands::{CommandKey, Given, Page, PreviewId};

use super::Commanding;
use crate::pages::PageNumber;

/// What the person does with commands in the open chat. **Each names the number of the chat's page,** as an input on the chat itself
/// does.
#[derive(Clone, PartialEq, Eq)]
pub enum OnCommands {
    /// What stands in the message field now. To be said while it begins with `/`, after each letter, and once when it doesn't any more. A
    /// text without it is nobody's business here.
    Field {
        /// The text.
        text: String,
        /// There's also a quote, a file or a photo, and no command takes those.
        has_more: bool,
    },
    /// They choose a command from the list. When it's taken, [`CommandsFacts::emptied`] rises, and it stands in
    /// [`Page::card`](phone_commands::Page::card).
    Pick(CommandKey),
    /// They take the command out of the field.
    Drop,
    /// They change a value.
    Set {
        /// The [key](phone_commands::Row::key) of its row.
        key: String,
        /// What stands there now.
        given: Given,
    },
    /// They press "Run". **The [`id`](crate::Command::id) of its command is the number of this press for ever:** the service recognizes a
    /// repeated run by it. So each press gets a new one, as every command does.
    Press {
        /// The [preview](phone_commands::Shown::id) that was on the screen.
        seen: PreviewId,
        /// They have held the button for its whole time, [`HOLD`](phone_commands::HOLD).
        held: bool,
    },
    /// They have read how the last run has ended, and it goes from the page.
    Dismiss,
}

/// Without what was typed.
impl fmt::Debug for OnCommands {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Field { text, has_more } => {
                write!(f, "Field({} bytes, has_more: {has_more})", text.len())
            }
            Self::Pick(command) => write!(f, "Pick({command:?})"),
            Self::Drop => f.write_str("Drop"),
            Self::Set { key, given } => write!(f, "Set({key}, {given:?})"),
            Self::Press { seen, held } => write!(f, "Press({seen:?}, held: {held})"),
            Self::Dismiss => f.write_str("Dismiss"),
        }
    }
}

/// Everything about commands in the open chat. Each one takes the place of the last one, and an empty one shows nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandsFacts {
    /// What there is to see.
    pub page: Page,
    /// So often a command has taken the place of the text in the message field since the chat was opened. When it's more than in the last
    /// page, the field is emptied, and so is its draft. A page that comes once more empties nothing a second time.
    pub emptied: u32,
}

/// What the screen has.
#[derive(Default)]
pub(super) struct Told {
    number: Option<PageNumber>,
    /// The last one that was sent to the screen. A chat begins without any, so an empty first one isn't sent.
    last: CommandsFacts,
    emptied: u32,
    may_differ: bool,
    is_lost: bool,
}

impl Told {
    /// The chat's page with this number is on the screen now, or no chat is.
    pub fn is_of(&mut self, number: Option<PageNumber>) {
        *self = Self {
            number,
            may_differ: true,
            ..Self::default()
        };
    }

    pub fn may_differ(&mut self) {
        self.may_differ = true;
    }

    pub fn empties_the_field(&mut self) {
        self.emptied += 1;
        self.may_differ = true;
    }
}

impl Commanding {
    /// Whether there may be something new for the screen.
    pub fn may_have_news(&self) -> bool {
        self.page.number.is_some() && self.page.may_differ
    }

    /// The page if it's another one than the screen has, with the number of the chat's page.
    pub fn take_page(&mut self) -> Option<(PageNumber, CommandsFacts)> {
        let number = self.page.number?;
        self.page.may_differ = false;
        let page = CommandsFacts {
            page: self.machine.page(),
            emptied: self.page.emptied,
        };
        if page == self.page.last && !std::mem::take(&mut self.page.is_lost) {
            return None;
        }
        self.page.is_lost = false;
        self.page.last = page.clone();
        Some((number, page))
    }

    /// The screen has lost the page.
    pub fn starts_over(&mut self) {
        self.page.is_lost = true;
        self.page.may_differ = true;
    }
}
