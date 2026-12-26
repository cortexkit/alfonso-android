//! When a computer is read and watched: not one time more than it needs.

use phone_quotas::{Came, Event, Offers, Order};

use crate::support::{MINUTE, Phone, SECOND, account, usage};

fn answer() -> serde_json::Value {
    usage(&[account("claude", "a", 5.0, 0)])
}

/// One computer that was read and is watched.
fn watched() -> (Phone, phone_quotas::WatchId) {
    let phone = Phone::that_has_read(&[answer()]);
    let watch = phone.watch();
    (phone, watch)
}

#[test]
fn it_is_read_at_once_and_then_only_after_a_notice() {
    let (mut phone, watch) = watched();
    assert_eq!(phone.quotas.wake_at(), None);
    assert_eq!(phone.wait(60 * MINUTE), []);
    phone.event(Event::Noticed(watch));
    let read = phone.read();
    phone.answers(read, &answer());
    assert_eq!(phone.orders, [], "the watch is still open");
}

#[test]
fn many_notices_are_one_reading_every_fifteen_seconds() {
    let (mut phone, watch) = watched();
    let mut reads = 0;
    for _ in 0..60 {
        phone.event(Event::Noticed(watch));
        assert_eq!(phone.orders, [], "one was read just now");
        for (id, _) in {
            phone.wait(SECOND);
            phone.reads()
        } {
            reads += 1;
            phone.answers(id, &answer());
        }
    }
    assert_eq!(reads, 4);
}

#[test]
fn a_notice_while_it_is_read_is_not_forgotten() {
    let (mut phone, watch) = watched();
    phone.wait(MINUTE);
    phone.event(Event::Noticed(watch));
    let read = phone.read();
    phone.event(Event::Noticed(watch));
    assert_eq!(phone.orders, []);
    phone.answers(read, &answer());
    assert_eq!(phone.orders, []);
    phone.wait(15 * SECOND);
    phone.read();
}

#[test]
fn without_a_watch_it_is_read_every_minute() {
    let mut phone = Phone::with(1);
    let first = phone.read();
    phone.event(Event::InFront(false));
    phone.computers[0].offers = Some(Offers {
        reading: true,
        watch: false,
        reset: false,
    });
    phone.tells_its_computers();
    phone.event(Event::InFront(true));
    assert_eq!(phone.orders, [], "the first one is still out");
    phone.answers(first, &answer());
    for _ in 0..3 {
        assert_eq!(phone.orders.len(), 1, "no watch");
        phone.answers(phone.read(), &answer());
        assert_eq!(phone.orders, []);
        assert_eq!(phone.wait(MINUTE - 1), []);
        phone.wait(1);
    }
}

#[test]
fn a_watch_that_ends_soon_is_tried_again_after_a_minute_and_a_reading() {
    let (mut phone, watch) = watched();
    phone.wait(59 * SECOND);
    phone.event(Event::WatchEnded(watch));
    assert_eq!(phone.orders, []);
    assert_eq!(phone.wait(MINUTE - 1), []);
    phone.wait(1);
    let read = phone.read();
    assert!(matches!(
        phone.orders[..],
        [Order::Watch { .. }, Order::Read { .. }]
    ));
    phone.answers(read, &answer());

    // One that was good for a while is replaced at once, and what was missed is read.
    phone.wait(MINUTE);
    phone.event(Event::WatchEnded(phone.watch()));
    assert!(matches!(
        phone.orders[..],
        [Order::Watch { .. }, Order::Read { .. }]
    ));
}

#[test]
fn nothing_is_asked_while_the_page_is_not_in_front() {
    let (mut phone, watch) = watched();
    phone.event(Event::InFront(false));
    assert_eq!(phone.orders, [Order::Unwatch(watch)]);
    assert_eq!(phone.quotas.wake_at(), None);
    phone.event(Event::Noticed(watch));
    phone.event(Event::Refresh);
    phone.computers[0].is_here = false;
    phone.tells_its_computers();
    phone.computers[0].is_here = true;
    phone.tells_its_computers();
    assert_eq!(phone.wait(60 * MINUTE), []);
    // The numbers are still there at once, and new ones come.
    assert_eq!(phone.rows().len(), 1);
    phone.event(Event::InFront(true));
    phone.read();
}

#[test]
fn a_new_session_is_read_and_watched_anew() {
    let (mut phone, watch) = watched();
    phone.computers[0].is_here = false;
    phone.tells_its_computers();
    assert_eq!(phone.orders, [Order::Unwatch(watch)]);
    assert_eq!(phone.wait(10 * MINUTE), []);
    phone.computers[0].is_here = true;
    phone.tells_its_computers();
    assert!(matches!(
        phone.orders[..],
        [Order::Watch { .. }, Order::Read { .. }]
    ));
}

#[test]
fn a_reading_that_never_ends_is_given_up_and_a_late_answer_changes_nothing() {
    let mut phone = Phone::with(1);
    let late = phone.read();
    phone.wait(40 * SECOND);
    assert!(phone.page().refresh_failed);
    phone.wait(MINUTE);
    let read = phone.read();
    phone.answers(read, &answer());
    phone.answers(late, &usage(&[account("claude", "a", 99.0, MINUTE)]));
    assert_eq!(phone.rows()[0].limits[0].used_percent, 5.0);
}

#[test]
fn after_a_failure_it_is_read_again_also_with_a_watch() {
    let (mut phone, watch) = watched();
    phone.wait(MINUTE);
    phone.event(Event::Noticed(watch));
    let read = phone.read();
    phone.event(Event::Read(read, Came::Answer(b"[1".to_vec())));
    assert!(phone.page().refresh_failed);
    phone.wait(MINUTE);
    phone.read();
}

#[test]
fn a_computer_whose_operations_are_not_known_is_not_asked() {
    let mut phone = Phone::with(1);
    phone.event(Event::InFront(false));
    phone.computers[0].offers = None;
    phone.tells_its_computers();
    phone.event(Event::InFront(true));
    assert_eq!(phone.orders, []);
}
