//! Finding the notice of an alert, and how long an open one stays.

use crate::support::*;

fn opens(phone: &mut Phone, at: usize, id: i64) {
    phone.notices.open(Some(one(at, id)));
    phone.goes_on();
}

#[test]
fn a_notice_on_the_third_page_is_found_at_its_computer_alone() {
    let mut phone = Phone::new(2);
    opens(&mut phone, 0, 1);
    assert_eq!(phone.page().open, Some(Opened::Looking));
    phone.reads(1, &page_of(&[1], Some("z")));
    assert_eq!(phone.page().open, Some(Opened::Looking));
    phone.reads(0, &page_of(&[6, 5], Some("a")));
    phone.answers(0, &json!({"cursor": "a"}), &page_of(&[4, 3], Some("b")));
    phone.answers(0, &json!({"cursor": "b"}), &page_of(&[2, 1], Some("c")));
    assert_eq!(phone.open().as_deref(), Some("notice 1"));
    assert_eq!(phone.owed, [(key(0), Owed::NoticeRead { notice: 1 })]);
    assert_eq!((phone.asks(0).len(), phone.asks(1).len()), (0, 0));
    // The pages of the search don't stand in the list.
    assert_eq!(phone.rows(), [(0, 6), (0, 5), (1, 1)]);
}

#[test]
fn a_notice_that_no_page_has_is_gone() {
    let mut phone = Phone::new(1);
    opens(&mut phone, 0, 1);
    phone.reads(0, &page_of(&[6], Some("a")));
    phone.answers(0, &json!({"cursor": "a"}), &page_of(&[5], None));
    let page = phone.page();
    assert_eq!((page.open, page.told), (None, Some(Told::NotThere)));
    // The same for one of a computer that isn't paired any more.
    opens(&mut phone, 1, 1);
    assert_eq!(phone.page().told, Some(Told::NotThere));
}

#[test]
fn a_cursor_that_comes_twice_ends_the_search() {
    let mut phone = Phone::new(1);
    opens(&mut phone, 0, 1);
    phone.reads(0, &page_of(&[6], Some("a")));
    phone.answers(0, &json!({"cursor": "a"}), &page_of(&[5], Some("b")));
    phone.answers(0, &json!({"cursor": "b"}), &page_of(&[6], Some("a")));
    assert!(matches!(phone.page().open, Some(Opened::CantBeRead { .. })));
    phone.waits(50 * SECOND);
    assert_eq!(phone.asks(0).len(), 0);
    // It opens all the same if it comes by itself.
    phone.is_told(0, &page_of(&[6, 1], None));
    assert_eq!(phone.open().as_deref(), Some("notice 1"));
}

#[test]
fn a_cursor_that_is_not_known_any_more_starts_the_search_over_once() {
    let mut phone = Phone::new(1);
    opens(&mut phone, 0, 1);
    phone.reads(0, &page_of(&[6], Some("a")));
    phone.refuses(0, &json!({"cursor": "a"}), "notice.cursor_invalid");
    assert_eq!(phone.page().open, Some(Opened::Looking));
    phone.reads(0, &page_of(&[7], Some("a")));
    phone.refuses(0, &json!({"cursor": "a"}), "notice.cursor_invalid");
    assert!(matches!(phone.page().open, Some(Opened::CantBeRead { .. })));
    assert_eq!(phone.asks(0).len(), 0);
}

#[test]
fn it_opens_as_soon_as_its_computer_is_there_unless_the_person_did_something_else() {
    for does_something in [false, true] {
        let mut phone = Phone::new(1);
        phone.changes(0, computer(0, None));
        opens(&mut phone, 0, 1);
        assert!(matches!(phone.page().open, Some(Opened::CantBeRead { .. })));
        if does_something {
            phone.does(Does::Back);
        }
        phone.changes(0, computer(0, Some(5)));
        phone.reads(0, &page_of(&[2], Some("a")));
        if does_something {
            assert_eq!((phone.asks(0).len(), phone.open()), (0, None));
            continue;
        }
        let id = phone.takes(0, &json!({"cursor": "a"}));
        phone.hears(id, Came::NoAnswer);
        assert!(matches!(phone.page().open, Some(Opened::CantBeRead { .. })));
        phone.waits(5 * SECOND);
        phone.answers(0, &json!({"cursor": "a"}), &page_of(&[1], None));
        assert_eq!(phone.open().as_deref(), Some("notice 1"));
    }
}

/// The alert can be about a version that is newer than the page that the phone has.
#[test]
fn the_newest_page_is_read_once_more_for_an_alert() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    phone.does(Does::Open(one(0, 2)));
    assert_eq!(phone.page().open, Some(Opened::Looking));
    phone.reads(0, &page_of(&[2, 1], None));
    assert_eq!(phone.open().as_deref(), Some("notice 2"));
}

#[test]
fn an_open_notice_closes_only_when_a_page_that_would_have_it_does_not() {
    let mut phone = Phone::with_pages(&[page_of(&[2, 1], None)]);
    phone.does(Does::Open(one(0, 1)));
    // It can stand on the next page.
    phone.is_told(0, &page_of(&[4, 3], Some("a")));
    assert_eq!(phone.open().as_deref(), Some("notice 1"));
    // Something on this page can't be read, and it may be this one.
    phone.is_told(0, &page(&[notice(4), json!({"title": "no id"})], None));
    assert_eq!(phone.open().as_deref(), Some("notice 1"));
    phone.changes(0, computer(0, None));
    assert_eq!(phone.open().as_deref(), Some("notice 1"));
    phone.changes(0, computer(0, Some(4)));
    phone.reads(0, &page_of(&[4, 3], None));
    assert_eq!(
        (phone.open(), phone.page().told),
        (None, Some(Told::NotThere))
    );
}
