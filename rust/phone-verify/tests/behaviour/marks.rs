//! Watches with `marks`: how much time is left stands in every notice, and the computer says when it has sent everything.
//!
//! The recorded samples were taken before their tag. The stories beside them are made up, by the words of the contract.

use phone_approval::{Now, SigningHere};
use phone_verify::{Asks, Event, Said, Scope, Stage};
use serde_json::{Value, json};

use crate::recorded::{facts_in, folder, public};
use crate::support::{Phone, SECOND, any, id, plain, reference, review, signs, studio};

const FEATURES: [&str; 2] = ["presence-review-v1", "presence-marks-v1"];

fn phone_with(key: SigningHere, computer: &str, real: i64) -> Phone {
    let mut phone = Phone::starts(Vec::new(), Now { steady: 0, real });
    phone.session(computer, &FEATURES);
    phone.does(Event::Key(computer.to_owned(), key));
    phone.watches(computer);
    phone
}

#[test]
fn the_recorded_watch() {
    let file = folder("presence-marks-v1");
    let keys = folder("presence-v1");
    let notices = file["watch"]["notices"].as_array().unwrap();
    let computer = facts_in(&notices[0]["notice"])[0].clone();
    let key = signs(
        public(&keys, "approval_public_key_sec1_hex"),
        &facts_in(&notices[0]["notice"]),
    );
    // The phone's clock is wrong by a day, and nobody notices.
    let start = notices[0]["computer_time_ms"].as_i64().unwrap();
    let mut phone = phone_with(key.clone(), &computer, start - 86_400 * SECOND);
    assert_eq!(file["hello_feature"], FEATURES[1]);
    let params: Value =
        serde_json::from_str(&phone.verify.watch(&computer).unwrap().params).unwrap();
    for case in ["watch", "nothing_to_replay"] {
        assert_eq!(params, file[case]["request"]["params"], "{case}");
    }

    let mut seen = Vec::new();
    for sent in notices {
        let at = sent["computer_time_ms"].as_i64().unwrap() - start;
        phone.passes(at - phone.now.steady);
        phone.hears(&computer, &sent["notice"]);
        if let Some(left) = sent["notice"]["remaining_ms"].as_i64() {
            assert_eq!(
                at + left,
                290_000 - 12_345,
                "all of them end at the same moment"
            );
            seen.push(sent["notice"]["request_id"].clone());
        }
    }
    assert_eq!(seen.len(), 4);
    // They are shown one after the other. The last one has ended already.
    for (request, scope) in
        seen.iter()
            .zip([Scope::ThisDevice, Scope::AllDevices, Scope::AllDevices])
    {
        let sheet = phone.sheet();
        assert_eq!(sheet.ends_at, Some(277_655));
        assert_eq!((sheet.scope, sheet.stage), (scope, Stage::Open));
        assert_ne!(sheet.asks, Asks::CannotBeShown);
        phone.hears_the_end(&computer, request.as_str().unwrap(), "answered");
    }
    assert!(phone.verify.sheet().is_none());
    assert_eq!(phone.verify.unreadable(), 0);

    let mut phone = phone_with(key, &computer, start);
    for sent in file["nothing_to_replay"]["notices"].as_array().unwrap() {
        phone.hears(&computer, &sent["notice"]);
    }
    assert_eq!(phone.verify.unreadable(), 0);
    assert!(phone.verify.sheet().is_none());
}

fn with_left(mut notice: Value, left: i64) -> Value {
    notice["remaining_ms"] = left.into();
    notice
}

