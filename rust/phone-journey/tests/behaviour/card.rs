//! The card of a move: its lines, "Stop the move", and its ends.

use crate::support::*;

/// For every step and every word about the place: how the lines look, and what stands below them.
#[test]
fn the_place_decides_from_the_moment_at_which_the_other_computer_can_take_it() {
    let (old, new, nobody, third) = (Some(A), Some(B), None, Some(C));
    for (step, on, marks, stop) in [
        ("preparing", old, ">....", Stop::Offered),
        ("exported", old, ">....", Stop::Offered),
        ("sealed", old, "x>...", Stop::Offered),
        ("published", old, "xx>..", Stop::Offered),
        ("published", new, "xxx>.", Stop::TooLate),
        ("published", nobody, "xx...", Stop::Nothing),
        ("published", third, "xx...", Stop::Nothing),
        ("releasing", new, "xxxx>", Stop::TooLate),
        ("releasing", nobody, "xxxx>", Stop::Nothing),
        // The place is a moment behind.
        ("releasing", old, "xxxx>", Stop::TooLate),
        ("sealed", new, "x>...", Stop::TooLate),
        ("sealed", nobody, "x>...", Stop::Nothing),
        ("preparing", third, ">....", Stop::Nothing),
        // A step of a later version.
        ("resting", old, ".....", Stop::Nothing),
        ("resting", new, ".....", Stop::TooLate),
    ] {
        let mut phone = Phone::following(step, &json!({}));
        phone.place(on, Some(way(CUT)));
        let its = (phone.marks(), phone.stop_row());
        assert_eq!(its, (marks.to_owned(), stop), "{step} with {on:?}");
        if stop != Stop::Offered {
            phone.stops();
            assert!(phone.left.is_empty(), "{step} with {on:?}");
        }
    }
}

/// What was so a moment ago says nothing about now.
#[test]
fn a_computer_that_does_not_answer_says_nothing_about_now() {
    let says = |phone: &Phone| (phone.marks(), phone.stop_row());
    let nothing = || ("xx...".to_owned(), Stop::Nothing);
    let runs = || ("xx>..".to_owned(), Stop::Offered);
    let studio = || computer("studio", A);

    let mut phone = Phone::following("published", &json!({}));
    assert_eq!(says(&phone), runs());
    // The session still stands, but nothing comes any more.
    phone.computer_is(
        0,
        Computer {
            reach: AWAY,
            ..studio()
        },
    );
    assert_eq!(says(&phone), nothing());
    phone.computer_is(0, studio());
    assert_eq!(says(&phone), runs());

    // In a new session everything has to be said anew.
    phone.computer_is(0, silent(studio()));
    assert_eq!(says(&phone), nothing());
    let again = Computer {
        session: Some(2),
        ..studio()
    };
    phone.computer_is(0, again);
    assert_eq!(says(&phone), nothing());
    phone.is_said(&record(CUT, "published", &json!({})));
    assert_eq!(says(&phone), runs());

    // A reading that brings nothing.
    phone.wait(2 * SECOND);
    phone.brings(STATUS, Came::Nothing);
    assert_eq!(says(&phone), nothing());
    phone.is_said(&record(CUT, "published", &json!({})));

    // The person comes back after a while.
    phone.event(Event::Shown(false));
    phone.wait(MINUTE);
    assert_eq!(phone.wants(), [""; 0]);
    phone.event(Event::Shown(true));
    assert_eq!(says(&phone), nothing());
    phone.answers(STATUS, &record(CUT, "published", &json!({})));
    assert_eq!(says(&phone), runs());

    // The computer doesn't offer the stop.
    let without = Computer {
        session: Some(2),
        stops: false,
        ..studio()
    };
    phone.computer_is(0, without);
    assert_eq!(says(&phone), ("xx>..".to_owned(), Stop::Nothing));
}

#[test]
fn the_state_is_read_every_two_seconds_and_only_for_a_person_who_looks() {
    let mut phone = Phone::following("exported", &json!({}));
    let mut count = 0;
    for _ in 0..30 {
        phone.wait(SECOND);
        if phone.wants() == [STATUS] {
            count += 1;
            assert_eq!(phone.asked[0].params, json!({ "cut_id": CUT }));
            assert_eq!(phone.asked[0].computer, "studio".into());
            phone.answers(STATUS, &record(CUT, "exported", &json!({})));
        }
    }
    assert_eq!(count, 15);
    phone.wait(2 * SECOND);
    phone.wait(MINUTE);
    assert_eq!(phone.wants(), [STATUS], "one after the other");
    phone.event(Event::Shown(false));
    phone.wait(MINUTE);
    assert_eq!(phone.wants(), [""; 0]);
    assert_eq!(phone.journey.wake_at(), None);
}

