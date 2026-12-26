//! The list: what each computer has said, in one order, and when it's read again.

use crate::support::*;

#[test]
fn the_newest_change_of_all_computers_stands_first() {
    let same = |id: i64| with(notice(id), json!({"updatedAt": SENT + 5}));
    let studio = page(&[notice(7), same(3)], None);
    let attic = page(&[notice(6), same(4), same(3)], None);
    let phone = Phone::with_pages(&[studio, attic]);
    // At the same moment the larger id goes first, and then the computer that was paired first.
    assert_eq!(phone.rows(), [(0, 7), (1, 6), (1, 4), (0, 3), (1, 3)]);
    let page = phone.page();
    let first: Vec<i64> = page.first_unread.iter().map(|row| row.key.id).collect();
    assert_eq!(first, [7, 6, 4]);
    assert!(!page.empty && !page.loading && !page.more);
}

/// The list has no version of its own, so nobody can say which of the two is newer.
#[test]
fn a_list_that_was_asked_for_before_a_frame_changes_nothing_after_it() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.waits(60 * SECOND);
    let old = phone.takes(0, &json!({}));
    phone.is_told(0, &page_of(&[2, 1], None));
    phone.hears(
        old,
        Came::Answer(page_of(&[1], None).to_string().as_bytes()),
    );
    assert_eq!(phone.rows(), [(0, 2), (0, 1)]);
    // The one that is asked for behind the frame counts.
    phone.waits(60 * SECOND);
    phone.reads(0, &page_of(&[3], None));
    assert_eq!(phone.rows(), [(0, 3)]);
}

/// The first word of a watch has no notices in it, and nobody ever says what has changed between the list and that word.
#[test]
fn the_list_is_read_behind_the_first_word_of_a_watch() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    assert_eq!(phone.asks(0), [] as [Value; 0]);
    phone.says(0, &json!({"kind": "resync"}));
    phone.reads(0, &page_of(&[2, 1], None));
    assert_eq!(phone.rows(), [(0, 2), (0, 1)]);
}

#[test]
fn a_silent_watch_is_checked_once_a_minute_and_at_each_return() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.waits(59 * SECOND);
    assert_eq!(phone.asks(0).len(), 0);
    phone.is_told(0, &page_of(&[2], None));
    phone.waits(59 * SECOND);
    assert_eq!(phone.asks(0).len(), 0);
    phone.waits(SECOND);
    phone.reads(0, &page_of(&[2], None));
    phone.notices.set_seen(false);
    phone.goes_on();
    phone.waits(600 * SECOND);
    assert_eq!(phone.asks(0).len(), 0, "nobody looks");
    phone.notices.set_seen(true);
    phone.goes_on();
    assert_eq!(phone.asks(0).len(), 1);
    assert_eq!(phone.watches(0), 1, "the same one");
}

#[test]
fn after_a_failure_the_pause_doubles_up_to_a_minute_and_a_new_session_ends_it() {
    let mut phone = Phone::new(1);
    phone.notices.open(None);
    phone.goes_on();
    for pause in [5, 10, 20, 40, 60, 60] {
        let id = phone.takes(0, &json!({}));
        phone.hears(id, Came::NoAnswer);
        assert_eq!(phone.page().unread_from.len(), 1);
        phone.waits(pause * SECOND - 1);
        assert_eq!(phone.asks(0).len(), 0, "{pause}");
        phone.waits(1);
    }
    phone.refuses(0, &json!({}), "busy");
    phone.changes(0, computer(0, Some(9)));
    phone.reads(0, &page_of(&[], None));
    let page = phone.page();
    assert!(page.empty && page.unread_from.is_empty());

    for pause in [5, 10, 20] {
        phone.watch_ends(0);
        assert_eq!(phone.watches(0), 0);
        phone.waits(pause * SECOND);
        assert_eq!(phone.watches(0), 1);
    }
    // One that has stood for a while was fine.
    phone.waits(60 * SECOND);
    phone.watch_ends(0);
    phone.waits(5 * SECOND);
    assert_eq!(phone.watches(0), 1);
}

