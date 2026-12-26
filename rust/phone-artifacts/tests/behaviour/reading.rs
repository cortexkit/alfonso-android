//! What is asked and when, and what an answer changes.

use phone_artifacts::*;

use crate::support::*;

#[test]
fn both_lists_are_asked_together_and_again_after_half_a_minute() {
    let mut phone = Phone::new();
    let asked: Vec<_> = phone
        .asked
        .iter()
        .map(|its| (its.operation, its.params.clone()))
        .collect();
    let reviews = json!({"agent": JUNIPER, "limit": 50});
    let artifacts = json!({"agentId": JUNIPER, "limit": 50});
    assert_eq!(asked, [(REVIEWS, reviews), (ARTIFACTS, artifacts)]);
    assert_eq!(phone.page().phase, Phase::Reading);

    phone.passes(5_000);
    phone.hears(REVIEWS, &reviews_page(&[], None));
    // As long as one of them is out, nobody asks anew.
    phone.passes(100_000);
    assert_eq!(phone.count, 2);
    phone.hears(ARTIFACTS, &artifacts_page(&[], None));
    let page = phone.page();
    assert_eq!(
        (page.phase, page.count, page.has_failed),
        (Phase::Read, 0, false)
    );
    phone.passes(29_999);
    assert_eq!(phone.count, 2);
    phone.passes(1);
    assert_eq!(phone.count, 4);
}

#[test]
fn nothing_is_asked_while_the_person_looks_at_something_else() {
    let mut phone = Phone::new();
    phone.reads(&[], &[artifact("art_1", 1)]);
    phone.passes(30_000);
    assert_eq!(phone.asked.len(), 2);
    phone.does(Event::Shown(false));
    assert!(phone.asked.is_empty(), "nobody waits for it any more");
    phone.passes(1_000_000);
    assert_eq!(phone.count, 4);
    assert_eq!(phone.page().count, 1, "the rows stay");
    // Each return is a reading.
    phone.does(Event::Shown(true));
    assert_eq!(phone.count, 6);
    phone.does(Event::Closed);
    assert!(phone.asked.is_empty() && phone.rules.page().is_none());
}

/// An artifact would stand there for a moment, and then as its review.
#[test]
fn nothing_is_shown_before_both_lists_have_had_an_end() {
    let mut phone = Phone::new();
    phone.hears(ARTIFACTS, &artifacts_page(&[artifact("art_1", 1)], None));
    assert_eq!(phone.page().count, 0);
    // One that has failed holds up nothing.
    let asked = phone.asks(REVIEWS);
    phone.ends(&asked, Came::Lost);
    let page = phone.page();
    assert_eq!(
        (page.phase, page.count, page.has_failed),
        (Phase::Reading, 1, true)
    );
}

#[test]
fn a_slow_first_page_changes_nothing_when_a_newer_one_is_there() {
    for slow in [REVIEWS, ARTIFACTS] {
        let mut phone = Phone::new();
        let old = phone.asks(slow);
        phone.does(Event::Shown(false));
        phone.does(Event::Shown(true));
        phone.reads(&[review("rv_new", 9)], &[artifact("art_new", 8)]);
        let (before, count) = (phone.page().clone(), phone.count);
        let late = match slow {
            REVIEWS => reviews_page(&[review("rv_old", 1)], Some("way")),
            _ => artifacts_page(&[artifact("art_old", 1)], Some("way")),
        };
        for came in [
            answer(&late),
            Came::Lost,
            Came::Refused("operator_required".to_owned()),
        ] {
            phone.does(Event::Answered(old.number, came));
            assert_eq!(*phone.page(), before, "{slow}");
        }
        assert_eq!(phone.count, count);
    }
}

#[test]
fn nothing_of_the_old_computer_appears_when_the_fonso_moves_while_it_is_read() {
    let mut phone = Phone::new();
    phone.hears(REVIEWS, &reviews_page(&[review("rv_old", 1)], None));
    let late = phone.asks(ARTIFACTS);
    phone.does(at("attic", 7));
    phone.does(Event::Answered(
        late.number,
        answer(&artifacts_page(&[artifact("art_old", 1)], None)),
    ));
    let page = phone.page();
    assert_eq!(
        (page.phase, page.count, page.has_failed),
        (Phase::Reading, 0, false)
    );
    assert_eq!(phone.asked.len(), 2, "it's read there at once");
    phone.reads(&[review("rv_new", 2)], &[]);
    let Opens::Review { computer, .. } = &phone.row("review:rv_new").opens else {
        panic!("it opens")
    };
    assert_eq!(*computer, "attic".into());
    assert_eq!(phone.page().count, 1);
    // Nobody knows for a moment where it is, and that takes nothing away. Only the end of the pairing does.
    phone.does(Event::Is(Whereabouts::NotKnown));
    assert_eq!(phone.page().count, 1);
    phone.does(at("attic", 7));
    assert_eq!(phone.page().count, 1);
    phone.does(Event::Is(Whereabouts::Unpaired));
    assert_eq!(
        (phone.page().count, phone.page().phase),
        (0, Phase::Reading)
    );
}