fn notes(phone: &Phone) -> Vec<StepNote> {
    let CardState::Moves { steps, .. } = phone.card() else {
        panic!("nothing moves");
    };
    steps.iter().filter_map(|step| step.note.clone()).collect()
}

#[test]
fn a_line_that_waits_says_for_what() {
    let hold = |service: Option<&str>, code: &str| json!({"hold": {"code": code, "module_id": service, "message": "Later."}});
    let basal = || "basal".into();
    for (step, more, is_away, note) in [
        ("published", json!({}), true, Some(StepNote::NotConnected)),
        ("published", json!({}), false, None),
        (
            "published",
            hold(None, "unavailable"),
            true,
            Some(StepNote::NotConnected),
        ),
        (
            "published",
            hold(None, "unavailable"),
            false,
            Some(StepNote::CannotReachIt),
        ),
        (
            "published",
            hold(Some("basal"), "unavailable"),
            true,
            Some(StepNote::GetsReady(basal())),
        ),
        ("sealed", json!({}), true, None),
        (
            "sealed",
            hold(None, "door_busy"),
            true,
            Some(StepNote::Waits),
        ),
        (
            "exported",
            hold(Some("basal"), "unavailable"),
            false,
            Some(StepNote::GetsReady(basal())),
        ),
        (
            "exported",
            hold(Some("basal"), "busy"),
            false,
            Some(StepNote::WaitsFor(basal())),
        ),
    ] {
        let mut phone = Phone::following(step, &more);
        if is_away {
            phone.computer_is(1, silent(computer("home-pc", B)));
        }
        let expected: Vec<_> = note.into_iter().collect();
        assert_eq!(notes(&phone), expected, "{step}, {more}");
        // It only waits, so it can still be stopped.
        assert_eq!(phone.stop_row(), Stop::Offered);
        // Nobody knows whether that is still so.
        if step == "published" {
            phone.place(None, Some(way(CUT)));
            assert_eq!((notes(&phone), phone.marks()), (vec![], "xx...".into()));
        }
    }
    let stops = json!({"abort_requested": {"reason": "operator"}, "hold": {"code": "busy", "module_id": "basal"}});
    let phone = Phone::following("exported", &stops);
    assert_eq!((notes(&phone), phone.stop_row()), (vec![], Stop::Underway));
}

#[test]
fn a_move_that_is_stuck_has_no_button() {
    let stuck = |status: &str, service: Option<&str>| {
        let more = json!({"status": status, "hold": {"code": "x", "module_id": service}});
        Phone::following("exported", &more)
    };
    for (status, service, why) in [
        (
            "held_as_fork",
            Some("basal"),
            Stuck::CouldntTakeOver("basal".into()),
        ),
        (
            "contract_violation",
            Some("basal"),
            Stuck::BrokeItsWord("basal".into()),
        ),
        ("contract_violation", None, Stuck::WaitsForRepair),
    ] {
        let phone = stuck(status, service);
        let CardState::Moves { stuck, stop, .. } = phone.card() else {
            panic!("it still moves");
        };
        assert_eq!((stuck, stop), (Some(why), Stop::Nothing));
        assert_eq!(phone.marks(), "!....");
    }
    let mut phone = stuck("abort_stuck", Some("basal"));
    let service = Some("basal".into());
    assert_eq!(phone.card(), CardState::StopIsStuck { service });
    phone.stops();
    assert!(
        phone.left.is_empty(),
        "only the computer itself can try again"
    );
}

