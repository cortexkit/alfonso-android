//! Signed records on their way to a computer.

use phone_changes::{
    Action, Call, Event, Found, Millis, Outcome, Records, RecordsLine, RecordsState, StorageTrouble,
};

use crate::support::{DAY, DID_NOT_RUN, HOUR, LOST, MAC, MINUTE, Phone, REAL, ran, refused, sends};

const TAKEN: &str = r#"{"result":{"records":[{"id":"a","record_digest":"d","state":"queued"},{"id":"b","record_digest":"e","state":"published","stays_b64url":"x"}]}}"#;

fn records(until: Millis) -> Records {
    Records {
        computer: MAC,
        ids: vec!["a".into(), "b".into()],
        params: r#"{"containers_b64url":["1","2"]}"#.into(),
        about: "two rows".into(),
        until: REAL + until,
    }
}

fn line(said: &[Action]) -> RecordsLine {
    let mut lines = said.iter().filter_map(|action| match action {
        Action::StoreRecords(line) => Some(line.clone()),
        _ => None,
    });
    lines.next().expect("a line")
}

fn states(said: &[Action]) -> Vec<RecordsState> {
    let states = said.iter().filter_map(|action| match action {
        Action::Records { about, state, .. } => {
            assert_eq!(about, "two rows");
            Some(state.clone())
        }
        _ => None,
    });
    states.collect()
}

fn is_deleted(said: &[Action]) -> bool {
    said.contains(&Action::DeleteRecords(MAC, "a b".into()))
}

/// The person has signed, and the line is there.
fn published(phone: &mut Phone, until: Millis) -> RecordsLine {
    let line = line(phone.event(Event::Publish(records(until))));
    assert_eq!(
        sends(&phone.said),
        [],
        "nothing leaves before its line is there"
    );
    phone.event(Event::RecordsStored(MAC, line.key.clone()));
    assert_eq!(states(&phone.said), [RecordsState::UnderWay]);
    line
}

fn call() -> Call {
    Call {
        service: "reserved:cingulate",
        operation: "fleet.record_publish",
        params: records(0).params,
    }
}

#[test]
fn the_records_go_when_they_are_written_down_and_their_line_goes_with_the_answer() {
    let mut phone = Phone::connected();
    published(&mut phone, DAY);
    let (change, sent, _) = phone.sent();
    assert_eq!(
        (sent.operation, sent.params),
        (call().operation, call().params)
    );
    assert_eq!(phone.changes.publishes_to().collect::<Vec<_>>(), [MAC]);
    phone.ends(change, ran(TAKEN));
    assert_eq!(states(&phone.said), [RecordsState::Taken]);
    assert!(is_deleted(&phone.said));
    assert_eq!(phone.changes.publishes_to().count(), 0);
    assert_eq!(phone.changes.wake_at(), None);
}

#[test]
fn what_cannot_be_written_down_never_leaves() {
    let mut phone = Phone::connected();
    let line = line(phone.event(Event::Publish(records(DAY))));
    phone.event(Event::RecordsNotStored(MAC, line.key, StorageTrouble::Full));
    assert_eq!(states(&phone.said), [RecordsState::NotSent]);
    assert_eq!(sends(&phone.wait(DAY)), []);

    // The storage says nothing at all. The line can still come, and is deleted after that.
    phone.event(Event::Publish(records(3 * DAY)));
    let said = phone.wait(2 * MINUTE);
    assert_eq!(states(&said), [RecordsState::MaybeSent]);
    assert!(is_deleted(&said) && sends(&said).is_empty());
}

#[test]
fn after_a_lost_answer_the_same_bytes_go_until_there_is_one() {
    let mut phone = Phone::connected();
    published(&mut phone, DAY);
    let (mut change, first, _) = phone.sent();
    for end in [
        LOST,
        DID_NOT_RUN,
        Outcome::LeftOut,
        refused("module_timeout"),
        refused("consent_unavailable"),
    ] {
        let said = states(phone.ends(change, end.clone()));
        let is_the_first = end == LOST;
        assert_eq!(
            said,
            if is_the_first {
                vec![RecordsState::Unsure]
            } else {
                vec![]
            }
        );
        let sent = sends(&phone.wait(5 * MINUTE));
        let [(next, call, _)] = &sent[..] else {
            panic!("once more: {sent:?}");
        };
        assert_eq!(
            (call.operation, &call.params),
            (first.operation, &first.params)
        );
        change = *next;
    }
    phone.ends(change, ran(TAKEN));
    assert_eq!(states(&phone.said), [RecordsState::Taken]);
}

