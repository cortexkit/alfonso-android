//! A hire on its way: its line, its bytes, and when it goes again.

use phone_changes::{
    Action, Call, ChangeId, CommandId, ComputerId, Done, End, Event, Hire, HireLine, Millis, Order,
    Outcome, StorageTrouble, Why,
};
use phone_hiring::{Heard, HireNow, Stage, Standing};

use crate::support::{
    DAY, DID_NOT_RUN, LOST, MAC, MINUTE, Phone, SECOND, orders, ran, refused, sends,
};

const PRESS: CommandId = CommandId(70);

/// With blanks and an order that nobody would write anew.
const PARAMS: &str = r#"{ "request_key":"key-1",  "purpose" : "The signs.", "name":"Kestrel"}"#;

const STARTED: &str = r#"{"result":{"state":"started","agent_id":"agent_7"}}"#;
const STOPPED: &str =
    r#"{"result":{"state":"failed","step":"d","code":"start_failed","agent_id":"agent_7"}}"#;
const REFUSED: &str = r#"{"result":{"state":"refused","code":"folder_not_approved"}}"#;

fn hire(key: &str) -> Hire {
    Hire {
        key: key.into(),
        computer: MAC,
        params: PARAMS.replace("key-1", key),
        standing: Standing::Free,
        instead_of: None,
    }
}

/// A phone in front with a session, that knows its lines.
fn phone(lines: Vec<HireLine>) -> Phone {
    let mut phone = Phone::connected();
    phone.event(Event::InFront(true));
    phone.event(Event::HiresFound(lines));
    phone
}

fn press(phone: &mut Phone, hire: Hire) {
    phone.event(Event::Hire {
        id: PRESS,
        again: false,
        hire,
    });
}

/// One that has just gone out, and its line.
fn on_its_way() -> (Phone, ChangeId, HireLine) {
    let mut phone = phone(Vec::new());
    press(&mut phone, hire("key-1"));
    let [
        Action::StoreHire {
            id: PRESS,
            line,
            instead_of: None,
        },
    ] = &phone.said[..]
    else {
        panic!("{:?}", phone.said);
    };
    let line = line.clone();
    phone.event(Event::HireStored(PRESS));
    let (change, ..) = phone.sent();
    (phone, change, line)
}

fn states(said: &[Action]) -> Vec<HireNow> {
    let states = said.iter().filter_map(|action| match action {
        Action::Hire { now, .. } => Some(now.clone()),
        _ => None,
    });
    states.collect()
}

fn state(phone: &Phone) -> HireNow {
    states(&phone.said).pop().expect("it says how it stands")
}

fn rests(phone: &Phone) -> Heard {
    match state(phone).stage {
        Stage::Rests(heard) => heard,
        other => panic!("{other:?}"),
    }
}

#[test]
fn nothing_goes_before_the_line_is_there_and_then_the_very_bytes() {
    let mut phone = phone(Vec::new());
    press(&mut phone, hire("key-1"));
    assert_eq!(sends(&phone.said), []);
    phone.wait(SECOND);
    assert_eq!(sends(&phone.said), []);
    phone.event(Event::HireStored(PRESS));
    assert_eq!(phone.replied(), End::Done(Done::Kept));
    let (_, call, time) = phone.sent();
    let expected = Call {
        service: "prefrontal",
        operation: "agent.hire",
        params: PARAMS.into(),
    };
    assert_eq!((call, time), (expected, 120 * SECOND));
    assert_eq!(orders(&phone.said), [Order::hire("key-1")]);
    let hiring = Stage::Hiring {
        waits_for_computer: false,
    };
    assert_eq!(
        state(&phone),
        HireNow {
            standing: Standing::Free,
            stage: hiring
        }
    );
}

