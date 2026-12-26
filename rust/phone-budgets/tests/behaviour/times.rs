//! When something is read. The questions are counted, and no time is measured.

use crate::support::*;

fn front_with_watch() -> Phone {
    let mut phone = Phone::with(&status(Some(100), 1, 1));
    phone.ends(0, EVENTS, answer(&json!({"rows": [], "through": "c0"})));
    let watch = phone.watch_of(0);
    phone.on(Event::WatchStands(watch));
    phone.notice(0, 100);
    phone
}

#[test]
fn nothing_is_read_while_the_page_is_not_in_front() {
    let mut phone = Phone::new(2);
    phone.on(Event::Session(key(0)));
    phone.on(Event::Pulled);
    phone.on(Event::CheckFonso(Some("ada".into())));
    phone.waits(60 * MINUTE);
    assert_eq!((phone.count, phone.budgets.wake_at()), (0, None));
    assert!(phone.watches.is_empty());

    phone.on(Event::Front(true));
    assert_eq!((phone.count, phone.watches.len()), (2, 2), "all at once");
    phone.says(0, &status(Some(1), 1, 1));
    assert_eq!(phone.open.len(), 3, "a status, the events and the check");
    phone.on(Event::Front(false));
    assert!(phone.open.is_empty() && phone.watches.is_empty());
    let count = phone.count;
    phone.waits(60 * MINUTE);
    assert_eq!(phone.count, count);
    assert_eq!(phone.today(), Some(1), "what is known stays, with its age");
    phone.on(Event::Front(true));
    assert!(phone.asked(0, STATUS).is_some() && phone.asked(1, STATUS).is_some());
}

#[test]
fn with_a_watch_nothing_is_read_until_it_says_something() {
    let mut phone = front_with_watch();
    let count = phone.count;
    phone.waits(60 * MINUTE);
    assert_eq!(
        phone.count, count,
        "the first notice said what the reply says"
    );
    phone.notice(0, 101);
    assert_eq!(
        phone.count,
        count + 1,
        "at once, because the last one is long ago"
    );
}

#[test]
fn after_notices_a_computer_is_read_every_15_seconds_at_most() {
    let mut phone = front_with_watch();
    let count = phone.count;
    let mut revision = 100;
    for _ in 0..12 {
        phone.waits(5 * SECOND);
        revision += 1;
        phone.notice(0, revision);
        if phone.asked(0, STATUS).is_some() {
            phone.says(0, &status(Some(revision), 1, 1));
            if phone.asked(0, EVENTS).is_some() {
                phone.ends(0, EVENTS, answer(&json!({"rows": [], "through": "c0"})));
            }
        }
    }
    // Each reading of a status is followed by one of the events.
    assert_eq!((phone.count - count) / 2, 4, "in one minute");
}

#[test]
fn only_the_computer_that_says_something_is_read() {
    let mut phone = Phone::front(2);
    phone.says(0, &status(Some(1), 1, 1));
    phone.says(1, &status(Some(2), 2, 2));
    for computer in [0, 1] {
        let watch = phone.watch_of(computer);
        phone.on(Event::WatchStands(watch));
    }
    phone.waits(MINUTE);
    phone.notice(0, 50);
    assert!(phone.asked(0, STATUS).is_some() && phone.asked(1, STATUS).is_none());
}

#[test]
fn a_notice_during_a_reading_is_not_lost() {
    let mut phone = Phone::front(1);
    phone.notice(0, 100);
    phone.says(0, &status(Some(100), 1, 1));
    phone.waits(60 * MINUTE);
    assert!(phone.asked(0, STATUS).is_none(), "the reply has it already");

    phone.on(Event::Pulled);
    phone.notice(0, 102);
    phone.says(0, &status(Some(101), 2, 2));
    phone.waits(15 * SECOND);
    assert!(
        phone.asked(0, STATUS).is_some(),
        "the reply was older than the notice"
    );
}

