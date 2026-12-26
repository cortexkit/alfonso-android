//! What stands above the field while a post is answered.

use phone_rooms::Answered;

use crate::support::*;

/// The same words stand above the field as in the row of the answer later, also when nobody can read the post any more.
#[test]
fn what_stands_above_the_field_while_a_post_is_answered() {
    let room = room_of(&[
        post(1, "Ada", "Ada \u{2192} **Look**"),
        event(2, "enter", author("Cy"), json!({})),
    ]);
    let answers = room.answers(1, nobody);
    let Answered::Here { author, beginning } = &answers.post else {
        panic!("it's here");
    };
    assert_eq!((answers.seq, author.name.as_deref()), (1, Some("Ada")));
    assert_eq!(&**beginning, "Look");
    assert_eq!(room.answers(2, nobody).post, Answered::Gone);
    assert_eq!(room.answers(99, nobody).post, Answered::Gone);
}
