//! A tap on "A confirmation is waiting".

use phone_approval::Millis;
use phone_verify::{Event, Said, Stage, Touch};

use crate::support::{LASTS, Phone, REAL, SECOND, any, attic, id, plain, reference, studio};

const END: Millis = REAL + LASTS;

fn tapped(computer: String, id: &str) -> Event {
    Event::AlertTapped {
        computer,
        reference: reference(id),
        expires_at_ms: END,
    }
}

#[test]
fn the_tapped_one_is_the_next_but_never_over_an_open_sheet() {
    let mut phone = Phone::ready();
    for number in 1..=3 {
        phone.hears(
            &studio(),
            &any(&studio(), &id(number), &format!("Delete key {number}")),
        );
    }
    let first = phone.sheet();
    phone.does(tapped(studio(), &id(3)));
    assert_eq!(phone.sheet(), first, "an open sheet stays");
    phone.take();
    let open = |phone: &mut Phone| {
        phone.touches(Touch::Decline);
        let (sending, params) = phone.sent_once();
        phone.is_answered(sending, crate::support::taken());
        params["request_id"].as_str().unwrap().to_owned()
    };
    let order = [open(&mut phone), open(&mut phone), open(&mut phone)];
    assert_eq!(order, [id(1), id(3), id(2)]);
}

#[test]
fn a_tap_waits_for_the_request() {
    let mut phone = Phone::new();
    phone.does(tapped(studio(), &id(2)));
    phone.passes(SECOND);
    phone.does(Event::Locked(true));
    phone.connects(&studio(), &[]);
    phone.hears(&studio(), &any(&studio(), &id(1), "Delete one"));
    // The same reference with another end, or from another computer, is another request.
    let mut other = any(&studio(), &id(3), "Delete three");
    other["request_ref"] = reference(&id(2)).into();
    other["expires_at_ms"] = (END + 1).into();
    phone.hears(&studio(), &other);
    phone.hears(&studio(), &any(&studio(), &id(2), "Delete two"));
    phone.does(Event::Locked(false));
    phone.touches(Touch::Decline);
    assert_eq!(phone.sent_once().1["request_id"], id(2));
    assert!(phone.said().is_empty());
}

#[test]
fn a_tap_that_leads_to_nothing_is_looked_at_once() {
    for (state, said) in [
        (Some("ended"), Some(Said::AlertIsOver)),
        (Some("unknown"), Some(Said::AlertNotChecked)),
        (Some("something new"), Some(Said::AlertNotChecked)),
        (Some("open"), None),
        (None, Some(Said::AlertNotChecked)),
    ] {
        // The watch has been open for a while, so only the tap counts.
        let mut phone = Phone::ready();
        phone.passes(60 * SECOND);
        phone.does(tapped(studio(), &id(1)));
        phone.passes(2 * SECOND - 1);
        assert!(phone.asked().is_empty());
        phone.passes(1);
        let questions = phone.asked();
        let [(question, call)] = questions.as_slice() else {
            panic!("one question")
        };
        assert_eq!(call.computer, studio());
        match state {
            Some(state) => phone.is_told(*question, state),
            None => phone.passes(10 * SECOND),
        }
        assert_eq!(phone.said(), Vec::from_iter(said));
        phone.passes(100 * SECOND);
        assert!(phone.take().is_empty(), "it's asked once");
        // As long as it's open, it goes on waiting.
        if state == Some("open") {
            phone.does(Event::Locked(true));
            phone.hears(&studio(), &any(&studio(), &id(2), "Delete two"));
            phone.hears(&studio(), &any(&studio(), &id(1), "Delete one"));
            phone.does(Event::Locked(false));
            phone.touches(Touch::Decline);
            assert_eq!(phone.sent_once().1["request_id"], id(1));
        }
    }
}

