//! From "Make it with your fingerprint" to "Saved".

use phone_approval::{NoCheck, SignEnd};
use phone_recovery::{
    Action, End, Event, Gave, Line, LockingValue, Make, NoMake, PasskeyEnd, SaveEnd, SendEnd,
    Stage, Touch, Which,
};

use crate::support::{
    MINUTE, Passkey, Phone, SECOND, asked, key, output, sent, signature, signs, studio, unb64,
};

#[test]
fn from_the_card_to_the_saved_file() {
    let (mut phone, mut vault, _) = asked();
    let passkey = Passkey::new(1);
    let key_id = vault.key_id();
    phone.take();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    assert_eq!(phone.stage(), Stage::Passkey);
    assert_eq!(look.which, Which::AnyHere);
    phone.answers(look.id, PasskeyEnd::NoneThere);
    let new = phone.asked_for();
    let shown_as = format!("CortexKit recovery {}", &key_id[..8]);
    assert_eq!(new.which, Which::New { shown_as });
    phone.answers(new.id, passkey.gives(&new.input));
    assert_eq!(phone.stage(), Stage::Approval);
    let sign = phone.is_to_sign();
    assert_eq!(sign.facts.key, key_id);
    let made = signature(&phone.key, &sign.bytes);
    phone.does(Event::Signed(sign.id, SignEnd::Signature(made)));

    // It was written down before anything of it left.
    let actions = phone.take();
    assert!(matches!(actions[0], Action::Keep(..)));
    let Action::Send { id, call, until } = &actions[1] else {
        panic!("then it goes out: {actions:?}");
    };
    assert_eq!(
        (call.service, call.operation),
        ("claustrum", "recovery.passkey_seal_phone")
    );
    assert_eq!(*until, phone.now.steady + 20 * SECOND);
    assert_eq!(phone.stage(), Stage::Sealing);
    let reply = vault.seals(&call.params, phone.now.real);
    phone.is_answered(*id, &reply);
    let Stage::Unsaved { name, was_closed } = phone.stage() else {
        panic!("the file is there");
    };
    assert!(!was_closed);
    assert_eq!(name, reply["result"]["file_name"]);

    // The dialog was closed, then the storage was full, then it worked.
    for end in [SaveEnd::Closed, SaveEnd::Failed] {
        phone.take();
        phone.touches(Touch::Save);
        let (save, its_name, _) = phone.is_to_save();
        assert_eq!(its_name, name);
        assert_eq!(phone.stage(), Stage::Saving { name: name.clone() });
        phone.touches(Touch::Close);
        assert!(
            !phone.page().asks_to_leave,
            "Android's dialog is still open"
        );
        phone.does(Event::Saved(save, end));
        let was_closed = true;
        assert_eq!(
            phone.stage(),
            Stage::Unsaved {
                name: name.clone(),
                was_closed
            }
        );
    }
    let (_, file) = phone.saves();
    assert_eq!(phone.stage(), Stage::Saved { name });
    assert!(!phone.page().passkey_is_left);
    // What is saved opens with this passkey, and holds the vault's key.
    let file = cortexkit_recovery_file::PasskeyFile::from_bytes(file.bytes().to_vec()).unwrap();
    let value = output(&passkey.value(file.prf_input()));
    assert_eq!(file.open(&value), Ok(vault.recovery.clone()));
    phone.touches(Touch::Close);
    assert!(phone.making.page().is_none() && phone.making.unfinished().is_empty());
    phone.passes(20 * MINUTE);
    assert!(phone.store.is_empty());
    assert_eq!(phone.making.wake_at(), None);
}

#[test]
fn a_passkey_that_is_there_is_used() {
    let (mut phone, ..) = asked();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.answers(look.id, Passkey::new(1).gives(&look.input));
    phone.is_to_sign();
    assert_eq!(phone.stage(), Stage::Approval);
}

