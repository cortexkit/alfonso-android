//! Which answers count, and what has to be read again.

use phone_views::{Input, Part, Reach, Standing, Unread, UnreadKind};

use crate::support::*;

#[test]
fn a_late_answer_to_an_older_reading_changes_nothing() {
    let old = |part| match part {
        Part::Names => names(9, &[name("old")]),
        Part::Places => places(&[place("ada", "archived", 9)]),
        Part::Fleet => fleet(&[busy("ada")]),
        Part::Questions => value!([ask("old", "ada", 1)]),
        Part::Approvals => cards(&[card("old", "ada")]),
        Part::Rooms => value!({"rooms": 7}),
    };
    for part in Part::ALL {
        let mut phone = studio(&["ada"]);
        let first = phone.begin("studio", part);
        let second = phone.begin("studio", part);
        phone.answer("studio", part, first, &old(part));
        assert_eq!(phone.draws(), 0, "{part:?}");
        assert!(phone.output.store.is_empty(), "{part:?}");
        phone.answer("studio", part, second, &old(part));
        assert_eq!(phone.draws() > 0, part != Part::Rooms, "{part:?}");
        phone.answer("studio", part, second, &old(part));
        assert_eq!(phone.draws(), 0, "{part:?} was answered a second time");
    }
}

#[test]
fn an_answer_for_a_computer_that_was_unpaired_meanwhile_is_dropped() {
    let mut phone = studio(&["ada"]);
    let asked = phone.begin("studio", Part::Questions);
    phone.pairs(&[]).pairs(&["studio"]);
    phone.begin("studio", Part::Questions);
    phone.answer(
        "studio",
        Part::Questions,
        asked,
        &value!([ask("q", "ada", 1)]),
    );
    assert!(phone.needs().is_empty());
}

#[test]
fn an_answer_that_cant_be_read_changes_no_row_and_is_asked_for_anew() {
    for part in Part::ALL {
        let mut phone = studio(&["ada"]);
        phone.reads("studio", Part::Questions, &value!([ask("q", "ada", 1)]));
        phone.draws();
        let (home, bell) = (phone.home.rows.clone(), phone.bell.rows.clone());
        phone.reads("studio", part, &value!("nonsense"));
        // Only the facts of the bell name the computer, and only when its questions or approvals can't be read.
        let is_said = matches!(part, Part::Questions | Part::Approvals);
        assert_eq!(phone.draws(), usize::from(is_said), "{part:?}");
        assert_eq!(phone.bell.facts.unreadable.is_empty(), !is_said, "{part:?}");
        assert_eq!(
            (&phone.home.rows, &phone.bell.rows),
            (&home, &bell),
            "{part:?}"
        );
        phone.reads("studio", part, &value!("nonsense"));
        assert_eq!(phone.draws(), 0, "{part:?} was said already");
        assert!(phone.wants("studio", part), "{part:?}");
        phone.begin("studio", part);
        phone.waits(1);
        assert!(!phone.wants("studio", part), "{part:?} is being read");
    }
}

/// "Nothing has changed" refers to names that the phone doesn't have.
#[test]
fn unchanged_names_say_nothing_to_a_phone_without_names() {
    let unchanged = value!({
        "generation": 1, "incarnation": "run", "logPosition": 1, "token": "run:1", "unchanged": true,
    });
    let mut phone = Phone::with(&["studio"]);
    phone.reads("studio", Part::Names, &unchanged);
    assert!(phone.wants("studio", Part::Names));
    phone.draws();
    assert!(!phone.home.facts.names_read);

    let mut phone = studio(&["ada"]);
    phone.reads("studio", Part::Names, &unchanged);
    assert!(!phone.wants("studio", Part::Names));
    assert_eq!((phone.draws(), phone.dock()), (0, vec!["ada"]));
}

#[test]
fn a_reading_that_fails_is_still_needed() {
    for part in Part::ALL {
        let mut phone = studio(&["ada"]);
        let asked = phone.begin("studio", part);
        let computer = "studio".into();
        phone.handle(Input::Failed {
            computer,
            part,
            asked,
        });
        assert!(phone.wants("studio", part), "{part:?}");
        assert_eq!(phone.draws(), 0, "{part:?}");
    }
}