#[test]
fn the_end_stands_until_the_page_is_left() {
    let mut phone = Phone::following("releasing", &json!({}));
    let losses = json!([
        {"participant": "basal", "reason": "optional_participant_absent", "count": 1, "session_ref": "one"},
        {"participant": "basal", "reason": "optional_participant_absent", "count": 1, "session_ref": "two"},
        {"participant": "colliculus", "reason": "too_old", "count": 2, "session_ref": "one"},
        {"participant": "colliculus", "reason": "too_old", "count": 1, "session_ref": "two"},
    ]);
    let warnings = json!([{"code": "release_not_enforced", "message": "It can't block writes.", "module_id": "basal"}]);
    let end = json!({"losses": losses, "warnings": warnings});
    phone.is_said(&record(CUT, "released", &end));
    phone.is_now(|fonso| fonso.on = Some("home-pc".into()));
    phone.place(Some(B), None);
    let moved = CardState::Moved {
        is_paired: Some(true),
        losses: [
            Loss {
                service: "basal".into(),
                what: Lost::StayedBehind,
            },
            Loss {
                service: "colliculus".into(),
                what: Lost::NotCarried(3),
            },
        ]
        .into(),
        warnings: ["It can't block writes.".into()].into(),
    };
    assert_eq!(phone.card(), moved);
    assert!(phone.page().row.is_some(), "it can move on from there");
    phone.wait(MINUTE);
    assert!(!phone.wants().contains(&STATUS));
    phone.event(Event::Shown(false));
    phone.event(Event::Shown(true));
    assert_eq!(phone.card(), moved);
    phone.event(Event::Close);
    phone.opens();
    assert_eq!(phone.page().card, None);
}

/// Without a pairing the Fonso has gone where this phone can't follow it, and the card has to say so. It's right again as soon as the person
/// has paired the computer, with the card still on the screen.
#[test]
fn the_end_says_whether_the_new_computer_is_paired() {
    let mut phone = Phone::following("releasing", &json!({}));
    phone.is_said(&record(CUT, "released", &json!({})));
    phone.place(Some(B), None);
    let is_paired = |phone: &Phone| match phone.card() {
        CardState::Moved { is_paired, .. } => is_paired,
        other => panic!("{other:?}"),
    };
    assert_eq!(is_paired(&phone), Some(true));
    let home_pc = phone.computers.pop().expect("both are paired");
    phone.event(Event::Computers(phone.computers.clone()));
    assert_eq!(is_paired(&phone), Some(false));
    // It's paired, and hasn't said yet which of the computers it is.
    let new = Computer {
        member: None,
        ..home_pc.clone()
    };
    phone.computers.push(new);
    phone.event(Event::Computers(phone.computers.clone()));
    assert_eq!(is_paired(&phone), None);
    phone.computer_is(1, home_pc.clone());
    assert_eq!(is_paired(&phone), Some(true));
    // The other side can end the pairing, too.
    let refuses = Computer {
        reach: Reach::Refused { last_answer: None },
        ..home_pc
    };
    phone.computer_is(1, refuses);
    assert_eq!(is_paired(&phone), Some(false));
}

/// The sentence "Juniper now lives on home-pc" is wrong as soon as somebody has moved it on.
#[test]
fn an_end_goes_when_the_fonso_is_elsewhere_by_now() {
    let mut phone = Phone::following("releasing", &json!({}));
    phone.is_said(&record(CUT, "released", &json!({})));
    for (on, is_there) in [
        (Some(B), true),
        (None, true),
        (Some(C), false),
        (Some(A), false),
    ] {
        phone.place(on, None);
        assert_eq!(phone.page().card.is_some(), is_there, "{on:?}");
    }
    let mut phone = Phone::following("exported", &json!({}));
    phone.is_said(&record(CUT, "aborted", &json!({"reason": "diverged"})));
    for (on, is_there) in [(Some(A), true), (None, true), (Some(B), false)] {
        phone.place(on, None);
        assert_eq!(phone.page().card.is_some(), is_there, "{on:?}");
    }
    // The next move is another one.
    phone.place(Some(A), Some(way("another")));
    let card = phone.page().card.expect("a title");
    assert_eq!((&*card.cut, phone.marks().as_str()), ("another", ""));
    phone.answers(MOVES, &moves(&[record("another", "sealed", &json!({}))]));
    assert_eq!(phone.marks(), "x>...");
}

#[test]
fn an_end_that_nobody_has_seen_coming_is_no_news() {
    // The list still says that it moves, and the computer knows better.
    let mut phone = Phone::new();
    phone.place(Some(A), Some(way(CUT)));
    assert_eq!(phone.marks(), "", "only the title");
    phone.answers(MOVES, &moves(&[record(CUT, "aborted", &json!({}))]));
    assert_eq!(phone.page().card, None);
    phone.wait(MINUTE);
    assert_eq!(
        phone.wants(),
        [""; 0],
        "the list isn't read again and again"
    );

    // It ran when the page was left, and has ended before the person comes back.
    let mut phone = Phone::following("exported", &json!({}));
    phone.event(Event::Close);
    phone.place(Some(A), None);
    phone.opens();
    assert_eq!(phone.page().card, None);
    phone.answers(STATUS, &record(CUT, "aborted", &json!({})));
    assert_eq!(phone.page().card, None);
    assert!(phone.page().row.is_some());
}

