//! What the screen has of the search in a chat.

use std::sync::Arc;

use phone_chat::{Chats, Hit, Search};

use super::SearchNews;
use crate::pages::PageNumber;

pub(in crate::chatting) struct SearchPage {
    pub number: PageNumber,
    /// The person has gone to a hit, and the chat lies over the search.
    pub at_a_hit: bool,
    /// Something lies over it, and it asks for nothing.
    pub is_covered: bool,
    /// The screen has nothing of it.
    is_new: bool,
    last: Option<Search>,
    /// The hits that the screen has. The rules make each hit once, so the same one is the same memory.
    shown: Vec<Arc<Hit>>,
}

impl SearchPage {
    pub fn new(number: PageNumber) -> Self {
        Self {
            number,
            at_a_hit: false,
            is_covered: false,
            is_new: true,
            last: None,
            shown: Vec::new(),
        }
    }

    pub fn starts_over(&mut self) {
        self.is_new = true;
    }

    /// While it's covered nobody looks, and what is new comes when it's shown again.
    pub fn has_news(&self, chats: &Chats) -> bool {
        !self.is_covered && (self.is_new || chats.has_news_of_search())
    }

    pub fn take(&mut self, chats: &mut Chats) -> Option<SearchNews> {
        self.last = chats.search().or(self.last.take());
        let Search {
            state,
            hits,
            has_more,
        } = self.last.clone()?;
        let same = |(shown, hit): (&Arc<Hit>, &Arc<Hit>)| Arc::ptr_eq(shown, hit);
        let goes_on = !std::mem::take(&mut self.is_new)
            && self.shown.len() <= hits.len()
            && self.shown.iter().zip(&hits).all(same);
        let new = if goes_on { self.shown.len() } else { 0 };
        let news = SearchNews {
            number: self.number,
            is_whole: !goes_on,
            state,
            hits: hits[new..].to_vec(),
            has_more,
        };
        self.shown = hits;
        Some(news)
    }
}