/// The watches of names and places only say that something has changed.
#[test]
fn a_hint_is_settled_only_by_a_reading_that_began_after_it() {
    for (part, before, after) in [
        (
            Part::Names,
            names(2, &[with(name("ada"), value!({"displayName": "Adam"}))]),
            names(3, &[with(name("ada"), value!({"displayName": "Ada"}))]),
        ),
        (
            Part::Places,
            places(&[place("ada", "archived", 2)]),
            places(&[here("ada", 3)]),
        ),
    ] {
        let mut phone = studio(&["ada"]);
        let asked = phone.begin("studio", part);
        phone.notice("studio", part, &after);
        assert_eq!(phone.draws(), 0, "{part:?}: the rows of a hint aren't used");
        assert!(
            phone.wants("studio", part),
            "{part:?}: the open reading is too old"
        );
        phone.answer("studio", part, asked, &before);
        assert_eq!(phone.draws(), 1, "{part:?}: it counts all the same");
        assert!(phone.wants("studio", part), "{part:?}");
        phone.reads("studio", part, &after);
        assert!(!phone.wants("studio", part), "{part:?}");
    }
}

#[test]
fn a_lost_notice_makes_the_part_be_read_anew() {
    let mut phone = studio(&["ada"]);
    phone.notice("studio", Part::Fleet, &resync(&[runs("ada")]));
    assert!(phone.views.cursor(&"studio".into(), Part::Fleet).is_some());
    phone.notice("studio", Part::Fleet, &value!({"kind": 7}));
    assert!(phone.wants("studio", Part::Fleet));
    phone.notice("studio", Part::Fleet, &patch(&[busy("ada")]));
    assert_eq!(
        phone.draws(),
        0,
        "a change to a list that nobody has any more"
    );
    let cursor = phone.views.cursor(&"studio".into(), Part::Fleet);
    assert!(cursor.is_none(), "the watch has to begin from nothing");
    phone.notice("studio", Part::Fleet, &resync(&[busy("ada")]));
    assert!(!phone.wants("studio", Part::Fleet));
    assert_eq!(phone.fonso("ada").standing, Standing::Working);

    for part in [Part::Questions, Part::Approvals, Part::Rooms] {
        phone.notice("studio", part, &value!({"kind": 7}));
        assert!(phone.wants("studio", part), "{part:?}");
    }
}

/// A list that was read with its own call isn't the one that the watch had, so its changes don't fit any more.
#[test]
fn changes_of_a_watch_dont_apply_to_a_list_that_was_read_by_itself() {
    let mut phone = studio(&["ada"]);
    phone.notice("studio", Part::Fleet, &resync(&[runs("ada")]));
    phone.reads("studio", Part::Fleet, &fleet(&[runs("ada")]));
    phone.draws();
    phone.notice("studio", Part::Fleet, &patch(&[busy("ada")]));
    assert_eq!(phone.draws(), 0);
    assert!(phone.wants("studio", Part::Fleet));
}

#[test]
fn places_are_asked_for_by_the_names_of_all_computers() {
    let mut phone = Phone::with(&["studio", "workshop"]);
    let asks = |phone: &mut Phone, computer: &str| -> Vec<String> {
        let begun = phone
            .views
            .begin(&computer.into(), Part::Places)
            .expect("it's paired");
        begun.fonsos.iter().map(ToString::to_string).collect()
    };
    assert!(
        asks(&mut phone, "studio").is_empty(),
        "no names yet, so nothing to ask"
    );
    phone.reads("studio", Part::Names, &names(1, &[name("ada")]));
    assert!(phone.wants("studio", Part::Places) && phone.wants("workshop", Part::Places));
    phone.reads("workshop", Part::Names, &names(1, &[name("bo")]));
    assert_eq!(asks(&mut phone, "studio"), ["ada", "bo"]);

    // The answers of two calls come together.
    let asked = phone.begin("studio", Part::Places);
    let bodies = [here("ada", 1), here("bo", 1)]
        .map(|row| places(&[row]).to_string().into_bytes())
        .to_vec();
    phone.handle(Input::Answer {
        computer: "studio".into(),
        part: Part::Places,
        asked,
        bodies: bodies.clone(),
    });
    assert!(!phone.wants("studio", Part::Places) && phone.wants("workshop", Part::Places));
    for fonso in ["ada", "bo"] {
        let row = phone.fonso(fonso);
        assert_eq!(
            row.computer.expect("two are paired").name.as_ref(),
            "studio's name"
        );
    }

    // From the disk they come back as the one body that they were written as.
    let body = phone.stored_part("studio", Part::Places).1;
    let mut again = Phone::starts(Default::default(), &["studio", "workshop"]);
    again.reads("studio", Part::Names, &names(1, &[name("ada"), name("bo")]));
    again.restores("studio", Part::Places, &body, START);
    assert_eq!(
        again.fonso("bo").reach,
        Some(Reach::Connecting {
            last_answer: Some(START)
        })
    );

    // One of two bodies that can't be read spoils the answer.
    let asked = phone.begin("studio", Part::Places);
    phone.handle(Input::Answer {
        computer: "studio".into(),
        part: Part::Places,
        asked,
        bodies: vec![bodies[0].clone(), b"{".to_vec()],
    });
    assert_eq!(phone.draws(), 0);
    assert!(phone.wants("studio", Part::Places));
}

