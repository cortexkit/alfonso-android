//! The row, the computers in the sheet, and what each of them costs.

use phone_views::Older;

use crate::support::*;

fn can_open(phone: &Phone) -> Option<bool> {
    phone.page().row.map(|row| row.can_open)
}

#[test]
fn the_row_is_there_when_the_computer_offers_a_move_and_nothing_else_moves() {
    let mut phone = Phone::new();
    assert_eq!(can_open(&phone), Some(true));

    // The computer goes to sleep. It has offered it before, so the row rests.
    phone.computer_is(0, silent(computer("studio", A)));
    assert_eq!(can_open(&phone), Some(false));
    phone.event(Event::OpenSheet);
    assert_eq!(phone.page().sheet, None);
    // It's back, and its services are still starting.
    let starts = Computer {
        session: Some(2),
        moves: None,
        ..computer("studio", A)
    };
    phone.computer_is(0, starts);
    assert_eq!(can_open(&phone), Some(false));
    let older = Computer {
        session: Some(2),
        moves: Some(false),
        ..computer("studio", A)
    };
    phone.computer_is(0, older);
    assert_eq!(can_open(&phone), None);

    // Nobody has ever heard whether it offers one.
    let phone = Phone::with(vec![silent(computer("studio", A))]);
    assert_eq!(can_open(&phone), None);

    let mut phone = Phone::new();
    phone.at_the_sheet(&both());
    phone.is_now(|fonso| fonso.changes_harness = true);
    assert_eq!((can_open(&phone), phone.page().sheet), (None, None));
    let mut phone = Phone::new();
    phone.at_the_sheet(&both());
    phone.place(Some(A), Some(way(CUT)));
    assert_eq!((can_open(&phone), phone.page().sheet), (None, None));
    let mut phone = Phone::new();
    phone.is_now(|fonso| fonso.on = None);
    assert_eq!(can_open(&phone), None);
}

#[test]
fn the_list_is_read_each_time_the_sheet_opens() {
    let mut phone = Phone::new();
    for _ in 0..3 {
        phone.event(Event::OpenSheet);
        assert_eq!(phone.sheet().list, List::Reading);
        assert_eq!(phone.sheet().picked, None);
        assert_eq!(phone.wants(), [TARGETS]);
        assert_eq!(phone.asked[0].params, json!({ "agent_id": JUNIPER }));
        phone.answers(TARGETS, &both());
        assert!(matches!(phone.sheet().list, List::Are(_)));
        phone.event(Event::CloseSheet);
        assert_eq!(phone.page().sheet, None);
    }
    phone.event(Event::OpenSheet);
    phone.event(Event::CloseSheet);
    assert_eq!(phone.wants(), [""; 0], "nobody waits for it any more");
}

/// What stands on the sheet for every way in which the list can fail.
#[test]
fn a_list_that_cannot_be_read_says_why_and_can_be_tried_again() {
    let mut phone = Phone::new();
    phone.at_the_sheet(&targets(&[]));
    assert_eq!(phone.sheet().list, List::NoOther);
    assert_eq!(phone.sheet().picked, None);
    phone.event(Event::CloseSheet);

    phone.event(Event::OpenSheet);
    phone.brings(TARGETS, Came::Refused("claim_unavailable".into()));
    assert_eq!(phone.sheet().list, List::NotConfirmed);
    phone.event(Event::ReadAgain);
    assert_eq!(phone.sheet().list, List::Reading);
    phone.brings(TARGETS, Came::Nothing);
    assert_eq!(phone.sheet().list, List::Failed);
    phone.wait(MINUTE);
    assert_eq!(phone.wants(), [""; 0], "the person decides about it");
    phone.event(Event::ReadAgain);
    phone.brings(TARGETS, Came::Refused("unavailable".into()));
    assert_eq!(phone.sheet().list, List::Failed);

    // Only a new session is a reason to try it without them.
    let again = Computer {
        session: Some(2),
        ..computer("studio", A)
    };
    phone.computer_is(0, again);
    phone.answers(TARGETS, &both());
    assert!(phone.picked().can_start);

    // Its own row can't be found on the list, and moving it to where it lives makes no sense.
    let nameless = Computer {
        member: None,
        ..computer("studio", A)
    };
    phone.computer_is(0, nameless);
    let sheet = phone.sheet();
    assert_eq!((sheet.list, sheet.picked), (List::Failed, None));
}

