//! What crosses to the screen, and when.

use phone_views::{DockCommand, Input, NeedsKey, Part, ViewId};

use crate::support::*;

#[test]
fn the_same_answer_twice_costs_no_batch_and_no_write() {
    let mut phone = Phone::with(&["studio"]);
    let row = with(
        busy("ada"),
        value!({"board": {"statusText": "Hi", "lanes": []}}),
    );
    let place = with(here("ada", 1), value!({"read_at_ms": 1}));
    let later = with(here("ada", 1), value!({"read_at_ms": 2}));
    let question = |seq: u64| {
        let stamp = value!({"asOf": {"incarnation": "run", "seq": seq}});
        value!([with(ask("q", "ada", 0), stamp)])
    };
    let reads = |phone: &mut Phone, place: &Value, seq| {
        phone
            .reads("studio", Part::Names, &names(1, &[name("ada")]))
            .reads("studio", Part::Places, &places(std::slice::from_ref(place)))
            .reads("studio", Part::Fleet, &fleet(std::slice::from_ref(&row)))
            .reads("studio", Part::Questions, &question(seq))
            .reads("studio", Part::Approvals, &cards(&[card("el_1", "ada")]))
            .reads("studio", Part::Rooms, &value!({"rooms": []}));
    };
    reads(&mut phone, &place, 1);
    phone.draws();
    phone.waits(60 * SECOND);
    let stored = phone.stored.len();
    reads(&mut phone, &later, 2);
    assert!(phone.output.changed.is_empty());
    assert_eq!(phone.draws(), 0);
    phone.waits(60 * SECOND);
    assert_eq!(phone.stored.len(), stored);
}

#[test]
fn a_page_that_is_back_where_it_was_gives_no_batch() {
    let mut phone = studio(&["ada"]);
    phone.notice("studio", Part::Fleet, &resync(&[runs("ada")]));
    phone.notice("studio", Part::Fleet, &patch(&[busy("ada")]));
    assert_eq!(phone.output.changed, [ViewId::Home]);
    let back = value!({"agentId": "ada", "activity": "unknown", "activityAtMs": null});
    phone.notice("studio", Part::Fleet, &patch(&[back]));
    assert!(phone.output.changed.is_empty());
    assert_eq!(phone.draws(), 0);
}

#[test]
fn a_slow_screen_gets_one_batch_however_much_has_happened() {
    let mut phone = studio(&["ada", "bo", "cy"]);
    phone.notice(
        "studio",
        Part::Fleet,
        &resync(&[runs("ada"), runs("bo"), runs("cy")]),
    );
    phone.draws();
    let mut quick = studio(&["ada", "bo", "cy"]);
    quick.notice(
        "studio",
        Part::Fleet,
        &resync(&[runs("ada"), runs("bo"), runs("cy")]),
    );
    let revision = phone.home.revision;
    for round in 0..50 {
        let text = format!("Step {round}");
        let news = value!({"agentId": "ada", "board": {"statusText": text, "lanes": []}});
        for phone in [&mut phone, &mut quick] {
            phone.notice("studio", Part::Fleet, &patch(std::slice::from_ref(&news)));
        }
        quick.draws();
    }
    assert_eq!(phone.draws(), 1);
    assert_eq!((phone.home.revision, phone.home.drawn), (revision + 1, 1));
    assert_eq!(phone.home.rows, quick.home.rows);
}

#[test]
fn a_tap_on_a_row_that_has_changed_since_is_refused_and_one_on_another_row_isnt() {
    let mut phone = studio(&["ada", "bo"]);
    phone.notice("studio", Part::Fleet, &resync(&[runs("ada"), runs("bo")]));
    phone.draws();
    let seen = phone.home.revision;
    let current = |phone: &Phone, fonso: &str, seen| phone.views.is_current(&fonso.into(), seen);
    assert!(current(&phone, "ada", seen));

    phone.notice("studio", Part::Fleet, &patch(&[busy("ada")]));
    assert!(
        !current(&phone, "ada", seen),
        "also before the screen has got it"
    );
    assert!(current(&phone, "bo", seen));

    phone.draws();
    assert!(!current(&phone, "ada", seen));
    assert!(current(&phone, "ada", phone.home.revision));
    assert!(current(&phone, "bo", seen));
    assert!(!current(&phone, "nobody", seen));
    assert!(
        !current(&phone, "bo", phone.home.revision + 1),
        "nobody has seen that yet"
    );
}

#[test]
fn a_row_that_has_only_moved_is_still_the_one_that_was_seen() {
    let mut phone = studio(&["ada", "bo", "cy"]);
    phone.reads(
        "studio",
        Part::Questions,
        &value!([ask("a", "ada", 1), ask("b", "bo", 2), ask("c", "cy", 3)]),
    );
    assert_eq!(phone.needs(), ["a", "b", "c"]);
    let seen = phone.bell.revision;
    newest_first(&mut phone);
    assert_eq!(phone.needs(), ["c", "b", "a"]);
    for id in ["a", "b", "c"] {
        assert!(
            phone
                .views
                .is_current_need(&NeedsKey::Question(id.into()), seen),
            "{id}"
        );
    }

    // One that has gone and come back as something else is another row.
    phone.reads("studio", Part::Questions, &value!([ask("b", "bo", 2)]));
    phone.draws();
    let other = with(ask("a", "ada", 1), value!({"question": "Something else?"}));
    phone.reads(
        "studio",
        Part::Questions,
        &value!([other, ask("b", "bo", 2)]),
    );
    phone.draws();
    assert!(
        !phone
            .views
            .is_current_need(&NeedsKey::Question("a".into()), seen)
    );
    assert!(
        phone
            .views
            .is_current_need(&NeedsKey::Question("b".into()), seen)
    );
}

#[test]
fn a_screen_that_has_lost_its_rows_gets_all_of_them() {
    let mut phone = studio(&["ada", "bo"]);
    let rows = std::mem::take(&mut phone.home.rows);
    assert_eq!(phone.draws(), 0);
    phone.views.start_over(ViewId::Home);
    assert_eq!(phone.draws(), 1);
    assert_eq!(phone.home.rows, rows);
}

#[test]
fn the_facts_beside_the_rows_come_without_any_row() {
    let mut phone = studio(&["ada", "bo"]);
    let other = if phone.home.facts.chosen == Some("ada".into()) {
        "bo"
    } else {
        "ada"
    };
    phone.handle(Input::Dock(DockCommand::Chosen(other.into())));
    assert_eq!(phone.output.changed, [ViewId::Home]);
    phone.draws();
    assert_eq!(
        (phone.home.facts.chosen.clone(), phone.home.drawn),
        (Some(other.into()), 0)
    );

    phone.handle(Input::Offline(true));
    assert_eq!(phone.draws(), 2);
    assert!(phone.home.facts.offline && phone.bell.facts.offline);
    assert_eq!(
        (phone.home.drawn, phone.bell.drawn),
        (0, 0),
        "it changes no row"
    );
}