#[test]
fn without_a_watch_it_is_looked_at_after_ten_seconds() {
    let mut phone = Phone::new();
    phone.does(tapped(studio(), &id(1)));
    phone.passes(10 * SECOND - 1);
    assert!(phone.asked().is_empty());
    phone.passes(1);
    assert_eq!(phone.asked().len(), 1);

    // A watch that opens just before that gets its two seconds.
    let mut phone = Phone::new();
    phone.does(tapped(studio(), &id(1)));
    phone.passes(9 * SECOND);
    phone.connects(&studio(), &[]);
    phone.passes(2 * SECOND - 1);
    assert!(phone.asked().is_empty());
    phone.passes(1);
    assert_eq!(phone.asked().len(), 1);
}

#[test]
fn the_end_of_the_alert_takes_the_mark_away() {
    let ended = |computer| Event::AlertEnded {
        computer,
        reference: reference(&id(2)),
    };
    let mut phone = Phone::ready();
    phone.does(tapped(studio(), &id(2)));
    phone.does(ended(attic()));
    phone.does(ended(studio()));
    phone.passes(60 * SECOND);
    assert!(phone.take().is_empty());

    phone.does(Event::Locked(true));
    phone.hears(&studio(), &any(&studio(), &id(1), "Delete one"));
    phone.hears(&studio(), &any(&studio(), &id(2), "Delete two"));
    phone.does(tapped(studio(), &id(2)));
    phone.does(ended(studio()));
    phone.does(Event::Locked(false));
    phone.touches(Touch::Decline);
    assert_eq!(phone.sent_once().1["request_id"], id(1));
}

#[test]
fn a_tap_brings_a_closed_request_back() {
    let notice = any(&studio(), &id(1), "Delete a key");
    let mut phone = Phone::ready();
    phone.hears(&studio(), &notice);
    let old = phone.sheet();
    phone.touches(Touch::Back);
    assert_eq!(phone.kept.len(), 1);
    let kept = phone.kept.clone();
    phone.does(tapped(studio(), &id(1)));
    let sheet = phone.sheet();
    assert_ne!(sheet.id, old.id);
    assert_eq!(sheet.asks, old.asks);
    assert!(phone.kept.is_empty(), "the stored mark goes, too");

    // After a new start the watch brings it, the stored mark hides it, and the tap shows it. In either order.
    for is_tapped_first in [false, true] {
        let mut phone = Phone::starts(kept.clone(), phone.now);
        if is_tapped_first {
            phone.does(tapped(studio(), &id(1)));
        }
        phone.connects(&studio(), &[]);
        phone.hears(&studio(), &notice);
        if !is_tapped_first {
            assert!(phone.verify.sheet().is_none());
            phone.does(tapped(studio(), &id(1)));
        }
        assert_eq!(phone.sheet().stage, Stage::Open);
        assert!(phone.kept.is_empty());
    }
}

#[test]
fn a_yes_goes_on_when_its_closed_sheet_comes_back() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &any(&studio(), &id(1), "Delete a key"));
    phone.approves();
    let (sending, call) = phone.sent().remove(0);
    phone.is_answered(sending, phone_verify::AnswerEnd::NotKnown);
    phone.touches(Touch::Close);
    phone.passes(30 * SECOND);
    assert!(phone.sent().is_empty());
    phone.does(tapped(studio(), &id(1)));
    assert_eq!(phone.sent().remove(0).1, call);
    assert_eq!(phone.sheet().decline, phone_verify::Decline::Not);
}

#[test]
fn a_request_for_this_phone_only_has_no_alert() {
    let mut phone = Phone::ready();
    phone.hears(&studio(), &plain(&studio(), &id(1), "Turn on Sleep"));
    phone.touches(Touch::Back);
    phone.does(Event::InFront(false));
    phone.does(tapped(studio(), &id(1)));
    phone.does(Event::InFront(true));
    phone.passes(10 * SECOND);
    assert_eq!(phone.asked().len(), 1);
}
