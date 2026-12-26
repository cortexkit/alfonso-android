//! Starts and stops: each leaves once, and what the computer has written down decides about one in doubt.

use crate::support::*;

/// The same tap comes twice, and later others for the same button.
#[test]
fn a_tap_leaves_once() {
    let mut phone = Phone::started();
    assert_eq!(phone.start(), Some(StartState::Underway));
    assert!(!phone.picked().can_start);
    phone.starts();
    phone.event(Event::CloseSheet);
    phone.event(Event::OpenSheet);
    phone.answers(TARGETS, &both());
    phone.starts();
    assert_eq!(phone.left.len(), 1);
    phone.ends(begun(CUT));
    assert_eq!((phone.start(), phone.page().sheet), (None, None));
    assert_eq!(phone.marks(), ">....");
    assert_eq!(
        phone.stop_row(),
        Stop::Nothing,
        "its record wasn't read yet"
    );
    assert_eq!(phone.page().card.expect("a card").to, Some(name("home-pc")));
    phone.is_said(&record(CUT, "exported", &json!({})));
    assert_eq!(phone.stop_row(), Stop::Offered);
    assert!(phone.kept.is_empty(), "it has its end");
}

/// Only the list has the name of a computer that isn't paired, and the list goes with the sheet. The card has it from its first moment.
#[test]
fn a_move_to_a_computer_that_is_not_paired_has_its_name_at_once() {
    let mut phone = Phone::with(vec![computer("studio", A)]);
    phone.at_the_sheet(&both());
    phone.starts();
    phone.ends(begun(CUT));
    let to = |phone: &Phone| phone.page().card.expect("a card").to.clone();
    assert_eq!(to(&phone), Some(name("Computer B")));
    phone.is_said(&record(CUT, "exported", &json!({})));
    assert!(to(&phone).is_some(), "also when its record doesn't say it");
}

/// The answer is lost, and the request may still arrive: the computer is asking the person. For all that time nothing leaves a second time.
#[test]
fn a_start_whose_answer_is_lost_is_looked_for_and_never_repeated() {
    let mut phone = Phone::started();
    let first = phone.last();
    phone.wait(10 * SECOND);
    phone.ends(End::NotKnown);
    let mut looks = 0;
    while phone.start() == Some(StartState::InDoubt) {
        phone.starts();
        assert!(!phone.picked().can_start);
        phone.answers(MOVES, &moves(&[]));
        looks += 1;
        while phone.start() == Some(StartState::InDoubt) && !phone.wants().contains(&MOVES) {
            phone.wait(SECOND);
        }
    }
    assert_eq!(phone.left.len(), 1);
    assert_eq!(phone.start(), Some(StartState::DidntStart));
    let passed = phone.now.steady - 1_000_000;
    assert_eq!(
        passed,
        LEAVES + LIVES,
        "as soon as it can't arrive any more"
    );
    assert_eq!(looks, 23, "every 15 seconds");

    // The next tap for the same computer has the same key, so the computer would know it again.
    phone.starts();
    assert_eq!(phone.left.len(), 2);
    assert_eq!(phone.last().params, first.params);
}

/// It had arrived. The list says so, by the key, whether the move still runs or not.
#[test]
fn a_lost_start_is_found_by_its_key() {
    let mut phone = Phone::started();
    let key = json!({"request_key": phone.last().key()});
    phone.ends(End::NotKnown);
    phone.answers(MOVES, &moves(&[record(CUT, "sealed", &key)]));
    assert_eq!((phone.start(), phone.marks().as_str()), (None, "x>..."));
    assert!(phone.kept.is_empty());

    // The person has seen the tap leave, so also an end that nobody has seen coming is news.
    let mut phone = Phone::started();
    let key = json!({"request_key": phone.last().key(), "reason": "operator"});
    phone.ends(End::NotKnown);
    phone.answers(MOVES, &moves(&[record(CUT, "aborted", &key)]));
    let stopped = CardState::Stopped {
        why: WhyStopped::ByPerson,
        details: None,
    };
    assert_eq!((phone.start(), phone.card()), (None, stopped));

    // Another device moves it at the same time. That one is followed, and ours is still looked for.
    let mut phone = Phone::started();
    phone.ends(End::NotKnown);
    phone.answers(MOVES, &moves(&[record(CUT, "sealed", &json!({}))]));
    assert_eq!(phone.marks(), "x>...");
    assert_eq!(phone.start(), Some(StartState::InDoubt));
    phone.wait(15 * SECOND);
    assert!(phone.wants().contains(&MOVES));
}

