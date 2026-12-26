//! From a tap to the computer's word: what is sent, how often, and what every refusal leads to.

use phone_approval::SignEnd;
use phone_verify::{
    Action, AnswerEnd, Approve, Back, Body, Close, Decline, Event, Failure, Said, Stage, Touch,
};

use crate::support::{LASTS, Phone, SECOND, any, id, plain, refused, sign, studio, taken};

fn asked() -> Phone {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    phone
}

#[test]
fn a_lost_answer_is_sent_again_with_the_same_bytes() {
    let mut phone = asked();
    phone.approves();
    let (first, call) = phone.sent().remove(0);
    phone.is_answered(first, AnswerEnd::NotKnown);
    let sheet = phone.sheet();
    assert_eq!(sheet.stage, Stage::Approving);
    assert_eq!(sheet.failure, Some(Failure::NotThroughYet));
    assert_eq!(sheet.decline, Decline::Not, "a yes never becomes a no");
    assert_eq!(sheet.close, Some(Close::AnswerMayHaveArrived));
    phone.passes(3 * SECOND - 1);
    assert!(phone.sent().is_empty());
    phone.passes(1);
    let (second, again) = phone.sent().remove(0);
    assert_ne!(second, first);
    assert_eq!(again, call);
    // A new session asks at once, without waiting for the watch.
    phone.is_answered(second, AnswerEnd::NotKnown);
    phone.loses(&studio());
    phone.passes(20 * SECOND);
    assert!(
        phone.sent().is_empty(),
        "nothing goes out without a session"
    );
    phone.session(&studio(), &[]);
    let (third, again) = phone.sent().remove(0);
    assert_eq!(again, call);
    phone.is_answered(third, taken());
    assert!(phone.verify.sheet().is_none());
    assert!(phone.said().is_empty());
}

#[test]
fn the_end_of_an_earlier_sending_counts_too() {
    let mut phone = asked();
    phone.touches(Touch::Decline);
    let (first, _) = phone.sent_once();
    // No end came within ten seconds, so it's sent once more.
    phone.passes(10 * SECOND);
    let (_, params) = phone.sent_once();
    assert_eq!(params["answer"], "decline");
    phone.is_answered(first, taken());
    assert!(phone.verify.sheet().is_none());
}

#[test]
fn a_decline_that_failed_leaves_a_way_out() {
    for end in [
        AnswerEnd::NotSent,
        AnswerEnd::NotKnown,
        refused("fed_busy", None),
        refused("some_new_code", None),
        refused("fed_presence_bad_statement", None),
        AnswerEnd::Replied(Body(b"nothing that anybody can read".to_vec())),
    ] {
        let mut phone = asked();
        phone.touches(Touch::Decline);
        let (sending, _) = phone.sent_once();
        phone.is_answered(sending, end.clone());
        let sheet = phone.sheet();
        assert!(sheet.failure.is_some(), "{end:?}");
        assert_eq!(sheet.close, Some(Close::WithoutAnswering), "{end:?}");
        assert_eq!(sheet.back, Back::Closes, "{end:?}");
        phone.touches(Touch::Close);
        assert!(phone.verify.sheet().is_none());
        phone.passes(60 * SECOND);
        assert!(
            phone.sent().is_empty(),
            "nothing is sent for a closed request"
        );
    }
}

#[test]
fn an_answer_that_is_slow_gets_a_way_out() {
    let mut phone = asked();
    phone.approves();
    phone.take();
    let sheet = phone.sheet();
    // The gesture works at once, and the button doesn't flash.
    assert_eq!((sheet.close, sheet.back), (None, Back::Closes));
    phone.passes(3 * SECOND);
    assert_eq!(phone.sheet().close, Some(Close::AnswerMayHaveArrived));
}

#[test]
fn refusals_that_end_the_request() {
    for (code, said) in [
        (
            "fed_presence_already_answered",
            Said::AnsweredOrNoLongerOpen,
        ),
        ("fed_presence_unknown", Said::AnsweredOrNoLongerOpen),
        ("fed_presence_expired", Said::Expired),
    ] {
        let mut phone = asked();
        phone.approves();
        let (sending, _) = phone.sent_once();
        phone.is_answered(sending, refused(code, None));
        assert!(phone.verify.sheet().is_none());
        assert_eq!(phone.said(), [said]);
        // A late notice doesn't bring it back.
        phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
        assert!(phone.verify.sheet().is_none());
    }
}

#[test]
fn a_computer_that_is_busy_gets_the_same_answer_again() {
    for code in ["fed_busy", "fed_not_ready", "fed_internal"] {
        let mut phone = asked();
        phone.approves();
        let (sending, call) = phone.sent().remove(0);
        phone.is_answered(sending, refused(code, None));
        assert_eq!(phone.sheet().close, Some(Close::WithoutAnswering));
        phone.passes(3 * SECOND);
        assert_eq!(phone.sent().remove(0).1, call);
    }
}

