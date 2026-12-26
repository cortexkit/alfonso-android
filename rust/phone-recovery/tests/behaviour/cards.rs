//! What a card can and can't do before anybody has approved anything.

use phone_approval::phone_signed::Clock;
use phone_approval::{NEW_BUTTONS_WAIT, NotHere};
use phone_recovery::{
    Action, End, Event, Line, Make, NoMake, PasskeyEnd, SendEnd, Served, SigningHere, Signs, Stage,
    Touch,
};
use serde_json::{Value, json};

use crate::support::{
    MINUTE, Passkey, Phone, Vault, asked, attic, card_of, request, sent, served, studio, vault_of,
    withdrawn,
};

fn no_make(phone: &Phone) -> NoMake {
    match phone.page().make {
        Make::Not(why) => why,
        other => panic!("it can be made: {other:?}"),
    }
}

/// Otherwise a computer could name another one, bring a key of its own, and get what opens the other one's files.
#[test]
fn a_statement_of_another_vault_can_only_be_declined() {
    let (mut phone, _, card) = asked();
    for vault in [Some(vault_of(&attic())), None] {
        let mut other = card.clone();
        other["elicitationId"] = format!("el_{}", vault.is_some()).into();
        let served = Served {
            vault,
            ..served(&attic(), &other)
        };
        phone.may_sign(&attic());
        phone.does(Event::Open(served));
        let page = phone.page();
        assert_eq!(page.make, Make::Not(NoMake::CannotBeRead));
        assert!(page.facts.is_none() && page.declines);
        phone.take();
        phone.touches(Touch::Make);
        assert!(phone.take().is_empty(), "no passkey is asked for");
        phone.touches(Touch::Decline);
        let (id, call) = phone.sent_once();
        assert_eq!(
            (call.service, call.operation),
            ("cingulate", "consent.answer")
        );
        phone.is_answered(id, &json!({"result": {"ok": true}}));
        assert_eq!(phone.stage(), Stage::Over(End::Declined));
    }
}

#[test]
fn a_card_without_a_readable_statement_can_only_be_declined() {
    let mut phone = Phone::new();
    phone.may_sign(&studio());
    let whole = card_of("el_1", "pending", "AAAA");
    let mut missing = whole.clone();
    missing
        .as_object_mut()
        .unwrap()
        .remove("vaultRecoveryPasskey");
    let mut strange = whole.clone();
    strange["vaultRecoveryPasskey"] = json!([1, 2]);
    for card in [whole, missing, strange] {
        phone.opens(&studio(), &card);
        assert_eq!(no_make(&phone), NoMake::CannotBeRead);
        assert!(phone.page().declines);
    }
    // A card of another kind isn't this crate's.
    let mut other = card_of("el_2", "pending", "AAAA");
    other["kind"] = "consent".into();
    let mut phone = Phone::new();
    phone.opens(&studio(), &other);
    assert!(phone.making.page().is_none());
}

#[test]
fn the_page_says_at_once_why_a_file_cant_be_made() {
    let (mut phone, ..) = asked();
    phone.does(Event::HasPasskeys(false));
    assert_eq!(no_make(&phone), NoMake::NoPasskeys);
    assert!(phone.page().declines);
    phone.does(Event::HasPasskeys(true));
    assert_eq!(phone.page().make, Make::Works);

    let away = Signs {
        here: SigningHere::Not(NotHere::VaultIsAway),
        clock: None,
    };
    phone.does(Event::Signs(studio(), away));
    assert_eq!(no_make(&phone), NoMake::NotHere(NotHere::VaultIsAway));
    phone.may_sign(&studio());

    phone.passes(10 * MINUTE);
    assert_eq!(no_make(&phone), NoMake::Over(Clock::Computer));
    assert_eq!(phone.page().ends_at, None);
    assert!(!phone.page().declines);
}

#[test]
fn a_wrong_clock_of_the_phone_gives_way_to_the_computers() {
    let mut phone = Phone::new();
    let mut vault = Vault::new(&studio(), 1);
    let right = phone.now.real;
    phone.now.real += 60 * MINUTE;
    let card = card_of("el_1", "pending", &vault.asks(&request(1), right));
    phone.does(Event::Signs(
        studio(),
        crate::support::signs(&phone.key, None),
    ));
    phone.opens(&studio(), &card);
    assert_eq!(no_make(&phone), NoMake::Over(Clock::Phone));
    assert!(phone.page().declines, "the computer still asks");
    let clock = Some(right - phone.now.steady);
    phone.does(Event::Signs(
        studio(),
        crate::support::signs(&phone.key, clock),
    ));
    assert_eq!(phone.page().make, Make::Works);
    phone.makes(&Passkey::new(1));
    let envelope: Value = serde_json::from_slice(&phone.is_to_sign().bytes).unwrap();
    assert_eq!(envelope["issued_at_ms"], right + NEW_BUTTONS_WAIT);
}

#[test]
fn nothing_can_be_tapped_right_after_it_has_appeared() {
    let (mut phone, ..) = asked();
    let page = phone.page();
    phone.take();
    phone.does(Event::Tap(page.id, Touch::Make));
    assert!(phone.take().is_empty());
    phone.passes(NEW_BUTTONS_WAIT);
    phone.does(Event::Tap(page.id, Touch::Make));
    assert_eq!(phone.take().len(), 1);
}