/// Also a value of zeros only: some passkeys give that when they can't lock anything.
#[test]
fn a_new_passkey_without_a_value_is_asked_once_more() {
    let passkey = Passkey::new(1);
    let gave = [
        Gave::Nothing,
        Gave::Value(LockingValue::new(vec![0; 32])),
        Gave::Value(LockingValue::new(vec![1; 31])),
    ];
    for gave in gave {
        let (mut phone, ..) = asked();
        phone.touches(Touch::Make);
        let look = phone.asked_for();
        phone.answers(look.id, PasskeyEnd::NoneThere);
        let new = phone.asked_for();
        let credential = passkey.id.clone();
        phone.answers(new.id, PasskeyEnd::Passkey { credential, gave });
        let once = phone.asked_for();
        let which = Which::This {
            credential: passkey.id.clone(),
            only_here: true,
        };
        assert_eq!((once.which, once.input), (which, new.input));
        phone.answers(once.id, passkey.gives(&once.input));
        phone.is_to_sign();
    }
}

#[test]
fn a_passkey_that_cant_lock_leads_to_another_password_manager() {
    let zeros = || Gave::Value(LockingValue::new(vec![0; 32]));
    let cannot = |gave| PasskeyEnd::Passkey {
        credential: vec![1; 20],
        gave,
    };
    // One that was there already.
    for gave in [Gave::Nothing, Gave::CannotLock, zeros()] {
        let (mut phone, ..) = asked();
        phone.touches(Touch::Make);
        let look = phone.asked_for();
        phone.answers(look.id, cannot(gave));
        assert_eq!(phone.stage(), Stage::CannotLock);
        assert!(!phone.page().passkey_is_left, "none was made");
    }
    // A new one, which says it at once or to the second question.
    for second in [None, Some(Gave::Nothing), Some(zeros())] {
        let (mut phone, _, card) = asked();
        phone.touches(Touch::Make);
        let look = phone.asked_for();
        phone.answers(look.id, PasskeyEnd::NoneThere);
        let new = phone.asked_for();
        match second {
            None => phone.answers(new.id, cannot(Gave::CannotLock)),
            Some(gave) => {
                phone.answers(new.id, cannot(Gave::Nothing));
                let once = phone.asked_for();
                phone.answers(once.id, cannot(gave));
            }
        }
        let page = phone.page();
        assert_eq!(page.stage, Stage::CannotLock);
        assert!(page.passkey_is_left && page.declines);
        // Closing answers nothing. The person can set up another password manager and come back.
        phone.take();
        phone.touches(Touch::Close);
        assert!(phone.making.page().is_none() && phone.take().is_empty());
        phone.opens(&studio(), &card);
        assert_eq!(phone.stage(), Stage::CannotLock);
        phone.touches(Touch::AnotherManager);
        let other = phone.asked_for();
        phone.answers(other.id, PasskeyEnd::Cancelled);
        assert_eq!(phone.stage(), Stage::CannotLock);
        phone.touches(Touch::AnotherManager);
        let other = phone.asked_for();
        assert!(
            matches!(other.which, Which::New { .. }),
            "nobody looks for the old one"
        );
        phone.answers(other.id, Passkey::new(2).gives(&other.input));
        phone.is_to_sign();
    }
}

