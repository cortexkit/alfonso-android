//! The posts as they are drawn.

use std::sync::Arc;

use phone_rooms::PostRow;
use phone_words::{Named, Style};

use crate::support::{Value, page, post, posts, room_of};

fn named(post: &PostRow) -> Vec<Named> {
    let texts = post.written.blocks.iter().flat_map(|its| its.block.texts());
    let styles = texts.flat_map(|text| &text.styles);
    let named = styles.filter_map(|its| match &its.style {
        Style::Mention(named) => Some(named.clone()),
        _ => None,
    });
    named.collect()
}

#[test]
fn a_post_is_drawn_without_its_marks_and_without_its_authors_name() {
    let log = [post(
        1,
        "Ada",
        "Ada \u{2192} **Done**, see example/garden#4",
    )];
    let page = page(&room_of(&log));
    let post = posts(&page)[0];
    assert_eq!(post.written.plain(), "Done, see example/garden#4");
    let texts = post.written.blocks[0].block.texts();
    assert!(matches!(texts[0].styles[0].style, Style::Strong));
    assert!(matches!(texts[0].styles[1].style, Style::Link { .. }));
}

/// The members, the person and everybody. Somebody who isn't in the room can't be called, even if the phone knows them.
#[test]
fn who_is_called_in_a_room() {
    let log = [post(1, "Ada", "@bo, @Robin, @all and @Nobody")];
    let page = page(&room_of(&log));
    let bo = Named::Fonso("ag_bo".into());
    assert_eq!(named(posts(&page)[0]), [bo, Named::You, Named::Everybody]);
}

/// Making the page again draws no post again, but for one in which a name means somebody else now.
#[test]
fn a_post_is_drawn_once() {
    let log: Vec<Value> = (1..=20)
        .map(|seq| match seq {
            7 => post(seq, "Ada", "**words** for @Beatrice"),
            _ => post(seq, "Ada", "**words** for @all and @Nobody"),
        })
        .collect();
    let room = room_of(&log);
    let one = page(&room);
    let other = room.page(|fonso| (fonso.as_str() == "ag_bo").then(|| "Beatrice".into()));
    for (one, other) in posts(&one).iter().zip(posts(&other)) {
        assert_eq!(Arc::ptr_eq(&one.written, &other.written), one.seq != 7);
    }
    assert_eq!(named(posts(&other)[6]), [Named::Fonso("ag_bo".into())]);
}