#[test]
fn older_ones_come_for_both_lists_at_once_and_stay_below_a_new_first_page() {
    let mut phone = Phone::new();
    phone.hears(
        REVIEWS,
        &reviews_page(&[review("rv_4", 40), review("rv_3", 30)], Some("r1")),
    );
    phone.hears(
        ARTIFACTS,
        &artifacts_page(&[artifact("art_4", 41), artifact("art_3", 31)], Some("a1")),
    );
    assert!(phone.page().has_more);
    phone.does(Event::Older);
    // A second tap asks nothing twice.
    phone.does(Event::Older);
    let ways: Vec<_> = phone
        .asked
        .iter()
        .map(|its| its.params["cursor"].clone())
        .collect();
    assert_eq!(ways, ["r1", "a1"]);
    assert!(phone.page().is_loading_older);
    phone.hears(REVIEWS, &reviews_page(&[review("rv_2", 20)], Some("r2")));
    phone.hears(ARTIFACTS, &artifacts_page(&[artifact("art_2", 21)], None));
    let page = phone.page();
    assert_eq!(
        (page.count, page.has_more, page.is_loading_older),
        (6, true, false)
    );

    // Something new comes on top, and one of the first page is a little further down now. Nothing is missing between.
    phone.passes(30_000);
    phone.hears(
        REVIEWS,
        &reviews_page(&[review("rv_5", 50), review("rv_4", 40)], Some("r0")),
    );
    phone.hears(
        ARTIFACTS,
        &artifacts_page(&[artifact("art_4", 41), artifact("art_3", 31)], Some("a1")),
    );
    let rows = [
        "review:rv_5",
        "artifact:art_4",
        "review:rv_4",
        "artifact:art_3",
        "review:rv_3",
        "artifact:art_2",
        "review:rv_2",
    ];
    assert_eq!(phone.keys().1, rows);
    // The cursor is still the one behind the last row.
    phone.does(Event::Older);
    assert_eq!(phone.asked.len(), 1);
    assert_eq!(phone.asks(REVIEWS).params["cursor"], "r2");
    // The same cursor again would never come to an end.
    phone.hears(REVIEWS, &reviews_page(&[review("rv_1", 10)], Some("r2")));
    assert_eq!((phone.page().count, phone.page().has_more), (8, false));
}

#[test]
fn what_is_gone_from_the_first_page_is_gone_and_a_hole_is_never_hidden() {
    let mut phone = Phone::new();
    let first = [review("rv_4", 40), review("rv_3", 30)];
    phone.hears(REVIEWS, &reviews_page(&first, Some("r1")));
    phone.hears(ARTIFACTS, &artifacts_page(&[], None));
    phone.does(Event::Older);
    phone.hears(REVIEWS, &reviews_page(&[review("rv_2", 20)], None));
    phone.passes(30_000);
    phone.hears(
        REVIEWS,
        &reviews_page(&[review("rv_5", 50), review("rv_3", 30)], Some("r1")),
    );
    phone.hears(ARTIFACTS, &artifacts_page(&[], None));
    assert_eq!(
        phone.keys().1,
        ["review:rv_5", "review:rv_3", "review:rv_2"]
    );

    // So much is new that something between the two pages wasn't read.
    phone.passes(30_000);
    phone.does(Event::Older);
    phone.hears(
        REVIEWS,
        &reviews_page(&[review("rv_9", 90), review("rv_8", 80)], Some("r8")),
    );
    phone.hears(ARTIFACTS, &artifacts_page(&[], None));
    assert_eq!(phone.keys().1, ["review:rv_9", "review:rv_8"]);
    assert!(phone.page().has_more);
    phone.does(Event::Older);
    assert_eq!(phone.asks(REVIEWS).params["cursor"], "r8");
}

/// Its cursor is from a list that has begun anew meanwhile.
#[test]
fn an_older_page_that_belongs_nowhere_any_more_is_dropped() {
    let mut phone = Phone::new();
    phone.hears(REVIEWS, &reviews_page(&[review("rv_4", 40)], Some("r4")));
    phone.hears(ARTIFACTS, &artifacts_page(&[], None));
    phone.does(Event::Older);
    let older = phone.asks(REVIEWS);
    phone.passes(30_000);
    let first = phone.asked.iter().rfind(|its| its.operation == REVIEWS);
    let first = first.expect("it's read again").clone();
    phone.ends(
        &first,
        answer(&reviews_page(&[review("rv_9", 90)], Some("r9"))),
    );
    phone.ends(&older, answer(&reviews_page(&[review("rv_3", 30)], None)));
    assert_eq!(phone.keys().1, ["review:rv_9"]);
    assert!(phone.page().has_more && !phone.page().is_loading_older);
}

