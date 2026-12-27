//! An app that is ended in the middle, and what the store needs for that.

use phone_recovery::{Action, End, Event, Kept, Line, PasskeyEnd, SendEnd, Stage, Touch, Which};

use crate::support::{MINUTE, Passkey, Phone, SECOND, asked, sent, studio, withdrawn};

fn goes_on(phone: &mut Phone) {
    let unfinished = phone.making.unfinished();
    assert_eq!(unfinished.len(), 1);
    let its = unfinished[0].clone();
    phone.does(Event::GoOn {
        computer: its.computer,
        card: its.card,
    });
}

#[test]
fn a_request_goes_on_with_the_same_bytes_and_no_second_approval() {
    let passkey = Passkey::new(1);
    let (mut phone, mut vault, card, _, call) = sent(&passkey);
    let reply = vault.seals(&call.params, phone.now.real);
    phone.restarts(3 * SECOND);
    let (id, again) = phone.sent_once();
    assert_eq!(again, call);
    // The vault has taken the card back meanwhile. That ends nothing.
    phone.opens(&studio(), &withdrawn(&card));
    assert_eq!(phone.stage(), Stage::Sealing);
    phone.is_answered(id, &reply);
    assert_eq!(
        phone.stage(),
        Stage::NeedsPasskey,
        "this phone hasn't opened it yet"
    );
    assert!(phone.making.unfinished()[0].has_file);

    // Ended once more. The file is in the store by now, and nothing has to be sent.
    phone.restarts(3 * SECOND);
    assert!(phone.sent().is_empty());
    goes_on(&mut phone);
    phone.touches(Touch::Save);
    assert!(phone.take().is_empty());
    phone.touches(Touch::TryAgain);
    let ask = phone.asked_for();
    let credential = passkey.id.clone();
    assert_eq!(
        ask.which,
        Which::This {
            credential,
            only_here: true
        }
    );
    phone.answers(ask.id, PasskeyEnd::Cancelled);
    assert_eq!(phone.stage(), Stage::NeedsPasskey);
    phone.touches(Touch::TryAgain);
    let ask = phone.asked_for();
    phone.answers(ask.id, PasskeyEnd::NoneThere);
    assert_eq!(phone.page().line, Some(Line::PasskeyFailed));
    phone.touches(Touch::TryAgain);
    let ask = phone.asked_for();
    phone.answers(ask.id, passkey.gives(&ask.input));
    assert!(matches!(phone.stage(), Stage::Unsaved { .. }));

    // Opened once is enough for the next start.
    phone.restarts(3 * SECOND);
    goes_on(&mut phone);
    assert!(phone.take().is_empty());
    phone.saves();
    phone.restarts(3 * SECOND);
    assert!(phone.making.unfinished().is_empty());
    phone.opens(&studio(), &card);
    assert_eq!(phone.stage(), Stage::Over(End::WasApproved));
}

/// Whoever waits at the page gets the question at once.
#[test]
fn the_passkey_is_asked_when_the_file_comes_and_somebody_waits() {
    let passkey = Passkey::new(1);
    let (mut phone, mut vault, _, _, call) = sent(&passkey);
    let reply = vault.seals(&call.params, phone.now.real);
    phone.restarts(SECOND);
    let (mut id, _) = phone.sent_once();
    goes_on(&mut phone);
    for _ in 0..4 {
        phone.does(Event::Sent(id, SendEnd::NotKnown));
        phone.passes(8 * SECOND);
        id = phone.sent_once().0;
    }
    phone.does(Event::Sent(id, SendEnd::NotKnown));
    phone.touches(Touch::TryAgain);
    let (id, _) = phone.sent_once();
    phone.is_answered(id, &reply);
    let ask = phone.asked_for();
    phone.answers(ask.id, passkey.gives(&ask.input));
    assert!(matches!(phone.stage(), Stage::Unsaved { .. }));
}

