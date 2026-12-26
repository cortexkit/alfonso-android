//! Whether there is a tab at all.

use phone_artifacts::*;

use crate::support::*;

fn offers(session: u64, offers: Option<bool>) -> Event {
    is("studio", Standing::Here { session, offers })
}

#[test]
fn a_computer_that_does_not_have_a_list_for_this_phone_has_no_tab() {
    let codes = [
        "operator_route_required",
        "operator_required",
        "invalid_request",
        "unknown_method",
        "not_exposed",
    ];
    for operation in [REVIEWS, ARTIFACTS] {
        for code in codes {
            let mut phone = Phone::new();
            assert!(phone.page().is_there, "until the first answer");
            phone.is_refused(operation, code);
            let page = phone.page();
            assert_eq!(
                (page.is_there, page.count, page.has_failed),
                (false, 0, false),
                "{code}"
            );
            assert!(
                phone.asked.is_empty(),
                "the other list isn't needed any more"
            );
            phone.passes(1_000_000);
            assert_eq!(phone.count, 2, "and nobody asks again");
            // It stays away until the next session says that it has them, so the tab doesn't come and go.
            phone.does(is("studio", Standing::Silent));
            phone.does(offers(2, None));
            assert!(!phone.page().is_there);
            phone.does(offers(2, Some(true)));
            assert!(phone.page().is_there);
            assert_eq!(phone.count, 4);
        }
    }
}

#[test]
fn what_is_not_offered_is_not_asked() {
    let mut phone = Phone::starts(None);
    phone.does(Event::Opened(JUNIPER.into()));
    phone.does(offers(1, None));
    phone.does(Event::Shown(true));
    assert!(phone.page().is_there, "its services are still starting");
    phone.does(offers(1, Some(false)));
    assert!(!phone.page().is_there);
    phone.passes(1_000_000);
    assert_eq!(phone.count, 0);
    phone.does(offers(1, Some(true)));
    assert!(phone.page().is_there);
    assert_eq!(phone.count, 2);
    // The computer that it moves to is asked, whatever the last one has said.
    phone.is_refused(REVIEWS, "operator_required");
    phone.does(at("attic", 5));
    assert!(phone.page().is_there);
}

#[test]
fn any_other_refusal_is_a_failed_reading() {
    let mut phone = Phone::new();
    phone.is_refused(REVIEWS, "store_busy");
    phone.hears(ARTIFACTS, &artifacts_page(&[], None));
    let page = phone.page();
    assert_eq!(
        (page.is_there, page.has_failed, page.phase),
        (true, true, Phase::Reading)
    );
}