#[test]
fn a_code_that_nobody_knows_gives_the_buttons_back() {
    let mut phone = asked();
    phone.approves();
    let (sending, _) = phone.sent_once();
    phone.is_answered(sending, refused("some_new_code", None));
    let sheet = phone.sheet();
    assert_eq!(
        sheet.failure,
        Some(Failure::Refused("some_new_code".to_owned()))
    );
    assert_eq!(
        (sheet.approve, sheet.decline),
        (Approve::Works, Decline::Works)
    );

    // Behind a sending that may have arrived, it says nothing about that one.
    let mut phone = asked();
    phone.approves();
    let (sending, call) = phone.sent().remove(0);
    phone.is_answered(sending, AnswerEnd::NotKnown);
    phone.passes(3 * SECOND);
    let (sending, _) = phone.sent().remove(0);
    phone.is_answered(sending, refused("some_new_code", None));
    assert_eq!(phone.sheet().decline, Decline::Not);
    phone.passes(3 * SECOND);
    assert_eq!(phone.sent().remove(0).1, call);
}

#[test]
fn an_unknown_reason_allows_one_more_signature() {
    let mut phone = asked();
    phone.approves();
    let (sending, _) = phone.sent_once();
    let end = refused("fed_presence_bad_statement", Some("weather"));
    phone.is_answered(sending, end.clone());
    assert_eq!(phone.sheet().failure, Some(Failure::BadStatement));
    phone.passes(30 * SECOND);
    assert!(
        phone.sent().is_empty(),
        "the same bytes never go out again by themselves"
    );

    // This key makes the same signature each time, unlike Android's. So it would be the same bytes, and nothing goes out.
    phone.approves();
    assert!(phone.sent().is_empty());
    assert_eq!(phone.sheet().failure, Some(Failure::NothingSent));

    // The other of the two forms that every signature has.
    phone.touches(Touch::Approve);
    let to_sign = phone.is_to_sign();
    let der = sign(&phone.key, &to_sign.bytes);
    let signature = p256::ecdsa::Signature::from_der(&der).unwrap();
    let (r, s) = signature.split_scalars();
    let other = p256::ecdsa::Signature::from_scalars(r, -*s).unwrap();
    let end_of_sign = SignEnd::Signature(other.to_der().as_bytes().to_vec());
    phone.does(Event::Signed(to_sign.id, end_of_sign));
    let (sending, _) = phone.sent_once();
    phone.is_answered(sending, end);
    let sheet = phone.sheet();
    assert_eq!(
        (sheet.approve, sheet.decline),
        (Approve::Not, Decline::Works)
    );
}

#[test]
fn an_answer_is_repeated_until_ten_seconds_after_the_end() {
    let mut phone = asked();
    phone.passes(LASTS - 4 * SECOND);
    phone.approves();
    let mut last = 0;
    for _ in 0..200 {
        for action in phone.take() {
            if let Action::Send { id, until, .. } = action {
                last = phone.now.steady;
                assert_eq!(until, LASTS + 10 * SECOND);
                phone.is_answered(id, AnswerEnd::NotKnown);
            }
        }
        if phone.verify.sheet().is_none() {
            break;
        }
        phone.passes(100);
    }
    assert!(last > LASTS && last < LASTS + 10 * SECOND, "{last}");
    assert_eq!(phone.now.steady, LASTS + 10 * SECOND);
    let mut phone = asked();
    phone.approves();
    let (sending, _) = phone.sent_once();
    phone.is_answered(sending, AnswerEnd::NotKnown);
    phone.loses(&studio());
    phone.take();
    phone.passes(LASTS + 10 * SECOND);
    assert_eq!(phone.said(), [Said::ExpiredWithoutAWord]);
}

#[test]
fn a_signature_that_hasnt_left_is_taken_back_when_the_phone_is_locked() {
    let mut phone = asked();
    phone.approves();
    let (sending, _) = phone.sent_once();
    phone.does(Event::Locked(true));
    phone.is_answered(sending, AnswerEnd::NotSent);
    phone.does(Event::Locked(false));
    phone.passes(10 * SECOND);
    assert!(phone.sent().is_empty());
    let sheet = phone.sheet();
    assert_eq!(sheet.failure, Some(Failure::NotVerified));
    assert_eq!(sheet.decline, Decline::Works);

    // One that has left goes on.
    phone.approves();
    let (sending, call) = phone.sent().remove(0);
    phone.is_answered(sending, AnswerEnd::NotKnown);
    phone.does(Event::Locked(true));
    phone.passes(3 * SECOND);
    assert_eq!(phone.sent().remove(0).1, call);
}

#[test]
fn a_second_tap_while_an_answer_is_out_does_nothing() {
    let mut phone = asked();
    phone.approves();
    phone.take();
    phone.touches(Touch::Approve);
    phone.touches(Touch::Decline);
    assert!(phone.take().is_empty());
    let mut phone = asked();
    phone.touches(Touch::Decline);
    phone.take();
    phone.touches(Touch::Approve);
    phone.touches(Touch::Decline);
    assert!(phone.take().is_empty());
}

#[test]
fn an_answer_on_another_device_closes_the_sheet() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &any(&studio(), &id(1), "Delete a key"));
    phone.approves();
    let (sending, _) = phone.sent_once();
    phone.hears_the_end(&studio(), &id(1), "withdrawn");
    assert_eq!(phone.said(), [Said::NoLongerOpen]);
    phone.is_answered(sending, refused("fed_presence_already_answered", None));
    assert!(phone.said().is_empty(), "nothing is said twice");
}
