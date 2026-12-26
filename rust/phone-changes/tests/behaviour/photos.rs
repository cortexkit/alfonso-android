//! The photos of an answer and of a question back: nothing goes without them.

use phone_changes::{
    Action, AnswerQuestion, Answers, Clarify, CommandId, Done, End, Event, NotBrought, Outcome,
    Photo, Tap, Why,
};

use crate::support::{LOST, MAC, MINUTE, Phone, SECOND, answer, ran, refused, sends};

fn photos() -> Vec<Photo> {
    let photo = |number| Photo {
        file: format!("file {number}"),
        name: format!("{number}.jpg"),
    };
    (1..=2).map(photo).collect()
}

fn each() -> [Tap; 2] {
    let answer = Tap::Answer(AnswerQuestion {
        question: "ask-1".into(),
        revision: 1,
        answer: Answers::One("Yes".into()),
        photos: photos(),
        notes: None,
    });
    let back = Tap::Clarify(Clarify {
        question: "ask-1".into(),
        text: "This one?".into(),
        photos: photos(),
    });
    [answer, back]
}

/// A tap whose photos are on their way.
fn bringing(tap: Tap) -> (Phone, CommandId) {
    let mut phone = Phone::connected();
    phone.brings = false;
    let id = phone.tap(tap);
    let bring = Action::Bring {
        id,
        computer: MAC,
        photos: photos(),
    };
    assert_eq!(phone.said, [bring]);
    (phone, id)
}

fn there(ids: [&str; 2]) -> Result<Vec<String>, NotBrought> {
    Ok(ids.map(Into::into).into())
}

fn ends(phone: &mut Phone, outcome: Outcome) {
    let (change, ..) = phone.sent();
    phone.ends(change, outcome);
}

#[test]
fn they_are_brought_first_and_their_ids_go_along_in_the_same_order() {
    for tap in each() {
        let (mut phone, id) = bringing(tap);
        assert!(phone.progress.brings_photos && phone.progress.can_be_taken_back);
        phone.event(Event::Brought(id, there(["a", "b"])));
        let (_, call, _) = phone.sent();
        let attachments = r#""attachments":[{"attachment_id":"a","filename":"1.jpg"},{"attachment_id":"b","filename":"2.jpg"}]"#;
        assert!(call.params.contains(attachments), "{}", call.params);
        assert!(!phone.progress.brings_photos);
    }
}

#[test]
fn the_half_minute_begins_when_they_are_there() {
    for tap in each() {
        let (mut phone, id) = bringing(tap);
        assert_eq!(phone.wait(9 * MINUTE), []);
        phone.event(Event::Brought(id, there(["a", "b"])));
        ends(&mut phone, refused("provider_unavailable"));
        phone.wait(20 * SECOND);
        assert_eq!(phone.reply(), None, "it still tries");
    }
}

#[test]
fn ten_minutes_are_the_most() {
    for tap in each() {
        let (mut phone, _) = bringing(tap);
        assert_eq!(phone.wait(10 * MINUTE - 1), []);
        phone.wait(1);
        let why = Why::Photos(NotBrought::TookTooLong);
        assert_eq!(phone.replied(), End::Refused(why.into()));
    }
}

#[test]
fn without_them_nothing_goes() {
    for why in [NotBrought::NotPossible, NotBrought::Code("quota".into())] {
        for tap in each() {
            let (mut phone, id) = bringing(tap);
            phone.event(Event::Brought(id, Err(why.clone())));
            let end = End::Refused(Why::Photos(why.clone()).into());
            assert_eq!(
                phone.said,
                [Action::Reply(phone_changes::Reply { id, end })]
            );
        }
    }
    let [tap, _] = each();
    let (mut phone, id) = bringing(tap);
    phone.event(Event::Brought(id, Ok(vec!["only one".into()])));
    assert!(sends(&phone.said).is_empty(), "one is missing");
}

#[test]
fn it_can_be_taken_back_while_they_are_on_their_way() {
    for tap in each() {
        let (mut phone, id) = bringing(tap);
        phone.event(Event::TakeBack(id));
        assert_eq!(phone.replied(), End::TakenBack);
        assert_eq!(phone.event(Event::Brought(id, there(["a", "b"]))), []);
    }
}

#[test]
fn uploads_that_the_computer_has_lost_are_made_anew_twice() {
    for code in [
        "attachment_unknown",
        "attachment_expired",
        "attachment_incomplete",
    ] {
        for tap in each() {
            let (mut phone, id) = bringing(tap);
            for ids in [["a", "b"], ["c", "d"], ["e", "f"]] {
                phone.event(Event::Brought(id, there(ids)));
                let (_, call, _) = phone.sent();
                assert!(call.params.contains(ids[0]), "{}", call.params);
                ends(&mut phone, refused(code));
            }
            let End::Refused(refused) = phone.replied() else {
                panic!("that's enough");
            };
            assert_eq!(refused.code(), Some(code));
        }
    }
}

/// The same answer with the same ids does no harm, and with other ids it could count as another one.
#[test]
fn after_a_doubt_the_ids_stay() {
    let [tap, _] = each();
    let (mut phone, id) = bringing(tap);
    phone.event(Event::Brought(id, there(["a", "b"])));
    let (_, first, _) = phone.sent();
    ends(&mut phone, LOST);
    let (look, ..) = phone.looks();
    let open = r#"{"requestID":"ask-1","question":"Now?","askedAt":1}"#;
    phone.event(Event::Looked(look, Some(answer(open))));
    let (_, second, _) = phone.sent();
    assert_eq!(first, second);
    ends(&mut phone, ran(r#"{"ok":true,"alreadyAnswered":true}"#));
    assert_eq!(phone.replied(), End::Done(Done::Plain));
}