#[test]
fn a_new_fonso_makes_the_places_be_read() {
    let mut phone = studio(&["ada"]);
    assert!(!phone.wants("studio", Part::Places));
    phone.reads("studio", Part::Names, &names(2, &[name("ada"), name("bo")]));
    assert!(phone.wants("studio", Part::Places));
    phone.reads(
        "studio",
        Part::Places,
        &places(&[here("ada", 1), here("bo", 1)]),
    );
    assert!(!phone.wants("studio", Part::Places));
    phone.reads("studio", Part::Names, &names(3, &[name("bo")]));
    assert!(
        !phone.wants("studio", Part::Places),
        "one that has gone needs no place"
    );
}

/// The questions that came with a Fonso may be missing in a list that is older than its move, and a badge that counts
/// from such a list would never be certain.
#[test]
fn after_a_fonso_has_come_to_a_computer_its_questions_are_read_once_more() {
    let mut phone = Phone::with(&["studio", "workshop"]);
    settle(&mut phone, "studio", 1, &["ada"]);
    phone
        .reads("workshop", Part::Names, &names(1, &[name("ada")]))
        .reads("workshop", Part::Places, &places(&[on("ada", 1, "studio")]))
        .reads("workshop", Part::Fleet, &fleet(&[]))
        .reads("workshop", Part::Questions, &value!([]))
        .reads("workshop", Part::Approvals, &cards(&[]));
    assert!(phone.output.read_anew.is_empty());
    assert!(phone.fonso("ada").badge.exact);

    let open = phone.begin("workshop", Part::Questions);
    phone.reads("workshop", Part::Places, &places(&[here("ada", 2)]));
    assert!(phone.wants("workshop", Part::Questions));
    assert!(!phone.wants("studio", Part::Questions));
    assert!(!phone.fonso("ada").badge.exact);
    phone.answer("workshop", Part::Questions, open, &value!([]));
    assert!(
        phone.wants("workshop", Part::Questions),
        "that reading began before the move"
    );
    phone.reads("workshop", Part::Questions, &value!([ask("q", "ada", 1)]));
    assert!(phone.output.read_anew.is_empty());
    let badge = phone.fonso("ada").badge;
    assert_eq!((badge.waiting, badge.exact), (1, true));
}

