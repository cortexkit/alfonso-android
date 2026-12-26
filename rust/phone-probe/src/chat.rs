//! The page of a chat as a screen has it. The rows are put together with [`phone_chat::apply`], which says what a batch means.

use std::collections::HashMap;

use phone_core::phone_chat::{
    self, Batch, CallState, Change, Edge, Facts, Key, Looking, Place, Row, Says, Shows,
};
use phone_core::{FonsoId, PageNumber};
use serde_json::{Map, Value, json};

use crate::rows;

/// The end of the key of each row that is a message of the person. What stands before it is the id of the message, from the tap on.
const MESSAGE: &str = ":person";

/// The page of one Fonso's chat, from one opening to the next.
pub struct Chat {
    pub fonso: FonsoId,
    /// The number of this opening. `None` until its first batch is there.
    pub number: Option<PageNumber>,
    /// The number of the opening before this one. A batch of it can still be on its way.
    former: Option<PageNumber>,
    pub rows: Vec<Row>,
    pub facts: Facts,
    /// The next batch comes at once.
    pub has_more: bool,
    /// So many batches have come, and in how many of them the page has gone to a place.
    pub batches: u64,
    pub moves: u64,
    /// The place that it has gone to last.
    pub place: Option<Place>,
    /// So many letters of each row are written. `None` when the script hasn't asked for any.
    pub words: Option<usize>,
    /// A message that goes again can get another id, and its row another key: the old one and the new one.
    renamed: HashMap<Key, Key>,
}

/// What has come of a batch.
pub enum Took {
    /// It belongs to an opening that is over.
    Nothing,
    /// It goes on from rows that aren't here, so the page has to come whole.
    Lost,
    /// This is new.
    News(Value),
}

impl Chat {
    /// The person opens it, in place of the chat that was open before.
    pub fn opened(fonso: FonsoId, words: Option<usize>, before: Option<Self>) -> Self {
        let former = before
            .as_ref()
            .and_then(|before| before.number.or(before.former));
        let same = before.filter(|before| before.fonso == fonso);
        let words = words.or(same.as_ref().and_then(|same| same.words));
        Self {
            fonso,
            number: None,
            former,
            rows: Vec::new(),
            facts: Facts::default(),
            has_more: false,
            batches: 0,
            moves: 0,
            place: None,
            words,
            renamed: same.map(|same| same.renamed).unwrap_or_default(),
        }
    }

    pub fn take(&mut self, number: PageNumber, batch: Batch) -> Took {
        if self.former == Some(number) || self.number.is_some_and(|its| its != number) {
            return Took::Nothing;
        }
        if batch.is_new {
            self.rows.clear();
        } else if self.number.is_none() {
            return Took::Lost;
        }
        if phone_chat::apply(&mut self.rows, &batch.changes).is_err() {
            self.number = None;
            return Took::Lost;
        }
        for change in &batch.changes {
            if let Change::Put {
                row,
                was: Some(was),
                ..
            } = change
                && was.ends_with(MESSAGE)
            {
                self.renamed.insert(was.clone(), row.key.clone());
            }
        }
        let is_first = self.number.replace(number).is_none();
        let facts = std::mem::replace(&mut self.facts, batch.facts);
        self.has_more = batch.has_more;
        self.batches += 1;

        let changes = batch.changes.iter();
        let changes = changes.filter_map(|change| rows::change(&self.rows, change, self.words));
        let mut news = Map::new();
        news.insert("fonso".to_owned(), self.fonso.as_str().into());
        if batch.is_new {
            news.insert("new".to_owned(), true.into());
        }
        news.insert("changes".to_owned(), changes.collect());
        if is_first || facts != self.facts {
            news.insert("facts".to_owned(), rows::facts(&self.facts));
        }
        if let Some(opens) = batch.opens {
            let place = match &opens.at {
                Place::End => json!("end"),
                Place::Row { key, .. } => json!({"row": &**key}),
            };
            news.insert("goes_to".to_owned(), place);
            self.moves += 1;
            self.place = Some(opens.at);
        }
        news.insert("rows".to_owned(), self.rows.len().into());
        Took::News(Value::Object(news))
    }

    /// The row of a message, by the id that it had when it was sent or that it has now.
    pub fn message(&self, id: &str) -> Option<&Row> {
        let mut key: Key = format!("{id}{MESSAGE}").into();
        // No message gets as many ids as this.
        for _ in 0..self.renamed.len() {
            let Some(new) = self.renamed.get(&key) else {
                break;
            };
            key = new.clone();
        }
        // While nobody looked, it can have got another id because its files went into the project. That one begins with the old one.
        let is_later = |row: &&Row| match &row.says {
            Says::Own(own) => (own.id.as_str().split_once("-p")).is_some_and(|(its, _)| its == id),
            _ => false,
        };
        let row = self.rows.iter().find(|row| row.key == key);
        row.or_else(|| self.rows.iter().find(is_later))
    }

    /// All rows that the page has just now are here, and there is a chat at all.
    pub fn is_settled(&self) -> bool {
        self.number.is_some() && !self.has_more && self.facts.shows != Shows::Nothing
    }

    /// The page stands at the chat's end, where new messages come.
    pub fn is_at_the_end(&self) -> bool {
        self.is_settled() && self.facts.below == Edge::Whole
    }
}

/// The id of the message that this row is.
pub fn message_of(row: &Row) -> Option<&str> {
    match &row.says {
        Says::Own(own) => Some(own.id.as_str()),
        Says::Person(_) => row.key.strip_suffix(MESSAGE),
        _ => None,
    }
}

/// Everything that this stretch of the chat has is on the page. The chat can still have older messages.
pub fn is_complete(chat: &Chat) -> bool {
    let is_there = chat.facts.is_current && chat.is_settled();
    is_there && !chat.facts.taking_in && chat.facts.looking == Looking::No
}

/// The Fonso doesn't work, nothing of its work is unfinished, and nothing that the person has written still waits for it. Without the
/// last part this would be true for a moment after each message, because the work begins only when the Fonso has it. A page that stands
/// at an older place of the chat doesn't know how its end is.
pub fn has_stopped_working(chat: &Chat) -> bool {
    let waits = |row: &Row| {
        let stands = rows::stands(row);
        matches!(stands, Some("on_its_way" | "waiting" | "taken"))
    };
    let is_unfinished = |row: &Row| match &row.says {
        Says::Call(call) => call.state == CallState::Runs,
        _ => row.flow().is_some_and(|flow| flow.grows),
    };
    let mut rows = chat.rows.iter();
    let is_over = !rows.any(|row| waits(row) || is_unfinished(row));
    chat.facts.is_current && chat.is_at_the_end() && !chat.facts.works && is_over
}