#[test]
fn a_start_of_the_app_sends_the_same_bytes() {
    let mut phone = Phone::connected();
    let line = published(&mut phone, DAY);
    let (_, first, _) = phone.sent();
    assert!(!format!("{line:?} {:?}", records(0)).contains("containers"));

    let (mut phone, _) = Phone::found_after(Found::default(), HOUR, 0);
    phone.event(Event::RecordsFound(vec![line.clone()]));
    assert_eq!(states(&phone.said), [RecordsState::Unsure]);
    phone.event(Event::SessionUp(MAC));
    let (change, second, _) = phone.sent();
    assert_eq!(first, second);
    phone.ends(change, ran(TAKEN));
    assert_eq!(states(&phone.said), [RecordsState::Taken]);

    // Too late for every computer, also when somebody has set the clock back.
    for clock in [0, -DAY] {
        let (mut phone, _) =
            Phone::found_after(Found::default(), if clock == 0 { DAY } else { HOUR }, clock);
        phone.event(Event::SessionUp(MAC));
        phone.event(Event::RecordsFound(vec![line.clone()]));
        if clock == 0 {
            assert_eq!(
                states(&phone.said),
                [RecordsState::Unsure, RecordsState::MaybeSent]
            );
            assert!(is_deleted(&phone.said) && sends(&phone.said).is_empty());
        } else {
            phone.event(Event::SessionDown(MAC));
            assert_eq!(
                states(&phone.wait(DAY)).last(),
                Some(&RecordsState::MaybeSent)
            );
        }
    }

    let (mut phone, _) = Phone::found(Found::default());
    let broken = RecordsLine {
        content: String::new(),
        ..line
    };
    phone.event(Event::RecordsFound(vec![broken]));
    assert_eq!(phone.said, [Action::DeleteRecords(MAC, "a b".into())]);
}

#[test]
fn a_refusal_is_the_end_and_after_a_doubt_only_one_about_the_records() {
    let refusals = [
        ("elicitation_request_conflict", true),
        ("elicitation_invalid_request", true),
        ("permissions_operator_required", false),
    ];
    for (code, settles) in refusals {
        let in_the_body = format!(r#"{{"error":{{"code":"{code}","message":"private"}}}}"#);
        for refusal in [refused(code), ran(&in_the_body)] {
            let end = RecordsState::Refused(code.into());
            let mut phone = Phone::connected();
            published(&mut phone, DAY);
            let (change, ..) = phone.sent();
            assert_eq!(
                states(phone.ends(change, refusal.clone())),
                std::slice::from_ref(&end)
            );

            let mut phone = Phone::connected();
            published(&mut phone, DAY);
            let (change, ..) = phone.sent();
            phone.ends(change, LOST);
            let again = sends(&phone.wait(MINUTE))[0].0;
            let end = if settles {
                end
            } else {
                RecordsState::MaybeSent
            };
            assert_eq!(states(phone.ends(again, refusal)), [end], "{code}");
        }
    }
}

/// It may have them. But it would say the same again, so nobody asks for ever.
#[test]
fn an_answer_that_does_not_name_the_records_leaves_a_doubt() {
    for body in [
        "{}",
        "[]",
        r#"{"records":[]}"#,
        r#"{"records":[{"id":"a"}]}"#,
        r#"{"records":[{"id":"a"},{"id":"c"}]}"#,
    ] {
        let mut phone = Phone::connected();
        published(&mut phone, DAY);
        let (change, ..) = phone.sent();
        assert_eq!(
            states(phone.ends(change, ran(body))),
            [RecordsState::MaybeSent],
            "{body}"
        );
        assert_eq!(sends(&phone.wait(DAY)), []);
    }
}

#[test]
fn without_a_session_they_wait_as_long_as_somebody_would_take_them() {
    let mut phone = Phone::new();
    published(&mut phone, DAY);
    assert_eq!(states(&phone.wait(DAY - 1)), []);
    assert_eq!(states(&phone.wait(1)), [RecordsState::NotSent]);

    // The end of a send counts, also when it comes after that.
    let mut phone = Phone::connected();
    published(&mut phone, 10_000);
    let (change, ..) = phone.sent();
    assert_eq!(states(&phone.wait(15_000)), []);
    phone.ends(change, ran(TAKEN));
    assert_eq!(states(&phone.said), [RecordsState::Taken]);
}

#[test]
fn the_same_records_do_not_go_twice_beside_each_other() {
    let mut phone = Phone::connected();
    published(&mut phone, DAY);
    let (change, ..) = phone.sent();
    phone.event(Event::Publish(records(DAY)));
    assert_eq!(states(&phone.said), [RecordsState::UnderWay]);
    assert_eq!(phone.said.len(), 1);
    phone.ends(change, ran(TAKEN));
    assert_eq!(states(&phone.said), [RecordsState::Taken]);
}

#[test]
fn an_unpaired_computer_gets_nothing_any_more() {
    let mut phone = Phone::connected();
    published(&mut phone, DAY);
    phone.event(Event::Unpaired(MAC));
    assert_eq!(states(&phone.said), [RecordsState::MaybeSent]);
    let mut phone = Phone::new();
    published(&mut phone, DAY);
    phone.event(Event::Unpaired(MAC));
    assert_eq!(states(&phone.said), [RecordsState::NotSent]);
    assert!(is_deleted(&phone.said));
}