/// Its new copy makes a new row on top, and the old one is on a page that isn't read again.
#[test]
fn a_file_with_a_new_copy_moves_up_and_leaves_nothing_behind() {
    let mut phone = Phone::new();
    phone.hears(REVIEWS, &reviews_page(&[], None));
    let first = [artifact("art_5", 50), artifact("art_4", 40)];
    phone.hears(ARTIFACTS, &artifacts_page(&first, Some("a1")));
    phone.does(Event::Older);
    phone.hears(ARTIFACTS, &artifacts_page(&[artifact("art_1", 10)], None));
    phone.passes(30_000);
    let mut copy = artifact("art_6", 60);
    copy["copies"] = json!([{"artifactId": "art_6"}, {"artifactId": "art_1"}]);
    phone.hears(REVIEWS, &reviews_page(&[], None));
    phone.hears(
        ARTIFACTS,
        &artifacts_page(&[copy, artifact("art_5", 50)], Some("a0")),
    );
    assert_eq!(
        phone.keys().1,
        ["artifact:art_6", "artifact:art_5", "artifact:art_4"]
    );
}

#[test]
fn a_list_whose_way_on_is_refused_begins_anew_by_itself() {
    for code in ["invalid_cursor", "invalid_request"] {
        let mut phone = Phone::new();
        phone.hears(REVIEWS, &reviews_page(&[review("rv_4", 40)], Some("r4")));
        phone.hears(
            ARTIFACTS,
            &artifacts_page(&[artifact("art_4", 41)], Some("a4")),
        );
        phone.does(Event::Older);
        phone.hears(ARTIFACTS, &artifacts_page(&[artifact("art_3", 31)], None));
        phone.is_refused(REVIEWS, code);
        // What is there stays until the first page has come, and the other list has nothing to do with it.
        assert_eq!(phone.page().count, 3);
        assert_eq!(phone.asked.len(), 1);
        assert_eq!(
            phone.asks(REVIEWS).params,
            json!({"agent": JUNIPER, "limit": 50})
        );
        phone.hears(
            REVIEWS,
            &reviews_page(&[review("rv_5", 50), review("rv_4", 40)], Some("r5")),
        );
        let page = phone.page();
        assert_eq!(
            (page.count, page.has_more, page.has_failed),
            (4, true, false)
        );
        phone.does(Event::Older);
        assert_eq!(phone.asks(REVIEWS).params["cursor"], "r5");
    }
}

#[test]
fn a_failed_reading_keeps_the_rows_and_is_tried_again() {
    let mut phone = Phone::new();
    phone.reads(&[review("rv_1", 1)], &[]);
    phone.passes(30_000);
    let asked = phone.asks(REVIEWS);
    phone.ends(&asked, Came::Body(b"{\"what\":7}".to_vec()));
    phone.hears(ARTIFACTS, &artifacts_page(&[], None));
    let page = phone.page();
    assert_eq!(
        (page.count, page.has_failed, page.phase),
        (1, true, Phase::Read)
    );
    phone.does(Event::TryAgain);
    phone.reads(&[review("rv_1", 1)], &[]);
    assert!(!phone.page().has_failed);
}

/// Nothing is there yet, and it can't be asked.
#[test]
fn a_silent_computer_is_said_and_read_as_soon_as_it_is_there() {
    let mut phone = Phone::starts(None);
    phone.does(Event::Opened(JUNIPER.into()));
    phone.does(is("studio", Standing::Coming));
    phone.does(Event::Shown(true));
    assert!(!phone.page().has_failed, "it's being connected");
    phone.does(is("studio", Standing::Silent));
    assert!(phone.page().has_failed && phone.page().is_there);
    phone.does(Event::TryAgain);
    assert!(phone.page().has_failed);
    phone.passes(100_000);
    phone.does(at("studio", 2));
    assert_eq!((phone.count, phone.page().has_failed), (2, false));
    phone.reads(&[review("rv_1", 1)], &[]);

    // With a new session everything of the old one is over.
    phone.passes(30_000);
    phone.does(is("studio", Standing::Silent));
    assert!(phone.asked.is_empty());
    assert_eq!(phone.page().count, 1);
    phone.does(at("studio", 3));
    assert_eq!(phone.asked.len(), 2);
}

/// An older computer that doesn't know the filter gives the lists of everybody.
#[test]
fn what_belongs_to_another_fonso_is_left_out() {
    let mut phone = Phone::new();
    let mut others = (review("rv_1", 1), artifact("art_1", 1));
    (others.0["agentId"], others.1["agentId"]) = ("agent_moss".into(), "agent_moss".into());
    phone.reads(&[others.0], &[others.1]);
    assert_eq!(phone.page().count, 0);
}