/// Made up.
#[test]
fn what_isnt_replayed_is_over_at_once() {
    let mut phone = Phone::new();
    phone.connects(&studio(), &FEATURES);
    phone.hears(
        &studio(),
        &with_left(any(&studio(), &id(1), "Delete a key"), 200 * SECOND),
    );
    phone.hears(
        &studio(),
        &with_left(plain(&studio(), &id(2), "Turn on Sleep"), 100 * SECOND),
    );
    assert_eq!(phone.sheet().ends_at, Some(200 * SECOND));
    phone.hears(&studio(), &json!({"replayed": true}));
    assert!(phone.verify.sheet().is_some());
    phone.loses(&studio());
    phone.connects(&studio(), &FEATURES);
    // However slow the line is, silence doesn't count here.
    phone.passes(60 * SECOND);
    assert_eq!(phone.sheet().stage, Stage::Connecting);
    phone.hears(
        &studio(),
        &with_left(plain(&studio(), &id(2), "Turn on Sleep"), 39 * SECOND),
    );
    phone.hears(&studio(), &json!({"replayed": true}));
    assert_eq!(phone.said(), [Said::AnsweredOrNoLongerOpen]);
    assert_eq!(phone.sheet().ends_at, Some(99 * SECOND));
    assert!(phone.asked().is_empty());
}

/// Made up. The contract says that a review that is too large for the session is left out, and that the mark comes all the same.
#[test]
fn a_review_that_isnt_replayed_is_asked_for() {
    for state in ["open", "ended", "unknown"] {
        let mut phone = Phone::new();
        phone.connects(&studio(), &FEATURES);
        phone.hears(
            &studio(),
            &review(&studio(), &id(1), "any", "Change the lamp"),
        );
        let sheet = phone.sheet();
        phone.loses(&studio());
        phone.connects(&studio(), &FEATURES);
        phone.passes(5 * SECOND);
        assert!(
            phone.asked().is_empty(),
            "the replay may still be on its way"
        );
        phone.hears(&studio(), &json!({"replayed": true}));
        let questions = phone.asked();
        let [(question, call)] = questions.as_slice() else {
            panic!("one question")
        };
        assert!(call.params.contains(&reference(&id(1))));
        assert_eq!(phone.sheet().stage, Stage::Connecting);
        phone.is_told(*question, state);
        if state == "open" {
            assert_eq!(
                (phone.sheet().id, phone.sheet().stage),
                (sheet.id, Stage::Open)
            );
            continue;
        }
        assert!(phone.verify.sheet().is_none());
        let expected: &[Said] = if state == "ended" {
            &[Said::AnsweredOrNoLongerOpen]
        } else {
            &[]
        };
        assert_eq!(phone.said(), expected);
    }

    // One for this phone only has no name to ask by. It goes, and comes back with its notice.
    let notice = review(&studio(), &id(1), "device", "Change the lamp");
    let mut phone = Phone::new();
    phone.connects(&studio(), &FEATURES);
    phone.hears(&studio(), &notice);
    phone.watches(&studio());
    phone.hears(&studio(), &json!({"replayed": true}));
    assert!(phone.verify.sheet().is_none());
    assert!(phone.take().is_empty());
    phone.hears(&studio(), &notice);
    assert!(phone.verify.sheet().is_some());
}

/// Made up.
#[test]
fn the_time_left_goes_before_every_clock() {
    let mut phone = Phone::new();
    phone.connects(&studio(), &FEATURES);
    phone.does(Event::Clock(studio(), 5));
    phone.hears(
        &studio(),
        &with_left(plain(&studio(), &id(1), "Turn on Sleep"), 50 * SECOND),
    );
    assert_eq!(phone.sheet().ends_at, Some(50 * SECOND));
    phone.does(Event::Clock(studio(), 6));
    assert_eq!(phone.sheet().ends_at, Some(50 * SECOND));
    // A slow way makes it look longer, so the earlier end stays.
    phone.passes(10 * SECOND);
    phone.watches(&studio());
    phone.hears(
        &studio(),
        &with_left(plain(&studio(), &id(1), "Turn on Sleep"), 45 * SECOND),
    );
    assert_eq!(phone.sheet().ends_at, Some(50 * SECOND));
    // Nothing is open for longer than five minutes.
    phone.hears(
        &studio(),
        &with_left(plain(&studio(), &id(2), "Turn off Sleep"), 900 * SECOND),
    );
    phone.hears_the_end(&studio(), &id(1), "answered");
    assert_eq!(phone.sheet().ends_at, Some(310 * SECOND));
}