/// The lists say that the Fonso moves before the start has its end. The page follows the move, and the late end changes nothing.
#[test]
fn a_move_that_is_seen_before_its_start_has_ended_is_followed() {
    for end in [begun(CUT), End::NotKnown] {
        let mut phone = Phone::started();
        let key = json!({"request_key": phone.last().key()});
        phone.wait(30 * SECOND);
        phone.place(Some(A), Some(way(CUT)));
        phone.answers(MOVES, &moves(&[record(CUT, "published", &key)]));
        assert_eq!(phone.start(), None);
        phone.ends(end);
        assert_eq!((phone.start(), phone.marks().as_str()), (None, "xx>.."));
        assert_eq!(phone.left.len(), 1);
    }
}

/// The app ends right behind the tap, and nobody ever hears its end.
#[test]
fn a_start_is_still_known_after_an_end_of_the_app() {
    let mut phone = Phone::started();
    let first = phone.last();
    phone.starts_anew();
    assert_eq!(phone.start(), Some(StartState::InDoubt));
    phone.at_the_sheet(&both());
    assert!(!phone.picked().can_start);
    let key = json!({"request_key": first.key()});
    phone.answers(MOVES, &moves(&[record(CUT, "exported", &key)]));
    assert_eq!((phone.start(), phone.marks().as_str()), (None, ">...."));

    // The same without a move, a day later: one look is enough, and the key is still the old one.
    let mut phone = Phone::started();
    phone.now.real += 20 * 60 * MINUTE;
    phone.starts_anew();
    phone.answers(MOVES, &moves(&[]));
    assert_eq!(phone.start(), Some(StartState::DidntStart));
    phone.at_the_sheet(&both());
    phone.starts();
    assert_eq!(phone.last().key(), first.key());

    // Once it was read, it's forgotten.
    phone.ends(End::NotSent);
    phone.event(Event::Close);
    phone.starts_anew();
    assert_eq!(phone.start(), None);
    assert!(phone.kept.is_empty());
}

#[test]
fn the_key_of_a_refused_start_is_free() {
    let mut phone = Phone::started();
    let first = phone.last();
    phone.ends(End::NotSent);
    assert_eq!(phone.start(), Some(StartState::DidntStart));
    phone.starts();
    assert_eq!(phone.last().key(), first.key(), "the computer never saw it");
    phone.ends(End::NotStored { is_full: true });
    assert_eq!(phone.start(), Some(StartState::NotStored { is_full: true }));
    phone.starts();
    assert_eq!(phone.last().key(), first.key());
    phone.ends(refused("operator_declined", &Value::Null));
    assert_eq!(phone.start(), Some(StartState::Refused(Refusal::Declined)));
    phone.starts();
    assert_ne!(phone.last().key(), first.key());

    // Another target is another move.
    let list = targets(&[
        member(B, "Computer B", &json!({})),
        member(C, "laptop", &json!({})),
    ]);
    let mut phone = Phone::new();
    phone.at_the_sheet(&list);
    phone.starts();
    let first = phone.last();
    phone.event(Event::Pick(C.into()));
    assert_eq!(&*phone.picked().member, B, "one is on its way");
    phone.ends(End::NotSent);
    phone.event(Event::Pick(B.into()));
    assert_eq!(phone.start(), Some(StartState::DidntStart));
    phone.event(Event::Pick(C.into()));
    assert_eq!(phone.start(), None, "it was about the other one");
    phone.starts();
    assert_ne!(phone.last().key(), first.key());
    assert_eq!(phone.last().params["to"], C);
}

#[test]
fn a_refusal_stands_until_the_page_is_left() {
    let mut phone = Phone::started();
    phone.event(Event::CloseSheet);
    let detail = json!({"refs": [{"participant": "runner", "reason_code": "run_active"}]});
    phone.ends(refused("agent_busy", &detail));
    let busy = Some(StartState::Refused(Refusal::Busy(Busy::Writing)));
    assert_eq!(phone.start(), busy);
    phone.at_the_sheet(&both());
    assert_eq!(phone.start(), busy);
    phone.event(Event::Close);
    phone.opens();
    assert_eq!(phone.start(), None);

    // It has come while nobody was there, so they read it when they come back.
    let mut phone = Phone::started();
    phone.event(Event::Close);
    phone.ends(refused("move_cap", &Value::Null));
    phone.opens();
    let many = Some(StartState::Refused(Refusal::TooManyMoves));
    assert_eq!(phone.start(), many);
}