#[test]
fn a_computer_that_is_away_keeps_its_rows_and_is_named() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None), page_of(&[], None)]);
    let connecting = Computer {
        may_come: true,
        ..computer(0, None)
    };
    phone.changes(0, connecting);
    assert_eq!(phone.page().unread_from.len(), 0, "it's just connecting");
    phone.changes(0, computer(0, None));
    phone.changes(1, computer(1, None));
    assert_eq!(phone.rows(), [(0, 1)]);
    assert_eq!(phone.page().unread_from.len(), 2);
    // One that has no notices for this phone isn't missed.
    let old = Computer {
        offers: Some(false),
        ..computer(0, Some(7))
    };
    phone.changes(0, old);
    let page = phone.page();
    assert_eq!((page.rows.len(), page.unread_from.len()), (0, 1));
    assert!(!page.empty, "nobody has read the other one");
    assert_eq!(phone.asks(0).len() + phone.watches(0), 0);
    phone.changes(1, computer(1, Some(8)));
    phone.reads(1, &page_of(&[], None));
    assert!(phone.page().empty);
    assert_eq!(phone.page().unread_from.len(), 0);
}

#[test]
fn nothing_is_asked_while_the_page_is_closed_and_nothing_stays() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.waits(60 * SECOND);
    let late = phone.takes(0, &json!({}));
    phone.notices.close();
    phone.goes_on();
    assert!(!phone.notices.waits_for(late));
    assert_eq!((phone.asks(0).len(), phone.watches(0)), (0, 0));
    phone.waits(600 * SECOND);
    phone.hears(
        late,
        Came::Answer(page_of(&[1], None).to_string().as_bytes()),
    );
    assert!(phone.notices.page().is_none());
    phone.notices.open(None);
    phone.goes_on();
    let page = phone.page();
    assert!(page.rows.is_empty() && page.loading && !page.empty);
}

/// The core tells the page of everything that happens in the app.
#[test]
fn what_changes_nothing_about_the_notices_builds_no_page() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.is_owed(&[(0, Owed::NoticeRead { notice: 1 }, false)]);
    assert!(phone.notices.take_news());
    phone.is_owed(&[(0, Owed::NoticeRead { notice: 1 }, false)]);
    phone.changes(0, computer(0, Some(0)));
    phone.notices.set_seen(true);
    phone.goes_on();
    assert!(!phone.notices.take_news());
    phone.is_told(0, &page_of(&[1], None));
    assert!(phone.notices.take_news());
}

// Older pages

#[test]
fn older_notices_come_only_when_the_person_asks_and_the_newest_page_wins() {
    let mut phone = Phone::with_pages(&[page_of(&[9, 8], Some("a")), page_of(&[1], None)]);
    assert!(phone.page().more);
    phone.does(Does::More);
    assert_eq!(phone.asks(1).len(), 0, "it has none");
    assert!(phone.page().loading);
    // One that has changed meanwhile stands on both.
    let older = [
        with(notice(8), json!({"title": "old"})),
        notice(7),
        notice(6),
    ];
    phone.answers(0, &json!({"cursor": "a"}), &page(&older, Some("b")));
    assert_eq!(phone.rows(), [(0, 9), (0, 8), (0, 7), (0, 6), (1, 1)]);
    assert_eq!(phone.page().rows[1].title.as_deref(), Some("notice 8"));
    phone.does(Does::More);
    phone.answers(0, &json!({"cursor": "b"}), &page_of(&[5], None));
    let page = phone.page();
    assert!(!page.more && !page.loading);
    assert_eq!(page.rows.len(), 6);
}