#[test]
fn a_list_in_pages_is_shown_when_the_last_is_there() {
    let mut phone = studio(&["ada"]);
    let asked = phone.begin("studio", Part::Approvals);
    let first = with(
        cards(&[card("el_1", "ada")]),
        value!({"continuation": {"after": "el_1"}}),
    );
    phone.answer("studio", Part::Approvals, asked, &first);
    let [(computer, part, page, next)] = &phone.output.next_page[..] else {
        panic!("one more page")
    };
    assert_eq!((computer.as_str(), *part), ("studio", Part::Approvals));
    assert_eq!((*page, next.get()), (asked, r#"{"after":"el_1"}"#));
    assert!(phone.needs().is_empty());
    phone.answer(
        "studio",
        Part::Approvals,
        asked,
        &cards(&[card("el_2", "ada")]),
    );
    assert!(phone.output.next_page.is_empty());
    assert_eq!(phone.needs(), ["el_1", "el_2"]);
}

#[test]
fn a_reading_names_what_is_held_and_unchanged_keeps_it() {
    let mut phone = studio(&["ada"]);
    phone.reads("studio", Part::Approvals, &cards(&[card("el_1", "ada")]));
    phone.draws();
    for (part, held) in [
        (Part::Names, Some("run:1")),
        (Part::Places, None),
        (Part::Fleet, Some("t:1")),
        (Part::Questions, None),
        (Part::Approvals, Some("r:1")),
    ] {
        let begun = phone
            .views
            .begin(&"studio".into(), part)
            .expect("it's paired");
        assert_eq!(begun.if_revision.as_deref(), held, "{part:?}");
        if held.is_some() {
            let unchanged = value!({
                "unchanged": true, "generation": 1, "incarnation": "run", "logPosition": 1,
                "token": held,
            });
            phone.answer("studio", part, begun.asked, &unchanged);
            assert_eq!(
                (phone.draws(), phone.output.read_anew.len()),
                (0, 0),
                "{part:?}"
            );
        }
    }
    assert_eq!(phone.needs(), ["el_1"]);

    // After a notice the list isn't the one that the token names.
    phone.notice("studio", Part::Fleet, &resync(&[runs("ada")]));
    let begun = phone
        .views
        .begin(&"studio".into(), Part::Fleet)
        .expect("it's paired");
    assert_eq!(begun.if_revision, None);
}

/// What the last output says about a body that can't be used.
fn unread(phone: &Phone) -> Option<(Part, UnreadKind, &str)> {
    match &phone.output.unreadable[..] {
        [] => None,
        [one] => {
            assert_eq!(one.computer.as_str(), "studio");
            Some((one.part, one.kind, &one.reason))
        }
        more => panic!("one input has one body: {more:?}"),
    }
}

/// A question or an approval can hold anything, and the reason goes into a record that others may read.
#[test]
fn a_body_that_cant_be_used_is_named_with_a_reason_that_quotes_nothing_of_it() {
    let bodies: [&[u8]; 9] = [
        b"",
        b"\"Secret words\"",
        b"{\"Secret words\": \"Secret words\"}",
        b"{\"result\": \"Secret words\"}",
        b"{\n\"agents\": [\n\"Secret words",
        b"\xffSecret words",
        b"{\"kind\": {\"Secret words\": 1}, \"type\": [\"Secret words\"], \"agents\": {\"Secret words\": 1}}",
        br#"{"agents": "Secret words", "token": "Secret words", "records": "Secret words", "rooms": "Secret words",
             "kind": "changes", "type": "changed", "cursor": "Secret words", "final": "Secret words"}"#,
        br#"{"agents": "Secret words", "agents": "Secret words", "records": [], "records": "Secret words",
             "rooms": "Secret words", "rooms": [], "kind": "Secret words", "kind": "Secret words",
             "type": "Secret words", "type": "Secret words"}"#,
    ];
    let is_hint = |part| matches!(part, Part::Names | Part::Places);
    for part in Part::ALL {
        for body in bodies {
            for kind in [UnreadKind::Answer, UnreadKind::Notice] {
                if kind == UnreadKind::Notice && is_hint(part) {
                    continue;
                }
                let what = format!("{part:?} {kind:?} {}", String::from_utf8_lossy(body));
                let mut phone = studio(&["ada"]);
                let (computer, body) = ("studio".into(), body.to_vec());
                let input = match kind {
                    UnreadKind::Answer => Input::Answer {
                        computer,
                        part,
                        asked: phone.begin("studio", part),
                        bodies: vec![body],
                    },
                    UnreadKind::Notice => Input::Notice {
                        computer,
                        part,
                        body,
                    },
                };
                phone.handle(input);
                let Some((its, of, reason)) = unread(&phone) else {
                    panic!("it isn't named: {what}")
                };
                assert_eq!((its, of), (part, kind), "{what}");
                assert!(!reason.is_empty() && !reason.contains('\n'), "{what}");
                assert!(!reason.contains("Secret"), "{what}: {reason}");
                assert!(phone.wants("studio", part), "{what}");
                phone.waits(1);
                assert_eq!(unread(&phone), None, "it's said once: {what}");
            }
        }
    }
}