#[test]
fn without_a_line_nothing_goes() {
    for (trouble, why) in [
        (StorageTrouble::Full, Why::StorageFull),
        (StorageTrouble::Other, Why::Storage),
    ] {
        let mut phone = phone(Vec::new());
        press(&mut phone, hire("key-1"));
        phone.event(Event::HireNotStored(PRESS, trouble));
        assert_eq!(phone.replied(), End::Refused(why.into()));
        let full = trouble == StorageTrouble::Full;
        assert_eq!(state(&phone).stage, Stage::NotStored { full });
        assert_eq!(sends(&phone.wait(DAY)), []);
        // The person presses once more, with the same key.
        press(&mut phone, hire("key-1"));
        assert!(matches!(phone.said[..], [Action::StoreHire { .. }]));
    }
    // The storage never says anything. If it writes the line after all, that one is deleted.
    let mut phone = phone(Vec::new());
    press(&mut phone, hire("key-1"));
    let said = phone.wait(MINUTE);
    assert!(said.contains(&Action::DeleteHire("key-1".into())));
    assert_eq!(phone.replied(), End::Refused(Why::Storage.into()));
}

#[test]
fn a_lost_answer_brings_the_same_bytes_again_after_5_15_and_45_seconds() {
    let (mut phone, mut change, _) = on_its_way();
    for pause in [5, 15, 45] {
        phone.ends(change, LOST);
        // The pages hear of it once.
        let told = states(&phone.said);
        assert_eq!(told.len(), usize::from(pause == 5));
        assert!((told.iter()).all(|now| now.standing == Standing::MayHaveHired));
        assert_eq!(sends(&phone.wait(pause * SECOND - 1)), []);
        let said = phone.wait(1);
        let [(next, call, _)] = &sends(&said)[..] else {
            panic!("{said:?}");
        };
        assert_eq!(call.params, PARAMS);
        change = *next;
    }
    phone.ends(change, LOST);
    assert_eq!(rests(&phone), Heard::NoAnswer);
    assert_eq!(phone.changes.wake_at(), None);
    assert_eq!(sends(&phone.wait(DAY)), []);

    // "Try again" gives it all of this once more, with the same bytes.
    phone.event(Event::HireAgain("key-1".into()));
    let (change, call, _) = phone.sent();
    assert_eq!(call.params, PARAMS);
    phone.ends(change, LOST);
    phone.wait(5 * SECOND);
    let (change, ..) = phone.sent();
    phone.ends(change, ran(STARTED));
    assert_eq!(
        rests(&phone),
        Heard::Started {
            fonso: Some("agent_7".into())
        }
    );
    assert_eq!(state(&phone).standing, Standing::Settled);
}

#[test]
fn an_end_that_nobody_reports_is_a_lost_answer() {
    let (mut phone, ..) = on_its_way();
    assert_eq!(sends(&phone.wait(150 * SECOND)), []);
    assert_eq!(sends(&phone.wait(5 * SECOND)).len(), 1);
}

#[test]
fn in_the_back_nothing_goes_again_by_itself() {
    let (mut phone, change, _) = on_its_way();
    phone.event(Event::InFront(false));
    phone.ends(change, LOST);
    assert_eq!(sends(&phone.wait(DAY)), []);
    phone.event(Event::InFront(true));
    assert_eq!(sends(&phone.said).len(), 1);
}

#[test]
fn what_surely_didnt_run_costs_nothing() {
    let (mut phone, mut change, _) = on_its_way();
    for _ in 0..10 {
        phone.ends(change, DID_NOT_RUN);
        let said = phone.wait(45 * SECOND);
        change = sends(&said).pop().expect("it goes again").0;
    }
    phone.event(Event::SessionDown(MAC));
    phone.ends(change, DID_NOT_RUN);
    let waits = Stage::Hiring {
        waits_for_computer: true,
    };
    assert_eq!(
        state(&phone),
        HireNow {
            standing: Standing::Free,
            stage: waits
        }
    );
    assert_eq!(sends(&phone.wait(DAY)), []);
    // It goes as soon as the computer is there.
    phone.event(Event::SessionUp(MAC));
    let (change, ..) = phone.sent();
    phone.ends(change, LOST);
    assert_eq!(sends(&phone.wait(5 * SECOND)).len(), 1);
}