/// The move was begun elsewhere, or the app was closed meanwhile.
#[test]
fn a_move_is_found_when_a_computer_names_it_and_after_each_new_session() {
    let mut phone = Phone::new();
    phone.wait(MINUTE);
    assert_eq!(phone.wants(), [""; 0], "nothing says that it moves");
    let again = |session| Computer {
        session: Some(session),
        ..computer("studio", A)
    };
    phone.computer_is(0, again(2));
    phone.brings(MOVES, Came::Nothing);
    assert_eq!(phone.wants(), [""; 0]);
    phone.wait(5 * SECOND);
    let others = [
        json!({"cut_id": "9", "agent_id": "agent_of_somebody", "side": "source", "step": "sealed"}),
        record("8", "aborted", &json!({})),
        record("7", "importing", &json!({"side": "receiver"})),
    ];
    phone.answers(MOVES, &moves(&others));
    assert_eq!(phone.page().card, None);
    phone.wait(MINUTE);
    assert_eq!(phone.wants(), [""; 0], "once in each session");
    phone.computer_is(0, again(3));
    phone.answers(MOVES, &moves(&[record(CUT, "sealed", &json!({}))]));
    assert_eq!(phone.marks(), "x>...");
}

/// Its steps are known only to a computer that this phone can't ask.
#[test]
fn a_move_away_from_a_computer_that_is_not_paired_has_only_its_title() {
    let mut phone = Phone::new();
    let from_elsewhere = OnTheWay {
        from: Some(C.into()),
        ..way(CUT)
    };
    phone.place(None, Some(from_elsewhere));
    let card = phone.page().card.expect("the title");
    assert_eq!((card.from, card.to), (None, Some(name("home-pc"))));
    let title = CardState::Moves {
        steps: [].into(),
        stuck: None,
        stop: Stop::Nothing,
    };
    assert_eq!(card.state, title);
    phone.wait(MINUTE);
    assert_eq!(phone.wants(), [""; 0]);
}

/// The stop was answered in between, so what was asked before it is older than what the page has.
#[test]
fn an_older_answer_does_not_undo_a_newer_one() {
    let mut phone = Phone::following("exported", &json!({}));
    phone.wait(2 * SECOND);
    let asked = phone.take(STATUS);
    phone.wait(SECOND);
    phone.stops();
    let stops = json!({"abort_requested": {"reason": "operator"}});
    phone.ends(done(&record(CUT, "exported", &stops)));
    assert_eq!(phone.stop_row(), Stop::Underway);
    let old = record(CUT, "exported", &json!({}));
    phone.event(Event::Read(asked.id, Came::Answer(old.to_string().into())));
    assert_eq!(phone.stop_row(), Stop::Underway);
}

/// The move leaves a computer that can't be asked, and meanwhile the list of another one is read for a start in doubt. That one says nothing
/// about the move.
#[test]
fn the_list_of_another_computer_does_not_end_a_move() {
    let mut phone = Phone::started();
    phone.ends(End::NotKnown);
    let elsewhere = OnTheWay {
        from: Some(C.into()),
        ..way(CUT)
    };
    phone.place(None, Some(elsewhere));
    phone.answers(MOVES, &moves(&[]));
    assert_eq!(phone.marks(), "", "the title is still there");
}