#[test]
fn the_reason_says_what_is_wrong() {
    let mut phone = studio(&["ada"]);
    phone.reads("studio", Part::Fleet, &value!({"token": "t"}));
    assert_eq!(
        phone.output.unreadable,
        [Unread {
            computer: "studio".into(),
            part: Part::Fleet,
            kind: UnreadKind::Answer,
            reason: "missing field `agents`".to_owned(),
        }]
    );

    // One entry without a version spoils the whole notice, because the list can't be followed any more.
    let point = |seq| value!({"incarnation": "run", "scope": "s", "seq": seq});
    let notice = |kind: &str, seq| value!({"kind": kind, "asOf": point(seq), "cursor": point(seq)});
    phone.notice("studio", Part::Questions, &notice("resync", 1));
    phone.reads("studio", Part::Questions, &value!([]));
    let more = value!({"changed": [{"row": ask("q", "ada", 1)}], "ids": ["q"]});
    let broken = with(notice("changes", 2), more);
    phone.notice("studio", Part::Questions, &broken);
    let (part, kind, reason) = unread(&phone).expect("it's named");
    assert_eq!((part, kind), (Part::Questions, UnreadKind::Notice));
    assert!(reason.contains("missing field `version`"), "{reason}");
    assert!(phone.wants("studio", Part::Questions));
}

/// The phone has named no answer that "nothing has changed" could refer to.
#[test]
fn unchanged_cant_be_used_when_nobody_asked_for_changes() {
    let unchanged = value!({
        "generation": 1, "incarnation": "run", "logPosition": 1, "token": "run:1", "unchanged": true,
    });
    for part in [Part::Names, Part::Fleet, Part::Approvals] {
        let mut phone = Phone::with(&["studio"]);
        phone.reads("studio", part, &unchanged);
        assert!(unread(&phone).is_some(), "{part:?}");
        assert!(phone.wants("studio", part), "{part:?}");
    }

    let mut phone = studio(&["ada"]);
    let asked = phone.begin("studio", Part::Approvals);
    let first = with(cards(&[]), value!({"continuation": {"after": "el_1"}}));
    phone.answer("studio", Part::Approvals, asked, &first);
    phone.answer("studio", Part::Approvals, asked, &unchanged);
    assert!(unread(&phone).is_some(), "in place of the second page");
    assert!(phone.wants("studio", Part::Approvals));
    phone.reads("studio", Part::Approvals, &cards(&[card("el_1", "ada")]));
    assert!(!phone.wants("studio", Part::Approvals));
    assert_eq!(phone.needs(), ["el_1"]);
}

#[test]
fn a_body_that_can_be_used_isnt_named_whatever_is_in_its_rows() {
    let nonsense = value!("nonsense");
    let nameless = value!({
        "type": "changed", "card": {"elicitationId": 7}, "cursor": {"instance": "i", "version": 1},
    });
    let unknown = value!({"kind": "news", "cursor": "c", "final": true, "agents": []});
    let notices = [
        ("a hint", Part::Names, &nonsense),
        ("a hint", Part::Places, &nonsense),
        ("an unknown kind", Part::Fleet, &unknown),
        ("an unknown kind", Part::Questions, &unknown),
        ("an unknown kind", Part::Rooms, &unknown),
        (
            "changes to another list",
            Part::Fleet,
            &patch(&[busy("ada")]),
        ),
        ("an approval without an id", Part::Approvals, &nameless),
    ];
    for (what, part, body) in notices {
        let mut phone = studio(&["ada"]);
        phone.notice("studio", part, body);
        assert_eq!(unread(&phone), None, "{what}: {part:?}");
    }
    let rows = value!([7, {}, null]);
    for (part, body) in [
        (Part::Names, with(names(2, &[]), value!({"agents": rows}))),
        (Part::Places, value!({"agents": rows})),
        (Part::Fleet, value!({"agents": rows})),
        (Part::Questions, rows.clone()),
        (Part::Approvals, value!({"records": rows})),
        (Part::Rooms, value!({"rooms": rows})),
    ] {
        let mut phone = studio(&["ada"]);
        phone.reads("studio", part, &body);
        assert_eq!(unread(&phone), None, "{part:?}");

        // Nobody waits for the first of these two any more.
        let late = phone.begin("studio", part);
        phone.begin("studio", part);
        phone.answer("studio", part, late, &nonsense);
        assert_eq!(unread(&phone), None, "{part:?}");
    }
    let mut phone = Phone::starts(Default::default(), &["studio"]);
    phone.restores("studio", Part::Names, b"{", START);
    assert_eq!(unread(&phone), None, "a body from the disk");
}
