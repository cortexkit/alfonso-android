//! What the person has done: it counts at once, for exactly one notice of one computer, and for no later version of it.

use crate::support::*;

fn read(notice: i64) -> Owed {
    Owed::NoticeRead { notice }
}

fn put_away(notice: i64) -> Owed {
    Owed::NoticeDismissed { notice }
}

/// Both computers count from 1.
#[test]
fn the_same_number_at_another_computer_is_another_notice() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None), page_of(&[1], None)]);
    phone.does(Does::Open(one(1, 1)));
    assert_eq!(phone.owed, [(key(1), read(1))]);
    phone.is_owed(&[(1, read(1), false)]);
    assert_eq!(phone.unread(), [(0, 1)]);
    assert_eq!(phone.open().as_deref(), Some("notice 1"));
    phone.is_owed(&[(1, read(1), true)]);
    phone.does(Does::Dismiss(one(1, 1)));
    assert_eq!(phone.owed[1..], [(key(1), put_away(1))]);
    phone.is_owed(&[(1, put_away(1), false)]);
    assert_eq!(phone.rows(), [(0, 1)]);
    assert_eq!(phone.open(), None);
    // What becomes of the one says nothing about the other.
    phone.does(Does::Open(one(0, 1)));
    phone.is_refused(1, 1, put_away(1), "notice.not_found");
    assert_eq!(phone.open().as_deref(), Some("notice 1"));
    assert_eq!(phone.rows(), [(0, 1)]);
}

/// The sender can bring a notice back under the same number.
#[test]
fn a_notice_that_was_put_away_comes_back_only_as_a_newer_version() {
    let newer = |at: i64| page(&[with(notice(1), json!({"updatedAt": SENT + at}))], None);
    let mut phone = Phone::new(1);
    // It was put away before the app has ended, and the computer hasn't heard of it.
    phone.is_owed(&[(0, put_away(1), false)]);
    phone.notices.open(None);
    phone.goes_on();
    phone.reads(0, &page_of(&[1], None));
    assert_eq!(phone.rows(), []);
    phone.is_told(0, &newer(50));
    assert_eq!(phone.rows(), [], "the computer will put this one away, too");
    phone.is_owed(&[(0, put_away(1), true)]);
    phone.is_told(0, &newer(50));
    assert_eq!(phone.rows(), [], "its list doesn't know it yet");
    phone.is_told(0, &page_of(&[], None));
    phone.is_told(0, &newer(70));
    assert_eq!(phone.unread(), [(0, 1)]);
    // The same again, for the newer one.
    phone.is_owed(&[(0, put_away(1), false), (0, put_away(1), true)]);
    assert_eq!(phone.rows(), []);
}

/// The word that the computer has heard it can come behind a version that it has got only after that.
#[test]
fn a_list_from_after_a_deed_was_heard_is_right_by_itself() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.is_owed(&[(0, put_away(1), false)]);
    let newer = page(&[with(notice(1), json!({"updatedAt": SENT + 9}))], None);
    phone.is_told(0, &newer);
    phone.waits(60 * SECOND);
    let old = phone.takes(0, &json!({}));
    phone.is_owed(&[(0, put_away(1), true)]);
    phone.hears(old, Came::Answer(newer.to_string().as_bytes()));
    assert_eq!(phone.rows(), [], "it was asked for before");
    phone.reads(0, &newer);
    assert_eq!(phone.unread(), [(0, 1)]);
}

#[test]
fn a_notice_that_was_read_is_unread_again_only_as_a_newer_version() {
    let mut phone = Phone::with_pages(&[page_of(&[2, 1], None)]);
    phone.is_owed(&[(0, read(1), false)]);
    assert_eq!(phone.unread(), [(0, 2)]);
    phone.is_owed(&[(0, read(1), true)]);
    assert_eq!(phone.unread(), [(0, 2)]);
    let again = with(notice(1), json!({"updatedAt": SENT + 9}));
    phone.is_told(0, &page(&[again, notice(2)], None));
    assert_eq!(phone.unread(), [(0, 1), (0, 2)]);
}

/// Nobody has to hear that something was marked as read in vain. For a wish it's something else.
#[test]
fn a_refusal_brings_it_back_and_is_told_only_for_a_wish() {
    let mut phone = Phone::with_pages(&[page_of(&[2, 1], None)]);
    phone.is_owed(&[(0, put_away(2), false), (0, read(1), false)]);
    assert_eq!((phone.rows(), phone.unread()), (vec![(0, 1)], vec![]));
    phone.is_owed(&[]);
    phone.is_refused(1, 0, read(1), "not_allowed");
    assert_eq!(phone.page().told, None);
    phone.is_refused(2, 0, put_away(2), "not_allowed");
    assert_eq!(phone.page().told, Some(Told::NotChanged));
    assert_eq!(phone.unread(), [(0, 2), (0, 1)]);
    phone.does(Does::Back);
    assert_eq!(phone.page().told, None);
    phone.is_refused(2, 0, put_away(2), "not_allowed");
    assert_eq!(phone.page().told, None, "it was told already");

    phone.is_refused(3, 0, read(1), "notice.not_found");
    assert_eq!((phone.page().told, phone.rows()), (None, vec![(0, 2)]));
    phone.is_refused(4, 0, put_away(2), "notice.not_found");
    assert_eq!(
        (phone.page().told, phone.rows()),
        (Some(Told::NotThere), vec![])
    );
}

#[test]
fn an_open_notice_that_is_gone_closes_with_a_word() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.does(Does::Open(one(0, 1)));
    phone.is_refused(1, 0, read(1), "notice.not_found");
    assert_eq!(
        (phone.open(), phone.page().told),
        (None, Some(Told::NotThere))
    );
}

#[test]
fn an_open_notice_is_read_once_for_each_version() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.does(Does::Open(one(0, 1)));
    phone.is_owed(&[(0, read(1), false)]);
    phone.is_owed(&[(0, read(1), true)]);
    phone.is_told(0, &page(&[with(notice(1), json!({"state": "read"}))], None));
    assert_eq!(phone.owed.len(), 1);
    phone.is_told(
        0,
        &page(
            &[with(
                notice(1),
                json!({"updatedAt": SENT + 9, "title": "new"}),
            )],
            None,
        ),
    );
    assert_eq!(phone.open().as_deref(), Some("new"));
    assert_eq!(phone.owed.len(), 2);
    phone.is_owed(&[]);
    phone.is_refused(1, 0, read(1), "not_allowed");
    assert_eq!(phone.owed.len(), 2, "a refusal isn't asked for again");
    // While nobody looks, nothing is read.
    phone.notices.set_seen(false);
    phone.goes_on();
    phone.is_told(
        0,
        &page(&[with(notice(1), json!({"updatedAt": SENT + 10}))], None),
    );
    assert_eq!(phone.owed.len(), 2);
    phone.notices.set_seen(true);
    phone.goes_on();
    assert_eq!(phone.owed.len(), 3);
}
