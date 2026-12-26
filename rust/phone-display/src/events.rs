//! What goes in and what comes out.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};

use crate::card::{Page, Row};
use crate::facts::{Call, Needs, PageCall};

/// The version of a tool whose card draws a call, as the call's entry names it (`schemaPin`).
pub type Pin = Arc<str>;

/// What a template is known by: the checksum of its bytes, with `sha256:` before it.
pub type Digest = Arc<str>;

/// Names a call among those of its chat, for as long as its row is there. The entry's own name will do.
pub type CallName = Arc<str>;

/// An open chat, by any name that the caller has for it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChatId(pub Arc<str>);

/// The body of an answer, as it came.
#[derive(Clone, PartialEq, Eq)]
pub struct Body(pub Vec<u8>);

/// Its length only.
impl fmt::Debug for Body {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Body({} bytes)", self.0.len())
    }
}

/// One question to a computer, from [`Action::Ask`] to [`Event::Answered`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct QuestionId(pub(crate) u64);

/// A call whose row is on the screen or near it.
#[derive(Clone, Debug, PartialEq)]
pub struct Want {
    /// Its name.
    pub name: CallName,
    /// The tool's pin. `None` if the entry has none.
    pub pin: Option<Pin>,
    /// What is known of it.
    pub call: Arc<Call>,
    /// Some of its row can be seen.
    pub on_screen: bool,
}

/// A chat that the person opens.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    /// The chat.
    pub chat: ChatId,
    /// The computer that has it, if that is known.
    pub computer: Option<ComputerKey>,
    /// The pins of all calls that the phone holds of it, those of the newest calls first.
    pub pins: Vec<Pin>,
    /// The chat shows what stands below the line of a call.
    pub previews: bool,
}

/// Something that has happened.
///
/// An event about something that is over changes nothing, so the caller needn't sort them out.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The person opens a chat. For one that's open already, it begins anew.
    Opened(Opening),
    /// The chat is at another computer from now on.
    Moved(ChatId, ComputerKey),
    /// The chat shows what stands below the line of a call, or doesn't any more. All its rows are made anew.
    Previews(ChatId, bool),
    /// The calls whose rows are on the screen, and those before and after them, in the chat's order. It's always the whole list,
    /// and the same one once more costs nothing worth counting.
    Rows(ChatId, Vec<Want>),
    /// The page of a call is open, and this is known of it now. `None` when it was closed.
    Page(ChatId, Option<Box<PageCall>>),
    /// The chat was closed.
    Closed(ChatId),

    /// The computer answers, in a session that has just begun.
    Answers(ComputerKey),
    /// The computer doesn't answer any more, or its session is over. Everything that was asked in it is over, too.
    Silent(ComputerKey),
    /// No computer answers any more, as after a time in the back of the phone. One after the other, the last ones would still be asked for
    /// what the first one had been asked for.
    AllSilent,
    /// A question has ended: with this answer, or with `None` if it was refused, too slow or failed.
    Answered(QuestionId, Option<Body>),

    /// The answer to [`Action::Read`]: whatever of it the store has.
    Read(Box<Stored>),

    /// Nothing but the time. To be sent when [`Cards::wake_at`](crate::Cards::wake_at) has come, after everything else that
    /// waits.
    Tick,
}

/// What was read from the phone's store.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stored {
    /// Views, by their pins, in the form of [`KeptView::body`].
    pub views: Vec<(Pin, Vec<u8>)>,
    /// Templates, by their digests.
    pub templates: Vec<(Digest, Vec<u8>)>,
}

/// A view that goes into the phone's store. There is one for each pin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptView {
    /// Its pin.
    pub pin: Pin,
    /// How often its maker has made it better.
    pub revision: u64,
    /// The template of its row.
    pub row: Option<Digest>,
    /// The template of its page.
    pub page: Option<Digest>,
    /// All of it, in this crate's own form.
    pub body: Vec<u8>,
}

/// One call to a computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// The service on the computer.
    pub service: &'static str,
    /// The operation.
    pub operation: &'static str,
    /// The parameters: the text of a JSON object.
    pub params: String,
}

/// Something to be done, in the order given.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// This row shows this from now on. It's said once for each call that comes near the screen, and then only when it
    /// differs from before. A row that is far away isn't kept up to date: it's said anew when it comes back, before anybody
    /// sees it.
    Show {
        /// The chat.
        chat: ChatId,
        /// The call.
        call: CallName,
        /// What to show.
        row: Row,
    },
    /// The page of the call that is open in this chat shows this from now on.
    ShowPage {
        /// The chat.
        chat: ChatId,
        /// What to show.
        page: Page,
        /// What the call itself calls the Fonsos on the page, by their ids. It counts for those whose names the phone doesn't know.
        names: BTreeMap<String, String>,
    },
    /// The page that is open in this chat has a template, and it reads these beside the call. It's said once, before the first
    /// page that the template makes, and not at all for one that reads nothing. What comes of it goes into the next
    /// [`Event::Page`].
    PageNeeds {
        /// The chat.
        chat: ChatId,
        /// What it reads.
        needs: Needs,
    },
    /// Everything that the phone has for the first rows of this chat is here, or it takes too long. The chat can be drawn. It's
    /// said once for each [opening](Event::Opened), after the rows.
    Ready(ChatId),

    /// Ask a computer something, beside everything else. Answered with [`Event::Answered`].
    Ask {
        /// The number of this question.
        question: QuestionId,
        /// The computer.
        computer: ComputerKey,
        /// What to call.
        ask: Ask,
        /// After this time the answer isn't needed any more.
        time: Millis,
    },

    /// Read these from the store. They count as used just now. Answered with [`Event::Read`], also when none of them is there,
    /// and nothing else is read before that.
    Read {
        /// Views, by their pins.
        views: Vec<Pin>,
        /// Templates, by their digests.
        templates: Vec<Digest>,
    },
    /// Write this template into the store. It never changes.
    KeepTemplate(Digest, Arc<[u8]>),
    /// Write this view into the store, in the place of the one that its pin has. It counts as used just now.
    KeepView(KeptView),
    /// Delete these. One that isn't there is no failure.
    Delete {
        /// Views, by their pins.
        views: Vec<Pin>,
        /// Templates, by their digests.
        templates: Vec<Digest>,
    },
}
