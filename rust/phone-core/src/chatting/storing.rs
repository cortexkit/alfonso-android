//! What the thread of the storage does with the kept chats.

use phone_chat::phone_display::Stored;
use phone_chat::{CardJob, Number, Ready, Recipe};
use phone_store::{Cache, Error, KeptChat};

/// Something about a chat in `cache.db`. What fails isn't tried again: everything in there can be read from the computers.
pub(crate) enum ChatJob {
    /// Read a chat, which takes a while for a long one. Answered with [`ChatStored::Loaded`] in any case.
    Load {
        number: Number,
        recipe: Box<Recipe>,
    },
    /// A job of its own, so that nobody waits for this writing in order to read.
    WasUsed(String),
    Keep(KeptChat, Vec<u8>),
    Forget(KeptChat),
    /// Something about the cards of the tools.
    Cards(CardJob),
}

pub(crate) enum ChatStored {
    Loaded {
        number: Number,
        ready: Option<Box<Ready>>,
        /// Whose chat it is, if there was one.
        page: Option<String>,
        error: Option<Error>,
    },
    /// What there was of the cards that were asked for. That's nothing after an error.
    CardsRead(Box<Stored>, Option<Error>),
    Failed(Error),
}

/// Does a job with the store, or without one when it isn't open.
pub(crate) fn work(job: ChatJob, cache: Result<&Cache, Error>) -> Option<ChatStored> {
    let done = match job {
        ChatJob::Load { number, recipe } => {
            let page = recipe.page.to_string();
            let read = cache.and_then(|cache| {
                let at = &recipe.at;
                cache.chat(&page, &at.harness, &at.session)
            });
            let (kept, error) = match read {
                Ok(kept) => (kept, None),
                Err(error) => (None, Some(error)),
            };
            // It makes no difference which computer had the chat when it was kept.
            let ready = kept.and_then(|(_, bytes)| recipe.read(&bytes));
            return Some(ChatStored::Loaded {
                number,
                page: ready.as_ref().map(|_| page),
                ready: ready.map(Box::new),
                error,
            });
        }
        ChatJob::WasUsed(page) => cache.and_then(|cache| cache.chat_was_used(&page)),
        ChatJob::Keep(chat, bytes) => cache.and_then(|cache| cache.keep_chat(&chat, &bytes)),
        ChatJob::Forget(chat) => {
            cache.and_then(|cache| cache.forget_chat(&chat.page, &chat.harness, &chat.session))
        }
        ChatJob::Cards(job) => return super::cards::work(job, cache),
    };
    done.err().map(ChatStored::Failed)
}