fn row(phone: &Phone, member: &str) -> Target {
    let List::Are(targets) = phone.sheet().list else {
        panic!("a list");
    };
    let its = targets.iter().find(|its| *its.member == *member);
    its.expect("it's on the list").clone()
}

/// What a phone knows of a computer decides what stands at it and what a move there costs. The list itself says the same each time.
#[test]
fn each_connection_has_its_words_and_its_cost() {
    let cost = |is_not_connected, out_of_reach| Costs {
        is_not_connected,
        out_of_reach,
        waits_for: [].into(),
    };
    let paired = Says::CanTake {
        is_paired: Some(true),
    };
    let last_answer = Some(REAL - 180 * MINUTE);
    let too_old = |older| Reach::TooOld { older, last_answer };
    let out = |why| cost(false, Some(why));
    for (reach, says, costs) in [
        (Reach::Answering, paired.clone(), cost(false, None)),
        (Reach::Updating, paired.clone(), cost(false, None)),
        (
            Reach::Connecting { last_answer },
            paired.clone(),
            cost(false, None),
        ),
        (AWAY, Says::NotConnected { last_answer }, cost(true, None)),
        (
            Reach::Refused { last_answer },
            Says::CanTake {
                is_paired: Some(false),
            },
            out(OutOfReach::NotPaired),
        ),
        (
            too_old(Older::TheOther),
            paired.clone(),
            out(OutOfReach::TooOld(Older::TheOther)),
        ),
        (
            too_old(Older::ThisApp),
            paired,
            out(OutOfReach::TooOld(Older::ThisApp)),
        ),
    ] {
        let home_pc = Computer {
            reach,
            ..computer("home-pc", B)
        };
        let mut phone = Phone::with(vec![computer("studio", A), home_pc]);
        phone.at_the_sheet(&both());
        let its = row(&phone, B);
        assert_eq!((its.says, its.costs), (says, costs), "{reach:?}");
        assert_eq!(its.name, Some(name("home-pc")), "as the person calls it");
        assert!(phone.picked().can_start, "each of them can be chosen");
    }
}

/// The page has the sentence before the button can be pressed at all, and a tap that was made on another page does nothing.
#[test]
fn a_target_that_the_phone_cannot_reach_says_so_before_the_tap() {
    let laptop = member(C, "laptop", &json!({}));
    let mut phone = Phone::new();
    phone.at_the_sheet(&targets(&[
        laptop.clone(),
        member(B, "Computer B", &json!({})),
    ]));
    let its = row(&phone, C);
    assert_eq!(its.costs.out_of_reach, Some(OutOfReach::NotPaired));
    assert_eq!(
        its.says,
        Says::CanTake {
            is_paired: Some(false)
        }
    );
    assert_eq!(its.name, Some(name("laptop")));
    assert_eq!(&*phone.picked().member, C);

    // home-pc is chosen, and in the moment of the tap it's unpaired elsewhere.
    phone.event(Event::Pick(B.into()));
    let picked = phone.picked();
    assert!(picked.can_start);
    assert_eq!(row(&phone, B).costs.out_of_reach, None);
    let home_pc = phone.computers.pop();
    phone.event(Event::Computers(phone.computers.clone()));
    let key = String::from("a new key");
    let stamp = picked.stamp;
    phone.event(Event::Start {
        stamp,
        key: key.clone(),
    });
    assert!(phone.left.is_empty(), "they haven't read what it costs now");
    assert_eq!(
        row(&phone, B).costs.out_of_reach,
        Some(OutOfReach::NotPaired)
    );
    assert_ne!(phone.picked().stamp, stamp);

    // The same when it falls silent.
    phone.computers.extend(home_pc);
    phone.event(Event::Computers(phone.computers.clone()));
    let stamp = phone.picked().stamp;
    phone.computer_is(1, silent(computer("home-pc", B)));
    phone.event(Event::Start { stamp, key });
    assert!(phone.left.is_empty());
    assert!(row(&phone, B).costs.is_not_connected);
    phone.starts();
    let its = phone.last();
    assert_eq!(its.operation, MOVE);
    assert_eq!(
        its.params,
        json!({"agent_id": JUNIPER, "to": B, "request_key": its.key()})
    );
}