#[test]
fn between_the_newest_page_and_the_older_ones_nothing_is_ever_missing() {
    let mut phone = Phone::with_pages(&[page_of(&[4, 3], Some("a"))]);
    phone.does(Does::More);
    phone.answers(0, &json!({"cursor": "a"}), &page_of(&[2, 1], None));
    // A new one pushes the last one out of the newest page.
    phone.is_told(0, &page_of(&[5, 4], Some("b")));
    assert_eq!(phone.rows(), [(0, 5), (0, 4), (0, 3), (0, 2), (0, 1)]);
    // 5 is gone, and so are 3 and 4: the page reaches further down than they do.
    phone.is_told(0, &page_of(&[2, 1], None));
    assert_eq!(phone.rows(), [(0, 2), (0, 1)]);
    assert!(!phone.page().more);

    // So many are new that nobody knows what lies between.
    let mut phone = Phone::with_pages(&[page_of(&[4, 3], Some("a"))]);
    phone.does(Does::More);
    phone.answers(0, &json!({"cursor": "a"}), &page_of(&[2, 1], None));
    phone.is_told(0, &page_of(&[9, 8], Some("c")));
    assert_eq!(phone.rows(), [(0, 9), (0, 8)]);
    assert!(phone.page().more);
}

#[test]
fn at_most_two_hundred_older_ones_are_held() {
    let ids = |from: i64| (from - 150..from).rev().collect::<Vec<_>>();
    let mut phone = Phone::with_pages(&[page_of(&[1_000], Some("a"))]);
    for (cursor, next, from) in [("a", "b", 1_000), ("b", "c", 850)] {
        assert!(phone.page().more);
        phone.does(Does::More);
        phone.answers(
            0,
            &json!({"cursor": cursor}),
            &page_of(&ids(from), Some(next)),
        );
    }
    assert_eq!(phone.page().rows.len(), 201);
    assert!(!phone.page().more);
    phone.does(Does::More);
    assert_eq!(phone.asks(0).len(), 0);
}

#[test]
fn a_cursor_that_leads_nowhere_ends_the_older_pages_and_the_newest_is_read_once() {
    let mut phone = Phone::with_pages(&[page_of(&[4, 3], Some("a"))]);
    phone.does(Does::More);
    phone.answers(0, &json!({"cursor": "a"}), &page_of(&[2], Some("b")));
    phone.does(Does::More);
    phone.refuses(0, &json!({"cursor": "b"}), "notice.cursor_invalid");
    assert_eq!(phone.rows(), [(0, 4), (0, 3)]);
    phone.reads(0, &page_of(&[4, 3], Some("c")));
    phone.waits(59 * SECOND);
    assert_eq!(
        phone.asks(0).len(),
        0,
        "the person asks again, and nobody else"
    );
    let page = phone.page();
    assert!(page.more && !page.loading && page.unread_from.is_empty());
}

// The alerts

#[test]
fn what_was_read_is_told_for_the_alerts_and_a_frame_is_not() {
    let rows = [
        notice(9),
        with(notice(8), json!({"state": "read"})),
        with(notice(7), json!({"state": "resolved"})),
        with(notice(6), json!({"state": "something new"})),
    ];
    let mut phone = Phone::new(1);
    phone.notices.open(None);
    phone.goes_on();
    let asked = phone.now;
    phone.now += 300;
    phone.reads(0, &page(&rows, Some("a")));
    let its = Saw {
        computer: key(0),
        asked,
        settled: vec![8, 7],
        waiting: vec![9, 6],
        // Another one from the moment of the last can stand on the next page.
        back_to: Some(SENT + 7),
    };
    assert_eq!(phone.saw, [its]);
    phone.is_told(0, &page(&rows, None));
    assert_eq!(phone.saw.len(), 1);

    phone.waits(60 * SECOND);
    let broken = json!({"id": 5, "title": "It has no state"});
    phone.reads(0, &page(&[notice(9), broken], None));
    assert_eq!(
        (phone.saw[1].back_to, &phone.saw[1].waiting[..]),
        (None, &[9, 5][..])
    );
    phone.waits(60 * SECOND);
    phone.reads(0, &page(&rows, None));
    assert_eq!(phone.saw[2].back_to, Some(Millis::MIN));
}