#[test]
fn cancelling_leaves_the_card_as_it_was() {
    let (mut phone, ..) = asked();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.answers(look.id, PasskeyEnd::Cancelled);
    let page = phone.page();
    assert_eq!(
        (page.stage, page.make, page.line),
        (Stage::Asked, Make::Works, None)
    );
    assert!(
        phone.take().is_empty(),
        "none is made after a cancelled look"
    );

    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.answers(look.id, PasskeyEnd::Failed);
    assert_eq!(phone.page().line, Some(Line::PasskeyFailed));
    assert!(!phone.page().passkey_is_left, "nothing new was asked for");

    // Android has failed with a new one, and nobody knows whether the password manager had made it by then.
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.answers(look.id, PasskeyEnd::NoneThere);
    let new = phone.asked_for();
    phone.answers(new.id, PasskeyEnd::Failed);
    let page = phone.page();
    assert_eq!(page.line, Some(Line::PasskeyFailed));
    assert!(page.passkey_is_left);

    // The approval is cancelled: what the passkey gave is forgotten, and it's found again the next time.
    let passkey = Passkey::new(1);
    phone.makes(&passkey);
    let sign = phone.is_to_sign();
    phone.does(Event::Signed(sign.id, SignEnd::Cancelled));
    let page = phone.page();
    assert_eq!(
        (page.stage, page.line),
        (Stage::Asked, Some(Line::NotApproved))
    );
    assert!(page.passkey_is_left && page.make == Make::Works);
    assert!(
        phone.store.is_empty(),
        "nothing was approved, so nothing is written"
    );
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.answers(look.id, passkey.gives(&look.input));
    phone.approves();
    assert_eq!(phone.sent().len(), 1);

    let (mut phone, ..) = asked();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.answers(look.id, PasskeyEnd::NotOnThisPhone);
    assert_eq!(phone.page().make, Make::Not(NoMake::NoPasskeys));
}

#[test]
fn only_a_right_signature_leaves() {
    let passkey = Passkey::new(1);
    let (mut phone, ..) = asked();
    phone.makes(&passkey);
    let sign = phone.is_to_sign();
    let other = signature(&key(9), &sign.bytes);
    phone.does(Event::Signed(sign.id, SignEnd::Signature(other)));
    assert_eq!(phone.page().line, Some(Line::WrongSignature));
    assert!(phone.take().is_empty() && phone.store.is_empty());

    // The key becomes another one while Android checks the person.
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.answers(look.id, passkey.gives(&look.input));
    let sign = phone.is_to_sign();
    let clock = phone.now.real - phone.now.steady;
    phone.does(Event::Signs(studio(), signs(&key(9), Some(clock))));
    assert_eq!(phone.take(), [Action::EndSign(sign.id)]);
    let late = signature(&phone.key, &sign.bytes);
    phone.does(Event::Signed(sign.id, SignEnd::Signature(late)));
    assert!(phone.take().is_empty());

    let (mut phone, ..) = asked();
    phone.makes(&passkey);
    let sign = phone.is_to_sign();
    phone.does(Event::Signed(sign.id, SignEnd::KeyGone));
    assert_eq!(phone.page().line, Some(Line::NoCheck(NoCheck::KeyGone)));
    assert!(matches!(phone.page().make, Make::Not(NoMake::NotHere(_))));
}

#[test]
fn androids_pages_close_in_time() {
    let (mut phone, ..) = asked();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.passes(10 * MINUTE);
    assert_eq!(phone.take(), [Action::EndPasskey(look.id)]);
    // A passkey that comes after that is still in the password manager.
    let (mut phone, ..) = asked();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.answers(look.id, PasskeyEnd::NoneThere);
    let new = phone.asked_for();
    phone.passes(10 * MINUTE);
    assert!(!phone.page().passkey_is_left);
    phone.answers(new.id, Passkey::new(1).gives(&new.input));
    assert!(phone.page().passkey_is_left);
    assert_eq!(phone.stage(), Stage::Asked);

    // The vault takes no approval that's two minutes old.
    let (mut phone, ..) = asked();
    phone.makes(&Passkey::new(1));
    let sign = phone.is_to_sign();
    phone.passes(100 * SECOND);
    assert_eq!(phone.take(), [Action::EndSign(sign.id)]);
    assert_eq!(phone.page().line, Some(Line::NotApproved));
}

