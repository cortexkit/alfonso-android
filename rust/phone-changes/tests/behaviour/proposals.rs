//! The answer to a Fonso that proposes to hire or to retire one. It goes the way of every answer, and only its words are others.

use phone_changes::{Answer, AnswerQuestion, Answers, Done, End, Event, Tap};
use serde_json::{Value, json};

use crate::support::{LOST, Phone, ran};

fn recorded(name: &str) -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../phone-hiring/fixtures/hire-app-v1/samples.json"
    );
    let text = std::fs::read_to_string(path).expect(path);
    let cases: Value = serde_json::from_str(&text).expect("it's JSON");
    cases[name].clone()
}

fn says(yes: bool, reply: Option<&str>) -> Tap {
    Tap::Answer(AnswerQuestion {
        question: "ask-hire-declined-with-reply".into(),
        revision: 1,
        answer: Answers::Proposal {
            yes,
            reply: reply.map(Into::into),
        },
        photos: Vec::new(),
        notes: None,
    })
}

#[test]
fn a_no_is_the_recorded_request_and_its_answer_ends_it() {
    let sample = recorded("ask-decline-with-reply");
    let reply = sample["request"]["params"]["reply"].as_str();
    let mut phone = Phone::connected();
    phone.tap(says(false, reply));
    let (change, call, _) = phone.sent();
    assert_eq!(call.operation, sample["request"]["method"]);
    let mut params: Value = serde_json::from_str(&call.params).expect("it's JSON");
    // The recorded request names no version of the question, and this app always does.
    let members = params.as_object_mut().expect("an object");
    assert_eq!(members.remove("expectedRevision"), Some(json!(1)));
    let mut expected = sample["request"]["params"].clone();
    expected["answeredAt"] = params["answeredAt"].clone();
    assert_eq!(params, expected);
    phone.ends(change, ran(&sample["reply"].to_string()));
    assert_eq!(phone.replied(), End::Done(Done::Plain));
}

#[test]
fn a_yes_takes_no_reply_along() {
    let mut phone = Phone::connected();
    phone.tap(says(true, None));
    let params: Value = serde_json::from_str(&phone.sent().1.params).expect("it's JSON");
    assert_eq!(
        (&params["answer"], params.get("reply")),
        (&json!("Approve"), None)
    );
}

/// The answer was lost, and the question says how it was answered.
#[test]
fn after_a_doubt_only_the_same_word_with_the_same_reply_is_ours() {
    let with_a_reply = recorded("ask-decline-with-reply")["reply"]["result"]["request"].clone();
    let without = recorded("ask-decline-without-reply")["reply"]["result"]["request"].clone();
    let reply = Some("Not yet: wait until the workspace head has settled in.");
    for (tap, record, is_ours) in [
        (says(false, reply), &with_a_reply, true),
        (says(false, None), &with_a_reply, false),
        (says(true, None), &with_a_reply, false),
        (says(false, None), &without, true),
        (says(false, reply), &without, false),
    ] {
        let mut phone = Phone::connected();
        phone.tap(tap);
        let (change, ..) = phone.sent();
        phone.ends(change, LOST);
        let (look, ..) = phone.looks();
        let body = json!({ "result": record }).to_string().into_bytes();
        phone.event(Event::Looked(look, Some(Answer::Body(body))));
        let end = phone.replied();
        assert_eq!(end == End::Done(Done::Plain), is_ours, "{end:?}");
        assert!(is_ours || matches!(end, End::Refused(_)));
    }
}
