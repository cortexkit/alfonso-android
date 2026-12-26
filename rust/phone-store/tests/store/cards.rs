//! The cards that the makers of the tools have drawn, in `cache.db`.

use phone_store::{CardBytes, KeptCardView};

use crate::support::*;

fn view(pin: &str, revision: u64) -> KeptCardView {
    KeptCardView {
        pin: pin.into(),
        revision,
        row: Some(format!("sha256:{pin}-row")),
        page: None,
    }
}

#[test]
fn cards_come_back_with_the_longest_unused_first() {
    let folder = Folder::new();
    let cache = folder.open().cache;
    for (pin, body) in [("bash", "one"), ("read", "two"), ("edit", "three")] {
        cache
            .keep_card_view(&view(pin, 1), body.as_bytes())
            .unwrap();
    }
    cache.keep_card_template("sha256:a", b"a template").unwrap();
    cache
        .keep_card_template("sha256:b", b"another one")
        .unwrap();
    // The first one is read, so it counts as used now.
    let read = cache
        .card_bytes(&["bash", "unknown"], &["sha256:b", "sha256:c"])
        .unwrap();
    assert_eq!(read.views, [("bash".to_owned(), b"one".to_vec())]);
    assert_eq!(
        read.templates,
        [("sha256:b".to_owned(), b"another one".to_vec())]
    );
    // A better one takes the place of the old one.
    cache.keep_card_view(&view("read", 2), b"better").unwrap();
    drop(cache);
    let store = folder.open();
    let views = [view("edit", 1), view("bash", 1), view("read", 2)];
    assert_eq!(store.cards.views, views);
    assert_eq!(store.cards.templates, ["sha256:a", "sha256:b"]);
    let read = store.cache.card_bytes(&["read"], &[]).unwrap();
    assert_eq!(read.views[0].1, b"better");

    (store.cache)
        .drop_cards(&["bash", "unknown"], &["sha256:a"])
        .unwrap();
    drop(store);
    let cards = folder.open().cards;
    assert_eq!(cards.views, [view("edit", 1), view("read", 2)]);
    assert_eq!(cards.templates, ["sha256:b"]);
}

/// Everything in this file can be asked for again, so losing the file is no failure, and the next card that is written begins a new file.
#[test]
fn a_cache_that_was_thrown_away_has_no_cards_and_takes_new_ones() {
    let folder = Folder::new();
    let cache = folder.open().cache;
    cache.keep_card_view(&view("bash", 1), b"one").unwrap();
    cache.clear().unwrap();
    assert_eq!(
        cache.card_bytes(&["bash"], &["sha256:a"]),
        Ok(CardBytes::default())
    );
    cache.keep_card_view(&view("read", 1), b"two").unwrap();
    drop(cache);
    assert_eq!(folder.open().cards.views, [view("read", 1)]);
}