/// "Try again" sends exactly the same bytes, and nobody is asked for anything.
#[test]
fn a_lost_answer_brings_the_same_bytes_again() {
    let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
    let reply = vault.seals(&call.params, phone.now.real);
    let mut out = id;
    for pause in [1, 2, 4, 8] {
        phone.does(Event::Sent(out, SendEnd::NotKnown));
        assert_eq!(phone.stage(), Stage::Sealing);
        phone.passes(pause * SECOND - 1);
        assert!(phone.sent().is_empty());
        phone.passes(1);
        let again = phone.sent_once();
        assert_eq!(again.1, call, "the same bytes");
        out = again.0;
    }
    phone.does(Event::Sent(out, SendEnd::NotKnown));
    let page = phone.page();
    assert_eq!(
        (page.stage, page.line),
        (Stage::Again, Some(Line::NoFileYet(None)))
    );
    assert!(page.may_exist && !page.passkey_is_left);
    phone.passes(5 * MINUTE);
    assert!(phone.sent().is_empty(), "now it's the person's turn");
    phone.touches(Touch::TryAgain);
    let (last, again) = phone.sent_once();
    assert_eq!(again, call);
    phone.is_answered(last, &reply);
    assert!(matches!(phone.stage(), Stage::Unsaved { .. }));
    assert_eq!(vault.made, 1);

    // The first one's answer counts, too, however late it comes.
    let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
    let reply = vault.seals(&call.params, phone.now.real);
    phone.passes(MINUTE);
    assert!(!phone.sent().is_empty(), "without an end it counts as lost");
    phone.is_answered(id, &reply);
    assert!(matches!(phone.stage(), Stage::Unsaved { .. }));
}

#[test]
fn a_new_session_sends_at_once() {
    let (mut phone, _, _, id, call) = sent(&Passkey::new(1));
    phone.does(Event::Sent(id, SendEnd::NotSent));
    for _ in 0..4 {
        phone.passes(8 * SECOND);
        for (id, _) in phone.sent() {
            phone.does(Event::Sent(id, SendEnd::NotSent));
        }
    }
    assert_eq!(phone.stage(), Stage::Again);
    phone.does(Event::Connected(studio()));
    assert_eq!(phone.sent_once().1, call);
}

#[test]
fn it_is_sent_until_ten_minutes_after_the_statement_and_no_longer() {
    let (mut phone, _, _, id, _) = sent(&Passkey::new(1));
    phone.does(Event::Sent(id, SendEnd::NotKnown));
    let ends = 5 * MINUTE + 20 * MINUTE;
    phone.passes(ends - phone.now.steady - MINUTE);
    for (id, _) in phone.sent() {
        phone.does(Event::Sent(id, SendEnd::NotKnown));
    }
    phone.touches(Touch::TryAgain);
    let (id, _) = phone.sent_once();
    phone.does(Event::Sent(id, SendEnd::NotSent));
    // The last one goes shortly before, and its end is still waited for.
    phone.passes(2 * MINUTE);
    let leaves_until = |action: Action| match action {
        Action::Send { until, .. } => Some(until),
        _ => None,
    };
    let sent: Vec<_> = phone.take().into_iter().filter_map(leaves_until).collect();
    assert!(
        !sent.is_empty() && sent.iter().all(|until| *until <= ends),
        "{sent:?}"
    );
    let page = phone.page();
    assert_eq!(page.stage, Stage::Over(End::NoAnswer));
    assert!(page.may_exist && !page.passkey_is_left);
    phone.take();
    phone.does(Event::Connected(studio()));
    phone.touches(Touch::TryAgain);
    assert!(phone.sent().is_empty());
}

/// Every single byte of the file, changed once: such a file is never offered.
#[test]
fn a_changed_file_is_refused_whichever_byte_it_is() {
    let passkey = Passkey::new(1);
    let (_, mut vault, _, _, call) = sent(&passkey);
    let time = crate::support::REAL + 700;
    let right = vault.seals(&call.params, time);
    let bytes = unb64(&right["result"]["file_b64url"]);
    for place in 0..bytes.len() {
        // Each round has a phone of its own, whose vault makes a file of the same size.
        let (mut phone, mut vault, _, id, call) = sent(&passkey);
        let mut reply = vault.seals(&call.params, phone.now.real);
        let mut changed = unb64(&reply["result"]["file_b64url"]);
        assert_eq!(changed.len(), bytes.len());
        changed[place] ^= 1 << (place % 8);
        reply["result"]["file_b64url"] = crate::support::b64(&changed).into();
        phone.is_answered(id, &reply);
        assert_eq!(phone.stage(), Stage::Over(End::WrongFile), "byte {place}");
        phone.touches(Touch::Save);
        assert!(
            !phone
                .take()
                .iter()
                .any(|action| matches!(action, Action::Save { .. }))
        );
    }
}

