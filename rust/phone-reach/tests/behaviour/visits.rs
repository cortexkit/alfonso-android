//! When a computer is asked, and what stays on the pages meanwhile.

use phone_reach::*;

use crate::support::*;

#[test]
fn many_notices_during_one_reading_are_one_more_reading() {
    let mut phone = Phone::open();
    assert_eq!(phone.watched, [key("studio")]);
    for _ in 0..5 {
        phone.event(Event::Changed(key("studio")));
    }
    assert_eq!(phone.asks.len(), 1);
    phone.hears(&answer(&[service("notes", "on")]));
    assert_eq!(phone.asks.len(), 1);
    phone.hears(&answer(&[service("notes", "off")]));
    assert!(phone.asks.is_empty());
    assert_eq!(phone.page().services.unwrap()[0].stands, Some(Stands::Off));
    // One of another computer has nothing to do with this page.
    phone.event(Event::Changed(key("home")));
    assert!(phone.asks.is_empty());
}

/// A service that is restarted while somebody reads its page.
#[test]
fn a_service_that_goes_keeps_its_title_and_comes_back() {
    let mut phone = Phone::with(&answer(&[service("notes", "on"), service("mail", "on")]));
    let here = (
        phone.reach.service("notes").unwrap(),
        phone.reach.group("notes", "all").unwrap(),
    );
    assert!(!here.0.is_gone && !here.1.is_gone);
    phone.event(Event::Changed(key("studio")));
    phone.hears(&answer(&[service("mail", "on")]));
    let (service_page, group) = (
        phone.reach.service("notes").unwrap(),
        phone.reach.group("notes", "all").unwrap(),
    );
    assert_eq!(
        (service_page.title, group.title),
        (here.0.title.clone(), here.1.title.clone())
    );
    assert!(service_page.is_gone && service_page.groups.is_empty());
    assert!(group.is_gone && group.things.is_empty());

    phone.event(Event::Changed(key("studio")));
    phone.hears(&answer(&[service("notes", "on")]));
    let back = phone.reach.service("notes").unwrap();
    assert_eq!(
        (back.title, back.groups, back.is_gone),
        (here.0.title, here.0.groups, false)
    );
    // What was never there has no title.
    let nothing = phone.reach.service("other").unwrap();
    assert_eq!((nothing.title, nothing.is_gone), (None, true));
}

/// Before the first answer nobody can say that something is gone.
#[test]
fn nothing_is_gone_before_the_first_answer() {
    let phone = Phone::open();
    assert!(!phone.reach.service("notes").unwrap().is_gone);
    assert_eq!(phone.page().services, None);
    assert!(phone.page().reading.is_under_way);
}

#[test]
fn a_computer_that_goes_and_comes_back() {
    let mut phone = Phone::with(&answer(&[service("notes", "on")]));
    phone.computers(&[("studio", None)]);
    phone.event(Event::Look);
    assert!(phone.asks.is_empty());
    let reading = phone.page().reading;
    assert_eq!(
        (reading.trouble, reading.checked_at),
        (Some(Trouble::Away), Some(1_000))
    );
    assert_eq!(phone.ids(), ["notes"]);

    phone.computers(&[("studio", session(3))]);
    phone.comes(Came::NoAnswer);
    assert_eq!(phone.page().reading.trouble, Some(Trouble::NoAnswer));
    phone.event(Event::Look);
    phone.hears(&answer(&[]));
    let reading = phone.page().reading;
    assert_eq!((reading.trouble, reading.checked_at), (None, Some(3_000)));

    // A session that ends while its question is out, and the next one is there before that is said.
    phone.event(Event::Look);
    phone.computers(&[("studio", session(4))]);
    phone.comes(Came::NoAnswer);
    phone.hears(&answer(&[service("mail", "on")]));
    assert_eq!(phone.ids(), ["mail"]);

    let old = Session {
        number: 5,
        reads: false,
    };
    phone.computers(&[("studio", Some(old))]);
    assert_eq!(phone.page().reading.trouble, Some(Trouble::NotOffered));
    assert!(phone.asks.is_empty());
    phone.computers(&[]);
    assert_eq!(phone.reach.page(), None);
    assert!(phone.watched.is_empty());
}

#[test]
fn each_visit_begins_empty_and_an_answer_to_an_earlier_one_is_nothing() {
    let mut phone = Phone::with(&answer(&[service("notes", "on")]));
    phone.event(Event::Look);
    phone.event(Event::Open(key("home")));
    assert_eq!(phone.watched, [key("home")]);
    assert_eq!(phone.page().services, None);
    phone.hears(&answer(&[service("notes", "on")]));
    assert_eq!(phone.page().services, None, "it's about studio");
    phone.hears(&answer(&[service("mail", "off")]));
    assert_eq!(phone.ids(), ["mail"]);
    phone.event(Event::Close);
    assert_eq!((phone.reach.page(), phone.watched.len()), (None, 0));
    phone.event(Event::Look);
    phone.event(Event::Close);
    assert!(phone.asks.is_empty());
}