/// One that is connected goes first. What was chosen then stays, whatever becomes of its connection.
#[test]
fn nothing_jumps_under_a_finger() {
    let list = targets(&[
        member(
            "dd",
            "attic",
            &json!({"can_take": false, "reasons": [{"kind": "unknown"}]}),
        ),
        member(B, "Computer B", &json!({})),
        member(C, "laptop", &json!({})),
    ]);
    let mut phone = Phone::with(vec![computer("studio", A), silent(computer("home-pc", B))]);
    phone.at_the_sheet(&list);
    assert_eq!(&*phone.picked().member, C);
    phone.computer_is(1, computer("home-pc", B));
    assert_eq!(&*phone.picked().member, C);
    phone.event(Event::Pick("dd".into()));
    assert_eq!(&*phone.picked().member, C, "it can't take it");
    phone.event(Event::Pick(B.into()));
    phone.computer_is(1, silent(computer("home-pc", B)));
    assert_eq!(&*phone.picked().member, B);

    // None is connected.
    let mut phone = Phone::with(vec![computer("studio", A), silent(computer("home-pc", B))]);
    phone.at_the_sheet(&both());
    assert_eq!(&*phone.picked().member, B);
}

#[test]
fn services_that_would_wait_are_named_once() {
    let waits = |module: &str| json!({"kind": "waits_for_module", "module": module});
    let reasons = json!([waits("colliculus"), waits("basal"), waits("colliculus")]);
    let mut phone = Phone::new();
    let list = targets(&[member(B, "Computer B", &json!({ "reasons": reasons }))]);
    phone.at_the_sheet(&list);
    let waits_for = row(&phone, B).costs.waits_for;
    let waits_for: Vec<&str> = waits_for.iter().map(|its| &**its).collect();
    assert_eq!(waits_for, ["colliculus", "basal"]);
    assert!(phone.picked().can_start);
}

/// The person on another device was quicker. The new computer has a list of its own.
#[test]
fn a_sheet_follows_the_fonso_to_another_computer() {
    let mut phone = Phone::new();
    phone.at_the_sheet(&both());
    phone.is_now(|fonso| fonso.on = Some("home-pc".into()));
    assert_eq!(phone.sheet().list, List::Reading);
    let asked = phone.take(TARGETS);
    assert_eq!(asked.computer, "home-pc".into());
    let list = Came::Answer(both().to_string().into());
    phone.event(Event::Read(asked.id, list));
    assert_eq!(&*phone.picked().member, A);
}

/// A computer that was paired by its code can still be without an id, and then any stranger on the list could be that one. Nothing is said
/// that could be wrong.
#[test]
fn a_target_is_not_called_unpaired_while_a_paired_computer_has_no_id() {
    let nameless = Computer {
        member: None,
        ..silent(computer("home-pc", B))
    };
    let mut phone = Phone::with(vec![computer("studio", A), nameless]);
    phone.at_the_sheet(&both());
    let its = row(&phone, B);
    assert_eq!(its.says, Says::CanTake { is_paired: None });
    assert_eq!(its.costs.out_of_reach, Some(OutOfReach::MaybeNotPaired));
    assert!(!its.costs.is_not_connected, "nobody knows it");
    let stamp = phone.picked().stamp;
    assert!(phone.picked().can_start);

    // Now it has said it.
    phone.computer_is(1, silent(computer("home-pc", B)));
    let its = row(&phone, B);
    assert!(matches!(its.says, Says::NotConnected { .. }));
    assert_eq!(its.costs.out_of_reach, None);
    assert_ne!(phone.picked().stamp, stamp, "it costs another thing");
}
