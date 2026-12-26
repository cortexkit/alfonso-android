//! The cards that the makers of the tools have drawn, between the chats and `cache.db`. Which are kept is decided in `phone-display`.

use phone_chat::CardJob;
use phone_chat::phone_display::{Found, FoundView, KeptView, Pin, Stored};
use phone_store::{Cache, Error, KeptCardView, KeptCards};

use super::ChatStored;

/// What the storage has of them at the start.
pub(super) fn found(kept: KeptCards) -> Found {
    let views = kept.views.into_iter().map(|its| FoundView {
        pin: its.pin.into(),
        revision: its.revision,
        row: its.row.map(Into::into),
        page: its.page.map(Into::into),
    });
    Found {
        views: views.collect(),
        templates: kept.templates.into_iter().map(Into::into).collect(),
    }
}

fn names(all: &[Pin]) -> Vec<&str> {
    all.iter().map(|its| &**its).collect()
}

/// Does a job on the thread of the storage.
pub(super) fn work(job: CardJob, cache: Result<&Cache, Error>) -> Option<ChatStored> {
    let done = match job {
        CardJob::Read { views, templates } => {
            let read = cache.and_then(|its| its.card_bytes(&names(&views), &names(&templates)));
            // The chat waits for a word in any case, also when that is that there's nothing.
            let (bytes, error) = match read {
                Ok(bytes) => (bytes, None),
                Err(error) => (Default::default(), Some(error)),
            };
            let named = |all: Vec<(String, Vec<u8>)>| {
                let all = all.into_iter();
                all.map(|(name, bytes)| (name.into(), bytes)).collect()
            };
            let stored = Stored {
                views: named(bytes.views),
                templates: named(bytes.templates),
            };
            return Some(ChatStored::CardsRead(Box::new(stored), error));
        }
        CardJob::KeepView(view) => {
            let KeptView {
                pin,
                revision,
                row,
                page,
                body,
            } = view;
            let head = KeptCardView {
                pin: pin.to_string(),
                revision,
                row: row.map(|its| its.to_string()),
                page: page.map(|its| its.to_string()),
            };
            cache.and_then(|its| its.keep_card_view(&head, &body))
        }
        CardJob::KeepTemplate(digest, bytes) => {
            cache.and_then(|its| its.keep_card_template(&digest, &bytes))
        }
        CardJob::Delete { views, templates } => {
            cache.and_then(|its| its.drop_cards(&names(&views), &names(&templates)))
        }
    };
    done.err().map(ChatStored::Failed)
}