/// Two refusals say that the page doesn't know everything.
#[test]
fn some_refusals_have_something_read_again() {
    let mut phone = Phone::started();
    phone.ends(refused("unknown_member", &json!({"to": B, "known": []})));
    assert_eq!(phone.sheet().list, List::Reading);
    phone.answers(TARGETS, &targets(&[member(C, "laptop", &json!({}))]));
    assert_eq!(&*phone.picked().member, C);

    let mut phone = Phone::started();
    phone.ends(refused(
        "move_in_progress",
        &json!({"cut_id": CUT, "step": "preparing"}),
    ));
    let moves_already = Some(StartState::Refused(Refusal::MovesAlready));
    assert_eq!(phone.start(), moves_already);
    phone.answers(MOVES, &moves(&[record(CUT, "preparing", &json!({}))]));
    assert_eq!((phone.start(), phone.marks().as_str()), (None, ">...."));
    assert_eq!(phone.page().sheet, None);

    // Nothing moves there: a service still takes in what has arrived with the last move.
    for (service, is) in [
        (json!("colliculus"), Some("colliculus")),
        (Value::Null, None),
    ] {
        let mut phone = Phone::started();
        let late = json!({ "late_import": service });
        phone.ends(refused("move_in_progress", &late));
        let why = Refusal::StillArrives(is.map(Into::into));
        assert_eq!(phone.start(), Some(StartState::Refused(why)));
        phone.wait(MINUTE);
        assert_eq!(phone.wants(), [""; 0]);
    }
}

#[test]
fn a_stop_leaves_once_and_the_record_says_what_became_of_it() {
    let mut phone = Phone::following("exported", &json!({}));
    assert_eq!(phone.stop_row(), Stop::Offered);
    phone.stops();
    phone.stops();
    assert_eq!(phone.left.len(), 1);
    let its = phone.last();
    assert_eq!(its.operation, ABORT);
    assert_eq!(its.params, json!({"cut_id": CUT, "request_key": its.key()}));
    assert_eq!(phone.stop_row(), Stop::Underway);

    // Its answer is lost. The record goes on as before, because the computer still asks the person.
    phone.ends(End::NotKnown);
    for _ in 0..160 {
        phone.is_said(&record(CUT, "exported", &json!({})));
        assert_eq!(phone.stop_row(), Stop::Underway);
    }
    let stops = json!({"abort_requested": {"reason": "operator", "detail": null}});
    phone.is_said(&record(CUT, "exported", &stops));
    assert_eq!(phone.stop_row(), Stop::Underway);
    assert!(phone.kept.is_empty(), "it has arrived");
    phone.is_said(&record(CUT, "aborted", &json!({"reason": "operator"})));
    assert!(matches!(phone.card(), CardState::Stopped { .. }));
    assert_eq!(phone.left.len(), 1);
}

#[test]
fn a_stop_that_never_arrives_can_be_tried_again_with_its_key() {
    let mut phone = Phone::following("exported", &json!({}));
    phone.stops();
    let first = phone.last();
    phone.ends(End::NotKnown);
    while phone.page().stop.is_none() {
        phone.is_said(&record(CUT, "exported", &json!({})));
    }
    let passed = phone.now.steady - 1_000_000;
    assert!((LEAVES + LIVES..LEAVES + LIVES + 3 * SECOND).contains(&passed));
    let failed = StopFailed {
        from: Some(name("studio")),
        why: StopRefusal::Failed,
    };
    assert_eq!(phone.page().stop, Some(failed));
    assert_eq!(phone.stop_row(), Stop::Offered);
    phone.stops();
    assert_eq!((phone.left.len(), phone.page().stop), (2, None));
    assert_eq!(phone.last().key(), first.key());
}

#[test]
fn a_refused_stop_says_why() {
    let stopped = |end: End| {
        let mut phone = Phone::following("published", &json!({}));
        phone.stops();
        phone.ends(end);
        phone
    };
    for (code, why) in [
        ("operator_declined", StopRefusal::Declined),
        ("operator_presence_unavailable", StopRefusal::CouldntAsk),
        ("caller_forbidden", StopRefusal::Failed),
    ] {
        let phone = stopped(refused(code, &Value::Null));
        assert_eq!(phone.page().stop.map(|its| its.why), Some(why), "{code}");
        assert_eq!(phone.stop_row(), Stop::Offered);
    }
    let phone = stopped(End::NotSent);
    let why = phone.page().stop.map(|its| its.why);
    assert_eq!(why, Some(StopRefusal::Failed));

    // It has gone too far, and the computer says so before the lists do.
    let mut phone = stopped(refused("invalid_state", &Value::Null));
    assert_eq!((phone.stop_row(), phone.page().stop), (Stop::TooLate, None));
    phone.place(None, Some(way(CUT)));
    assert_eq!(phone.stop_row(), Stop::Nothing, "nobody knows where it is");

    // The computer has forgotten it.
    let mut phone = stopped(refused("unknown_move", &Value::Null));
    phone.brings(STATUS, Came::Refused("unknown_move".into()));
    phone.place(Some(A), None);
    assert_eq!(phone.page().card, None);
    let why = phone.page().stop.map(|its| its.why);
    assert_eq!(why, Some(StopRefusal::NoSuchMove));
    assert!(phone.page().row.is_some());
}

