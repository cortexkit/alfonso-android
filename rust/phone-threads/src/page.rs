use std::sync::Arc;

use phone_words::Written;

/// What the screen does while showing the conversation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OnThread {
    /// The screen is close to the top.
    Older,
    /// The screen is close to the bottom of the loaded messages.
    Newer,
    /// Whether the last loaded message is in view. Only when there is no newer cursor is this the end.
    AtEnd(bool),
    /// The person taps to read earlier messages after an automatic read failed.
    RetryOlder,
    /// Read again after a failure.
    Retry,
}

/// The result of reading the conversation, apart from an older-page failure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// No answer yet.
    #[default]
    Loading,
    /// The computer answered, possibly with no messages.
    Read,
    /// No usable answer to what the person has opened or scrolled to. Messages that were read before can still be shown. A look at the newest
    /// ones that fails isn't one of these, because it's repeated by itself.
    Failed,
    /// This computer does not allow this phone to read the conversation.
    Refused,
}

/// What the phone has asked for now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The initial page, at the tapped message or at the end.
    Opening,
    /// At the top.
    Older,
    /// At the bottom of an older window.
    Newer,
    /// Rechecking the latest messages.
    Refresh,
}

/// Each message stands on its author's side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The Fonso whose chat opened the conversation, on the right.
    Chat,
    /// The other Fonso, on the left.
    Other,
}

/// The urgency that a message shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Urgency {
    /// High urgency.
    High,
    /// Low priority.
    Low,
}

/// A finished message, with its stable list key and Markdown blocks.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    /// Its peer message id, not its chat row's id.
    pub id: Arc<str>,
    /// Unix milliseconds, from the computer that holds the message.
    pub sent_at: i64,
    /// What the Fonso wrote.
    pub words: Arc<Written>,
    /// Only priorities that get a label.
    pub urgency: Option<Urgency>,
}

/// Adjacent messages by one author, oldest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// Which Fonso wrote them.
    pub side: Side,
    /// Their messages, oldest first.
    pub messages: Vec<Arc<Message>>,
    /// The time below the group, that of its last message.
    pub sent_at: i64,
}

/// The whole conversation window; rows stay while new pages are read.
#[derive(Clone, Debug, Default)]
pub struct ThreadPage {
    /// Whether the conversation has been read or cannot be read.
    pub phase: Phase,
    /// The one read in flight, if any.
    pub reading: Option<Reading>,
    /// The tapped message if the opening answer had it. The screen scrolls and briefly marks it once per opening.
    pub anchor: Option<Arc<str>>,
    /// The loaded part of the conversation, oldest first.
    pub groups: Arc<[Group]>,
    /// There is more at the top.
    pub more_older: bool,
    /// There is more at the bottom.
    pub more_newer: bool,
    /// Reading earlier messages failed; offer an explicit retry at the top.
    pub older_failed: bool,
}

impl PartialEq for ThreadPage {
    fn eq(&self, other: &Self) -> bool {
        self.phase == other.phase
            && self.reading == other.reading
            && self.anchor == other.anchor
            && self.more_older == other.more_older
            && self.more_newer == other.more_newer
            && self.older_failed == other.older_failed
            && (Arc::ptr_eq(&self.groups, &other.groups) || self.groups == other.groups)
    }
}