/// The computer that gets the Fonso is stuck with it. The old one never hears of that, so this one is asked, and for nothing else.
#[test]
fn the_computer_that_gets_the_fonso_is_believed_only_when_it_is_stuck() {
    let is_asked = |phone: &Phone| {
        phone
            .asked
            .iter()
            .any(|its| its.computer.as_str() == "home-pc")
    };
    let held = |more: &Value| {
        let mut its = json!({"side": "receiver", "peer": A, "status": "held_as_fork",
            "hold": {"code": "participant_failed", "module_id": "basal"}});
        for (name, value) in more.as_object().expect("an object") {
            its[name] = value.clone();
        }
        record(CUT, "activating", &its)
    };
    let hands_over = || {
        let mut phone = Phone::following("published", &json!({}));
        phone.wait(MINUTE);
        assert!(!is_asked(&phone), "the old one still has it");
        phone.place(Some(B), Some(way(CUT)));
        phone.is_said(&record(CUT, "published", &json!({})));
        assert_eq!(
            (phone.marks().as_str(), phone.stop_row()),
            ("xxx>.", Stop::TooLate)
        );
        phone
    };
    let stuck = |phone: &Phone| match phone.card() {
        CardState::Moves { stuck, .. } => stuck,
        card => panic!("it still moves: {card:?}"),
    };
    let says = |phone: &Phone| (phone.marks(), phone.stop_row(), stuck(phone));
    let as_before = || ("xxx>.".to_owned(), Stop::TooLate, None);
    let couldnt = |service: Option<&str>| {
        let why = service.map_or(Stuck::WaitsForRepair, |its| {
            Stuck::CouldntTakeOver(its.into())
        });
        ("xxx!.".to_owned(), Stop::Nothing, Some(why))
    };

    // Everything else that it says, and no word at all, changes nothing.
    for other in [
        held(&json!({"status": null})),
        held(&json!({"status": "contract_violation"})),
        held(&json!({"status": null, "step": "aborted"})),
        held(&json!({"cut_id": "another"})),
        held(&json!({"side": "source"})),
    ] {
        let mut phone = hands_over();
        phone.says_of_it("home-pc", &other);
        assert_eq!(says(&phone), as_before(), "{other}");
    }
    let mut phone = hands_over();
    phone.wait(SECOND);
    let nth = phone
        .asked
        .iter()
        .position(|its| its.computer.as_str() == "home-pc");
    let asked = phone.asked.remove(nth.expect("it's asked"));
    phone.event(Event::Read(asked.id, Came::Refused("unknown_move".into())));
    assert_eq!(says(&phone), as_before());

    phone.says_of_it("home-pc", &held(&json!({})));
    assert_eq!(says(&phone), couldnt(Some("basal")));
    phone.is_said(&record(CUT, "published", &json!({})));
    assert_eq!(
        says(&phone),
        couldnt(Some("basal")),
        "the old one doesn't know it"
    );
    phone.says_of_it("home-pc", &held(&json!({"hold": null})));
    assert_eq!(says(&phone), couldnt(None));
    // It was repaired.
    phone.says_of_it("home-pc", &held(&json!({"status": null})));
    assert_eq!(says(&phone), as_before());

    // What it has said doesn't count any more when it's silent.
    phone.says_of_it("home-pc", &held(&json!({})));
    phone.computer_is(1, silent(computer("home-pc", B)));
    assert_eq!(says(&phone), as_before());
    phone.computer_is(1, computer("home-pc", B));
    assert_eq!(says(&phone), couldnt(Some("basal")));

    // The old one goes on, and with that its word counts.
    phone.is_said(&record(CUT, "releasing", &json!({})));
    assert_eq!(says(&phone), ("xxxx>".to_owned(), Stop::TooLate, None));
}

#[test]
fn the_computer_that_gets_the_fonso_is_asked_as_often_as_the_old_one() {
    let mut phone = Phone::following("published", &json!({}));
    phone.place(Some(B), Some(way(CUT)));
    let mut counts = [0, 0];
    for _ in 0..30 {
        phone.wait(SECOND);
        for asked in std::mem::take(&mut phone.asked) {
            counts[usize::from(asked.computer.as_str() == "home-pc")] += 1;
            let body = record(CUT, "published", &json!({})).to_string().into();
            phone.event(Event::Read(asked.id, Came::Answer(body)));
        }
    }
    assert_eq!(counts, [15, 15]);

    // Nobody can ask a computer that this phone isn't paired with.
    let mut phone = Phone::with(vec![computer("studio", A)]);
    phone.follows("published", &json!({}));
    phone.place(Some(B), Some(way(CUT)));
    phone.wait(MINUTE);
    assert!(
        phone
            .asked
            .iter()
            .all(|its| its.computer.as_str() == "studio")
    );
}

/// The phone was unpaired from the computer that the Fonso leaves. Another one still says that it moves.
#[test]
fn a_move_goes_on_without_the_computer_that_it_leaves() {
    let mut phone = Phone::following("exported", &json!({}));
    phone.computers.remove(0);
    phone.event(Event::Computers(phone.computers.clone()));
    assert_eq!(
        (phone.marks().as_str(), phone.stop_row()),
        ("", Stop::Nothing)
    );
}