/// After an end of the app the record decides about the stop as well.
#[test]
fn a_stop_is_still_known_after_an_end_of_the_app() {
    let mut phone = Phone::following("exported", &json!({}));
    phone.stops();
    phone.starts_anew();
    phone.answers(MOVES, &moves(&[record(CUT, "exported", &json!({}))]));
    assert_eq!(phone.stop_row(), Stop::Underway);
    // The move is over and forgotten before anybody comes back.
    phone.event(Event::Close);
    phone.wait(10 * MINUTE);
    phone.event(Event::Tick);
    assert!(phone.kept.is_empty());
}

/// Without a line on the disk nothing may leave, and the lines have their limit.
#[test]
fn nothing_leaves_that_has_no_room() {
    let mut phone = Phone::new();
    let mut count = 0;
    loop {
        let fonso = format!("agent_{count:016x}");
        phone.event(Event::Open(fonso.as_str().into()));
        phone.event(Event::Fonso(phone.fonso.clone()));
        phone.event(Event::Shown(true));
        phone.at_the_sheet(&both());
        phone.starts();
        let kept: usize = phone
            .kept
            .iter()
            .map(|(key, line)| key.as_str().len() + line.len())
            .sum();
        assert!(kept <= ROOM);
        if phone.left.len() == count {
            break;
        }
        count += 1;
        phone.ends(End::NotKnown);
        phone.event(Event::Close);
        assert!(count < 1_000, "there's no limit");
    }
    assert!(count > 20);
    assert_eq!(phone.start(), Some(StartState::NotStored { is_full: true }));
}

/// The Fonso has left the computer that was asked, so nobody needs to wait for that one.
#[test]
fn a_start_at_a_computer_that_the_fonso_has_left_is_forgotten_when_its_time_is_over() {
    let mut phone = Phone::started();
    phone.ends(End::NotKnown);
    phone.computer_is(0, silent(computer("studio", A)));
    phone.is_now(|fonso| {
        fonso.on = Some("home-pc".into());
        fonso.now.on = Some(B.into());
    });
    assert_eq!(phone.start(), Some(StartState::InDoubt));
    phone.wait(LEAVES + LIVES);
    assert_eq!(phone.start(), None);
    phone.event(Event::CloseSheet);
    phone.at_the_sheet(&both());
    assert_eq!(&*phone.picked().member, A);
    assert!(phone.picked().can_start);
}

/// Until the phone has read what was kept, an old start could still be on its way.
#[test]
fn nothing_leaves_before_the_old_lines_were_read() {
    let mut journey = Journey::new();
    let now = Now {
        steady: 0,
        real: REAL,
    };
    let computers = vec![computer("studio", A), computer("home-pc", B)];
    let orders = journey.handle(Event::Computers(computers), now);
    assert!(orders.contains(&Order::Find("studio".into())));
    let fonso = Phone::new().fonso;
    for event in [
        Event::Open(JUNIPER.into()),
        Event::Fonso(fonso),
        Event::Shown(true),
    ] {
        journey.handle(event, now);
    }
    let orders = journey.handle(Event::OpenSheet, now);
    let [Order::Ask { id, .. }] = orders[..] else {
        panic!("{orders:?}");
    };
    journey.handle(
        Event::Read(id, Came::Answer(both().to_string().into())),
        now,
    );
    let picked = |journey: &Journey| {
        let sheet = journey.page().expect("a page").sheet;
        sheet.expect("a sheet").picked.expect("one is chosen")
    };
    let stamp = picked(&journey).stamp;
    assert!(!picked(&journey).can_start);
    let key = String::from("a new key");
    assert_eq!(journey.handle(Event::Start { stamp, key }, now), []);
    journey.handle(Event::Kept("studio".into(), None), now);
    assert!(picked(&journey).can_start);
}