#[test]
fn a_file_with_another_key_is_refused() {
    let passkey = Passkey::new(1);
    let (mut phone, vault, _, id, call) = sent(&passkey);
    // A vault that has another recovery key by now, and says so or doesn't.
    let mut other = crate::support::Vault::new(&studio(), 0x43);
    other.requests = vault.requests;
    let mut reply = other.seals(&call.params, phone.now.real);
    reply["result"]["recovery_key_id"] = vault_key_id();
    phone.is_answered(id, &reply);
    assert_eq!(phone.stage(), Stage::Over(End::WrongFile));
    for broken in [
        "[]",
        "{\"result\": {}}",
        "no JSON",
        "{\"result\": {\"file_b64url\": 1}}",
    ] {
        let (mut phone, _, _, id, _) = sent(&passkey);
        let body = phone_recovery::Body(broken.as_bytes().to_vec());
        phone.does(Event::Sent(id, SendEnd::Replied(body)));
        assert_eq!(phone.stage(), Stage::Over(End::WrongFile), "{broken}");
        assert!(phone.page().may_exist);
    }
}

fn vault_key_id() -> serde_json::Value {
    crate::support::Vault::new(&studio(), 0x42).key_id().into()
}

/// The name could lead into another folder, or end like a program.
#[test]
fn a_strange_file_name_is_replaced() {
    for name in [
        "../../key.ckrec",
        "cortexkit-recovery-0a1b2c3d-0a1b2c3d.apk",
        "",
    ] {
        let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
        let mut reply = vault.seals(&call.params, phone.now.real);
        reply["result"]["file_name"] = name.into();
        phone.is_answered(id, &reply);
        let own = format!("cortexkit-recovery-{}.ckrec", &vault.key_id()[..8]);
        assert_eq!(phone.saves().0, own);
    }
}

#[test]
fn leaving_without_saving_asks_first() {
    let (mut phone, mut vault, card, id, call) = sent(&Passkey::new(1));
    phone.touches(Touch::Close);
    assert!(phone.page().asks_to_leave, "the answer is still on its way");
    phone.touches(Touch::Stay);
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    phone.touches(Touch::Close);
    assert!(phone.page().asks_to_leave);
    phone.take();
    phone.touches(Touch::Save);
    assert!(phone.take().is_empty(), "only the question counts now");
    phone.touches(Touch::Leave);
    assert!(phone.making.page().is_none() && phone.making.unfinished().is_empty());
    let line = phone
        .store
        .values()
        .next()
        .expect("that it was approved stays");
    assert!(
        !line.content.contains("b64url"),
        "the file is gone: {}",
        line.content
    );

    // The card may still be there for a while. It's never approved a second time.
    phone.opens(&studio(), &card);
    let page = phone.page();
    assert_eq!(
        (page.stage, page.make),
        (Stage::Over(End::Left), Make::Past)
    );
    phone.restarts(SECOND);
    phone.opens(&studio(), &card);
    assert_eq!(phone.stage(), Stage::Over(End::WasApproved));
    phone.touches(Touch::Make);
    assert!(!asks_for_anything(&mut phone));
}

fn asks_for_anything(phone: &mut Phone) -> bool {
    let actions = phone.take();
    let is_question = |action: &Action| matches!(action, Action::AskPasskey(_) | Action::Sign(_));
    actions.iter().any(is_question)
}

/// Without room in the store nothing leaves, and the approval isn't asked for a second time.
#[test]
fn nothing_leaves_before_it_is_written_down() {
    let (mut phone, ..) = asked();
    phone.writes = false;
    phone.makes_and_approves(&Passkey::new(1));
    assert!(phone.sent().is_empty());
    let page = phone.page();
    assert_eq!(
        (page.stage, page.line),
        (Stage::Again, Some(Line::NotStored))
    );
    phone.does(Event::Connected(studio()));
    phone.passes(MINUTE);
    assert!(phone.sent().is_empty());
    phone.writes = true;
    phone.touches(Touch::TryAgain);
    let actions = phone.take();
    assert!(
        matches!(actions[..], [Action::Keep(..), Action::Send { .. }]),
        "{actions:?}"
    );
}