#[test]
fn without_a_watch_every_60_seconds() {
    let mut phone = Phone::front(1);
    for minute in 1..5 {
        phone.says(0, &status(Some(minute), 1, 1));
        let watch = phone.watch_of(0);
        phone.on(Event::WatchEnded(watch));
        phone.waits(MINUTE - 1);
        assert!(
            phone.asked(0, STATUS).is_none(),
            "a refused watch hurries nobody"
        );
        phone.waits(1);
        assert!(phone.asked(0, STATUS).is_some());
    }
}

#[test]
fn a_watch_that_ends_is_followed_by_a_reading_and_opened_again() {
    let mut phone = front_with_watch();
    phone.waits(MINUTE);
    let watch = phone.watch_of(0);
    phone.on(Event::WatchEnded(watch));
    assert!(phone.watches.is_empty(), "first it has to answer");
    phone.says(0, &status(Some(200), 1, 1));
    assert_eq!(phone.watches.len(), 1);
}

#[test]
fn a_computer_that_does_not_answer_is_asked_again_every_60_seconds() {
    let mut phone = Phone::front(1);
    let watch = phone.watch_of(0);
    phone.on(Event::WatchStands(watch));
    for _ in 0..4 {
        phone.waits(30 * SECOND);
        phone.is_silent(0);
        assert!(phone.asked(0, STATUS).is_none());
        phone.waits(30 * SECOND);
        assert!(phone.asked(0, STATUS).is_some());
    }
    // With a new session at once.
    phone.is_silent(0);
    phone.on(Event::Session(key(0)));
    assert!(phone.asked(0, STATUS).is_some());
    assert_eq!(phone.watches.len(), 1);
}

#[test]
fn a_notice_that_cannot_be_read_may_mean_anything() {
    let mut phone = front_with_watch();
    phone.waits(MINUTE);
    let watch = phone.watch_of(0);
    phone.on(Event::Notice(watch, b"later".to_vec()));
    assert!(phone.asked(0, STATUS).is_some());
}

/// Two computers of which the first one's reply counts, and both have a watch.
fn two_with_watches() -> Phone {
    let mut phone = Phone::front(2);
    phone.says(0, &status(Some(NOW), 1, 1));
    phone.says(1, &status(Some(NOW - 1), 2, 2));
    phone.ends(0, EVENTS, answer(&json!({"rows": [], "through": "c0"})));
    phone.notice(0, NOW);
    phone.notice(1, NOW - 1);
    phone
}

#[test]
fn a_computer_whose_reply_does_not_count_is_read_when_the_other_one_has_not_synced_for_a_while() {
    let mut phone = two_with_watches();
    let count = phone.count;
    for revision in 0..59 {
        phone.waits(5 * SECOND);
        phone.notice(1, NOW + revision);
    }
    phone.waits(5 * SECOND - 1);
    assert_eq!(phone.count, count, "59 times something was new");
    phone.waits(1);
    assert!(phone.asked(1, STATUS).is_some() && phone.asked(0, STATUS).is_none());
    phone.says(1, &status(Some(NOW + 58), 3, 3));
    assert_eq!(phone.today(), Some(3));

    // Now it's the other way round, and nothing new is nothing to read.
    phone.ends(1, EVENTS, answer(&json!({"rows": [], "through": "c0"})));
    phone.waits(60 * MINUTE);
    assert!(phone.open.is_empty() && phone.budgets.wake_at().is_none());
}

#[test]
fn a_computer_whose_reply_does_not_count_is_read_when_the_other_one_does_not_answer() {
    let mut phone = two_with_watches();
    phone.waits(MINUTE);
    phone.notice(1, NOW + 7);
    assert!(phone.asked(1, STATUS).is_none());
    let watch = phone.watch_of(0);
    phone.on(Event::WatchEnded(watch));
    assert!(
        phone.asked(1, STATUS).is_none(),
        "the first one may still answer"
    );
    phone.is_silent(0);
    assert!(phone.asked(1, STATUS).is_some());
}
