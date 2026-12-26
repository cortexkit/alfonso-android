//! What new posts cost, and that they move nothing. A count says the same on every computer; a time doesn't.

use std::cell::Cell;

use phone_merge::{Change, changes};
use phone_rooms::Shown;

use crate::support::*;

#[test]
fn a_hundred_posts_in_ten_batches_only_come_in_at_the_end() {
    let log: Vec<Value> = (1..=50).map(|seq| post(seq, "Ada", "words")).collect();
    let mut room = room_of(&log);
    let watch = room.watch().expect("a watch");
    let mut before = page(&room);
    let mut batches = 0;
    for second in 0..10 {
        // Each post comes by itself, and the page is made once for all of them.
        for seq in 51 + second * 10..61 + second * 10 {
            let name = if seq % 3 == 0 { "Bo" } else { "Ada" };
            let new = notice(&[post(seq, name, "words")]);
            room.notice(watch.ticket, &bytes(&new)).expect("a notice");
        }
        assert_eq!((room.next_read(), room.watch()), (None, None));
        let now = page(&room);
        let steps = changes(&before.rows, &now.rows);
        batches += 1;
        assert!(
            steps.len() <= 11,
            "ten new rows, and the last one before them: {}",
            steps.len()
        );
        let last = before.rows.last().expect("a row").key.clone();
        for step in steps {
            match step {
                Change::Put { row, .. } => {
                    assert!(row.seq > before.rows.last().expect("a row").seq)
                }
                Change::Replace(row) => assert_eq!(row.key, last),
                Change::Remove(key) => panic!("{key:?} is gone"),
            }
        }
        before = now;
    }
    assert_eq!((batches, before.rows.len()), (10, 150));
}

#[test]
fn an_agreement_changes_one_row() {
    let log: Vec<Value> = (1..=50).map(|seq| post(seq, "Ada", "words")).collect();
    let mut room = room_of(&log);
    let watch = room.watch().expect("a watch");
    let before = page(&room);
    room.notice(
        watch.ticket,
        &bytes(&notice(&[agreement(51, author("Bo"), 20)])),
    )
    .expect("a notice");
    let steps = changes(&before.rows, &page(&room).rows);
    assert!(matches!(&steps[..], [Change::Replace(row)] if row.seq == Some(20)));
}

#[test]
fn making_the_page_again_copies_no_words() {
    let log: Vec<Value> = (1..=50)
        .map(|seq| post(seq, "Ada", "Ada → words"))
        .collect();
    let room = room_of(&log);
    let asked = Cell::new(0);
    let words = || -> Vec<*const u8> {
        let page = room.page(|_| {
            asked.set(asked.get() + 1);
            None
        });
        let posts = page.rows.iter().filter_map(|row| match &row.what {
            Shown::Post(post) => Some(post.words.as_str().as_ptr()),
            _ => None,
        });
        posts.collect()
    };
    assert_eq!(words(), words());
    // Once for the name above a post and once for the name in front of its words, in both pages.
    assert_eq!(asked.get(), 2 * 2 * 50);
}