#[test]
fn two_cards_go_side_by_side() {
    let (mut phone, mut vault, first, id, call) = sent(&Passkey::new(1));
    let statement = vault.asks(&crate::support::request(2), phone.now.real);
    let second = crate::support::card_of("el_2", "pending", &statement);
    phone.opens(&studio(), &second);
    assert_eq!(phone.stage(), Stage::Asked);
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    phone.makes_and_approves(&Passkey::new(2));
    let (id, call) = phone.sent_once();
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    assert_eq!(phone.making.unfinished().len(), 2);
    let (_, file) = phone.saves();
    phone.opens(&studio(), &first);
    let (_, other) = phone.saves();
    assert_ne!(file, other);
    assert_eq!(vault.made, 2);

    // Android's page of the first one is closed when the second is opened.
    let (mut phone, mut vault, first) = asked();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    let statement = vault.asks(&crate::support::request(2), phone.now.real);
    phone.opens(
        &studio(),
        &crate::support::card_of("el_2", "pending", &statement),
    );
    assert_eq!(phone.take(), [Action::EndPasskey(look.id)]);
    phone.opens(&studio(), &first);
    assert_eq!(phone.stage(), Stage::Asked);
}

/// Some stores say only with the end of a sending that its line couldn't be written.
#[test]
fn a_request_that_couldnt_be_written_down_is_written_and_sent_with_the_next_touch() {
    let (mut phone, _, _, id, call) = sent(&Passkey::new(1));
    phone.does(Event::Sent(id, SendEnd::NotStored));
    let page = phone.page();
    assert_eq!(
        (page.stage, page.line),
        (Stage::Again, Some(Line::NotStored))
    );
    assert!(!page.may_exist);
    phone.passes(MINUTE);
    assert!(phone.take().is_empty(), "it doesn't go by itself");
    phone.touches(Touch::TryAgain);
    let actions = phone.take();
    let [
        Action::Keep(..),
        Action::Send {
            id, call: again, ..
        },
    ] = &actions[..]
    else {
        panic!("{actions:?}");
    };
    assert_eq!(*again, call);

    // An earlier one may have arrived. Then it would be wrong to say that nothing was sent.
    phone.does(Event::Sent(*id, SendEnd::NotKnown));
    phone.passes(SECOND);
    let (id, _) = phone.sent_once();
    phone.does(Event::Sent(id, SendEnd::NotStored));
    let page = phone.page();
    assert_eq!((page.stage, page.line), (Stage::Sealing, None));
    assert!(page.may_exist);
}

/// The screen closes a page also without asking, for example when an alert opens another one over it.
#[test]
fn a_page_that_goes_without_a_touch_answers_nothing_and_gives_nothing_up() {
    let (mut phone, _, card) = asked();
    phone.touches(Touch::Make);
    let look = phone.asked_for();
    phone.does(Event::Closed);
    assert_eq!(phone.take(), [Action::EndPasskey(look.id)]);
    assert!(phone.making.page().is_none());
    phone.opens(&studio(), &card);
    assert_eq!(phone.stage(), Stage::Asked);

    // While it's being sealed, a touch on the cross would ask first. This doesn't, and the file waits.
    let (mut phone, mut vault, _, id, call) = sent(&Passkey::new(1));
    phone.does(Event::Closed);
    assert!(phone.making.page().is_none());
    phone.is_answered(id, &vault.seals(&call.params, phone.now.real));
    let unfinished = phone.making.unfinished();
    assert!(unfinished.len() == 1 && unfinished[0].has_file);
    phone.does(Event::GoOn {
        computer: studio(),
        card: unfinished[0].card.clone(),
    });
    phone.saves();
    assert!(phone.making.unfinished().is_empty());
}