#[test]
fn an_answer_ends_it_and_the_line_goes_when_the_person_has_seen_it() {
    let bad_call = || refused("caller_not_admitted");
    for (outcome, goes) in [
        (ran(STARTED), true),
        (ran(REFUSED), true),
        (bad_call(), true),
        (ran(r#"{"result":{"state":"abandoned"}}"#), true),
        // Those can go on, and their line has the only key for it.
        (ran(STOPPED), false),
        (ran("{}"), false),
        (Outcome::LeftOut, false),
    ] {
        let (mut phone, change, _) = on_its_way();
        // As long as it's under way there's no end to see.
        phone.event(Event::HireSeen("key-1".into()));
        assert_eq!(phone.said, []);
        phone.ends(change, outcome.clone());
        assert_eq!(sends(&phone.wait(DAY)), [], "{outcome:?}");
        phone.event(Event::HireSeen("key-1".into()));
        let deletes = phone.said.contains(&Action::DeleteHire("key-1".into()));
        assert_eq!(deletes, goes, "{outcome:?}");
        phone.event(Event::HireAgain("key-1".into()));
        assert_eq!(sends(&phone.said).len(), usize::from(!goes), "{outcome:?}");
    }
}

/// The first answer was lost, and then the computer lets nobody in. The key is the only way to find out what became of the first.
#[test]
fn a_line_stays_as_long_as_somebody_may_have_been_hired() {
    let (mut phone, change, _) = on_its_way();
    phone.ends(change, LOST);
    phone.wait(5 * SECOND);
    let (change, ..) = phone.sent();
    phone.ends(change, refused("caller_not_admitted"));
    phone.event(Event::HireSeen("key-1".into()));
    assert_eq!(phone.said, []);
    phone.event(Event::HireAgain("key-1".into()));
    assert_eq!(sends(&phone.said).len(), 1);
}

#[test]
fn a_refusal_that_the_computer_keeps_isnt_asked_for_again() {
    let (mut phone, change, _) = on_its_way();
    phone.ends(change, ran(REFUSED));
    phone.event(Event::HireAgain("key-1".into()));
    assert_eq!(phone.said, []);
}

/// The app ends right after the press, and the next start finds the line.
#[test]
fn after_a_start_the_same_bytes_go_out_once_more() {
    let (.., line) = on_its_way();
    let mut later = phone(vec![line]);
    let (change, call, _) = later.sent();
    assert_eq!(call.params, PARAMS);
    let Some(Action::Hire { facts, now, .. }) =
        (later.said.iter()).find(|action| matches!(action, Action::Hire { .. }))
    else {
        panic!("{:?}", later.said);
    };
    assert_eq!(
        (&*facts.name, &now.standing),
        ("Kestrel", &Standing::MayHaveHired)
    );
    later.ends(change, ran(STARTED));
    assert_eq!(
        rests(&later),
        Heard::Started {
            fonso: Some("agent_7".into())
        }
    );
}

#[test]
fn a_fonso_that_was_named_is_remembered() {
    let (mut phone, change, _) = on_its_way();
    phone.ends(change, ran(STOPPED));
    let Some(Action::KeepHire(line)) =
        (phone.said.iter()).find(|action| matches!(action, Action::KeepHire(_)))
    else {
        panic!("{:?}", phone.said);
    };
    let mut later = self::phone(vec![line.clone()]);
    let (change, ..) = later.sent();
    // A refusal can't unsay it.
    later.ends(change, ran(REFUSED));
    assert_eq!(state(&later).standing, Standing::Exists("agent_7".into()));
}

#[test]
fn a_line_from_long_ago_hires_nobody() {
    let (.., line) = on_its_way();
    let after = |days: Millis| {
        let mut phone = Phone::connected();
        phone.now = days * DAY;
        phone.event(Event::InFront(true));
        phone.event(Event::HiresFound(vec![line.clone()]));
        phone
    };
    assert_eq!(sends(&after(6).said).len(), 1);
    let late = after(7);
    assert_eq!(late.said, [Action::DeleteHire("key-1".into())]);
    let mut broken = line.clone();
    broken.content = "?".into();
    assert_eq!(
        phone(vec![broken]).said,
        [Action::DeleteHire("key-1".into())]
    );
}

#[test]
fn a_new_hire_takes_the_line_of_the_old_one_in_the_same_write() {
    let (mut phone, change, _) = on_its_way();
    phone.ends(change, refused("internal_error"));
    let next = Hire {
        instead_of: Some("key-1".into()),
        ..hire("key-2")
    };
    press(&mut phone, next);
    let [
        Action::StoreHire {
            line, instead_of, ..
        },
    ] = &phone.said[..]
    else {
        panic!("{:?}", phone.said);
    };
    assert_eq!(
        (&*line.key, instead_of.as_deref()),
        ("key-2", Some("key-1"))
    );
    phone.event(Event::HireStored(PRESS));
    assert_eq!(phone.sent().1.params, PARAMS.replace("key-1", "key-2"));
    phone.event(Event::HireAgain("key-1".into()));
    assert_eq!(phone.said, []);
}

#[test]
fn the_same_press_twice_is_one_hire() {
    let mut phone = phone(Vec::new());
    press(&mut phone, hire("key-1"));
    press(&mut phone, hire("key-1"));
    assert_eq!(phone.said, [], "its reply comes");
    phone.event(Event::HireStored(PRESS));
    assert_eq!(sends(&phone.said).len(), 1);
    press(&mut phone, hire("key-1"));
    assert_eq!(phone.replied(), End::Done(Done::Kept));
    assert_eq!(sends(&phone.said), []);
}

/// The core has ended, and the screens have stayed. They give the press to the new one.
#[test]
fn a_press_from_before_the_start_goes_by_its_line() {
    let again = |lines: Vec<HireLine>| {
        let mut phone = Phone::connected();
        phone.event(Event::Hire {
            id: PRESS,
            again: true,
            hire: hire("key-1"),
        });
        assert_eq!(phone.said, [], "nobody knows yet whether there's a line");
        phone.event(Event::HiresFound(lines));
        phone
    };
    assert_eq!(again(Vec::new()).replied(), End::NotSent);
    let (.., line) = on_its_way();
    let phone = again(vec![line]);
    assert_eq!(phone.replied(), End::Done(Done::Kept));
    // The app never said that it's in front.
    assert_eq!(sends(&phone.said), []);
}

#[test]
fn a_press_waits_for_the_lines_and_not_for_ever() {
    let mut phone = Phone::connected();
    press(&mut phone, hire("key-1"));
    assert_eq!(phone.said, []);
    phone.wait(30 * SECOND);
    assert_eq!(phone.replied(), End::NotSent);
}

#[test]
fn a_computer_that_isnt_paired_any_more_hires_nobody() {
    let (mut phone, _, line) = on_its_way();
    phone.event(Event::Unpaired(MAC));
    assert_eq!(phone.said, [Action::DeleteHire("key-1".into())]);
    // It's unpaired before the lines are known.
    let mut later = Phone::connected();
    later.event(Event::InFront(true));
    later.event(Event::Unpaired(MAC));
    later.event(Event::SessionUp(ComputerId(2)));
    later.event(Event::HiresFound(vec![line]));
    assert_eq!(later.said, [Action::DeleteHire("key-1".into())]);
}

#[test]
fn the_persons_words_stand_in_no_debug() {
    let (phone, _, line) = on_its_way();
    let mut hire = hire("key-1");
    hire.params = PARAMS.into();
    for text in [
        format!("{:?}", phone.changes),
        format!("{:?}", phone.said),
        format!("{line:?}"),
        format!("{hire:?}"),
    ] {
        assert!(!text.contains("signs"), "{text}");
    }
}