#[test]
fn a_withdrawal_ends_everything_before_the_approval() {
    let passkey = Passkey::new(1);
    let (mut phone, _, card) = asked();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.hears(&studio(), &withdrawn(&card));
    assert_eq!(phone.take(), [Action::EndPasskey(look.id)]);
    assert_eq!(phone.stage(), Stage::Over(End::Withdrawn));
    assert!(!phone.page().passkey_is_left);

    let (mut phone, _, card) = asked();
    phone.makes(&passkey);
    let sign = phone.is_to_sign();
    phone.hears(&studio(), &withdrawn(&card));
    assert_eq!(phone.take(), [Action::EndSign(sign.id)]);
    assert_eq!(phone.stage(), Stage::Over(End::Withdrawn));
    // A passkey was made, and there's no file for it.
    assert!(phone.page().passkey_is_left);
    // Nothing revives it.
    phone.hears(&studio(), &card);
    assert_eq!(phone.stage(), Stage::Over(End::Withdrawn));
}

/// The vault takes the card back as soon as it has the request.
#[test]
fn a_withdrawal_after_the_request_has_left_ends_nothing() {
    let (mut phone, mut vault, card, id, call) = sent(&Passkey::new(1));
    let reply = vault.seals(&call.params, phone.now.real);
    phone.hears(&studio(), &withdrawn(&card));
    assert_eq!(phone.stage(), Stage::Sealing);
    phone.is_answered(id, &reply);
    assert!(matches!(phone.stage(), Stage::Unsaved { .. }));
    phone.hears(&studio(), &withdrawn(&card));
    phone.saves();
    assert!(matches!(phone.stage(), Stage::Saved { .. }));
}

#[test]
fn an_answer_of_another_device_is_told() {
    let (mut phone, _, card) = asked();
    let mut answered = card.clone();
    answered["state"] = "answered".into();
    answered["answeredChoiceId"] = "allow".into();
    phone.hears(&studio(), &answered);
    assert_eq!(phone.stage(), Stage::Over(End::AnsweredElsewhere));

    // The other one was faster by a moment: the vault doesn't know this request any more.
    let (mut phone, _, _, id, _) = sent(&Passkey::new(1));
    phone.hears(&studio(), &answered);
    assert_eq!(phone.stage(), Stage::Sealing);
    phone.is_answered(id, &crate::support::refusal("request_unknown"));
    let page = phone.page();
    assert_eq!(page.stage, Stage::Over(End::AnsweredElsewhere));
    assert!(page.passkey_is_left && !page.may_exist);
}

#[test]
fn a_no_that_may_have_arrived_never_becomes_a_yes() {
    let (mut phone, ..) = asked();
    phone.touches(Touch::Decline);
    let (id, _) = phone.sent_once();
    assert_eq!(phone.page().make, Make::Not(NoMake::MayBeDeclined));
    phone.does(Event::Sent(id, SendEnd::NotKnown));
    let page = phone.page();
    assert_eq!(page.line, Some(Line::NotDeclined));
    assert_eq!(page.make, Make::Not(NoMake::MayBeDeclined));
    assert!(page.declines, "but it can be said once more");

    // One that surely hasn't left changes nothing.
    let (mut phone, ..) = asked();
    phone.touches(Touch::Decline);
    let (id, _) = phone.sent_once();
    phone.does(Event::Sent(id, SendEnd::NotSent));
    assert_eq!(phone.page().make, Make::Works);
    // One without an end is a doubt.
    phone.touches(Touch::Decline);
    phone.passes(MINUTE);
    assert_eq!(phone.page().make, Make::Not(NoMake::MayBeDeclined));
}

#[test]
fn another_statement_under_the_same_id_is_another_request() {
    let (mut phone, mut vault, _) = asked();
    let old = phone.page();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    let card = card_of("el_1", "pending", &vault.asks(&request(2), phone.now.real));
    phone.hears(&studio(), &card);
    assert_eq!(phone.take(), [Action::EndPasskey(look.id)]);
    let new = phone.page();
    assert_ne!(
        new.id, old.id,
        "a touch that was meant for the old one does nothing"
    );
    assert_eq!(new.stage, Stage::Asked);
    phone.answers(look.id, PasskeyEnd::NoneThere);
    assert!(phone.take().is_empty());
}

#[test]
fn closing_leaves_the_card_as_it_was() {
    let (mut phone, _, card) = asked();
    phone.take();
    phone.touches(Touch::Close);
    assert!(phone.making.page().is_none());
    assert!(phone.take().is_empty(), "nothing is answered");
    phone.opens(&studio(), &card);
    assert_eq!(phone.page().make, Make::Works);
    // Android's page goes with it.
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.touches(Touch::Close);
    assert_eq!(phone.take(), [Action::EndPasskey(look.id)]);
    assert!(phone.making.page().is_none());
    // After twenty minutes nobody can answer it any more, and nothing of it stays.
    phone.passes(20 * MINUTE);
    assert_eq!(phone.making.wake_at(), None);
}

#[test]
fn an_unpaired_computer_leaves_nothing_but_a_file() {
    let passkey = Passkey::new(1);
    let (mut phone, ..) = asked();
    phone.does(Event::Unpaired(studio()));
    assert!(phone.making.page().is_none());

    let (mut phone, _, _, id, _) = sent(&passkey);
    phone.does(Event::Unpaired(studio()));
    assert!(phone.making.page().is_none() && phone.making.unfinished().is_empty());
    phone.does(Event::Sent(id, SendEnd::NotSent));
    phone.passes(MINUTE);
    assert!(phone.sent().is_empty(), "nothing goes there any more");

    let (mut phone, mut vault, _, id, call) = sent(&passkey);
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    phone.does(Event::Unpaired(studio()));
    phone.saves();
    assert!(matches!(phone.stage(), Stage::Saved { .. }));
}