/// With a line that can't be read any more, nobody can go on. But that something was signed is still known.
#[test]
fn a_line_that_cant_be_read_still_forbids_a_second_approval() {
    for content in ["", "{}", "no JSON"] {
        let (mut phone, _, card, ..) = sent(&Passkey::new(1));
        for kept in phone.store.values_mut() {
            kept.content = content.to_owned();
        }
        phone.restarts(SECOND);
        phone.opens(&studio(), &card);
        let page = phone.page();
        assert_eq!(page.stage, Stage::Over(End::WasApproved));
        assert!(page.may_exist && !page.passkey_is_left && !page.declines);
        phone.touches(Touch::Make);
        assert!(phone.take().is_empty());
    }
}

/// The time of day jumps ahead by a year, and back by one. A card that was approved is still remembered for as long as it
/// could be answered.
#[test]
fn a_clock_that_jumps_brings_no_second_approval() {
    const YEAR: i64 = 365 * 24 * 60 * MINUTE;
    for jump in [YEAR, -YEAR] {
        let (mut phone, _, card, ..) = sent(&Passkey::new(1));
        let right = phone.now.real;
        phone.now.real += jump;
        let store = std::mem::take(&mut phone.store);
        phone = Phone::starts(store, phone.now);
        phone.does(Event::Tick);
        // The computer has the right time.
        let clock = Some(right - phone.now.steady);
        let signs = crate::support::signs(&phone.key, clock);
        phone.does(Event::Signs(studio(), signs));
        phone.opens(&studio(), &card);
        phone.passes(5 * MINUTE);
        phone.touches(Touch::Make);
        let actions = phone.take();
        let asks = |action: &Action| matches!(action, Action::AskPasskey(_) | Action::Sign(_));
        assert!(!actions.iter().any(asks), "{actions:?}");
        assert_eq!(phone.store.len(), 1);
    }
}

#[test]
fn before_the_approval_nothing_is_stored() {
    let (mut phone, _, card) = asked();
    phone.makes(&Passkey::new(1));
    phone.is_to_sign();
    assert!(phone.store.is_empty());
    phone.restarts(SECOND);
    phone.opens(&studio(), &card);
    assert_eq!(phone.stage(), Stage::Asked);
}

#[test]
fn an_unsaved_file_is_kept_for_a_day() {
    let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    phone.restarts(23 * 60 * MINUTE);
    assert_eq!(phone.making.unfinished().len(), 1);
    phone.passes(60 * MINUTE);
    assert!(phone.making.unfinished().is_empty());
    let has_file = |kept: &Kept| kept.content.contains("bytes_b64url");
    assert!(!phone.store.values().any(has_file));
    phone.passes(20 * MINUTE);
    assert!(phone.store.is_empty());
}

/// Somebody puts a wrong date right, or makes a right one wrong, while the app is closed. A file that nobody has saved can't be made
/// again without another approval, so it's as old as it really is.
#[test]
fn a_date_that_is_set_deletes_no_unsaved_file() {
    const YEAR: i64 = 365 * 24 * 60 * MINUTE;
    for jump in [YEAR, -YEAR] {
        let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
        phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
        phone.now.real += jump;
        phone.restarts(23 * 60 * MINUTE);
        phone.does(Event::Tick);
        assert_eq!(phone.making.unfinished().len(), 1, "after {jump}");
        phone.passes(60 * MINUTE);
        assert!(phone.making.unfinished().is_empty(), "after {jump}");
    }
}

/// The first line was written, a later one wasn't. It's tried again until it is.
#[test]
fn what_couldnt_be_written_is_written_later() {
    let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
    phone.writes = false;
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    assert!(
        matches!(phone.stage(), Stage::Unsaved { .. }),
        "it's there all the same"
    );
    phone.passes(12 * SECOND);
    phone.writes = true;
    phone.passes(5 * SECOND);
    let kept = phone.store.values().next().expect("a line");
    assert!(kept.content.contains("bytes_b64url"));
}
