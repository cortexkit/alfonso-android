//! What the core of the app puts in and takes out.

use phone_alerts::{Action, Alerts, KeysRefused, NotOpened, SenderKey, SenderKeys, Why};

use crate::support::*;

fn keys_of(sample: &str) -> Vec<(String, String)> {
    let answer = fixture(&format!("push-auth-v1/{sample}.json"));
    let keys = answer["result"]["keys"].as_array().unwrap();
    let part = |key: &serde_json::Value, name: &str| key[name].as_str().unwrap().to_owned();
    (keys.iter())
        .map(|key| (part(key, "keyId"), part(key, "publicKey")))
        .collect()
}

fn borrowed(keys: &[(String, String)]) -> Vec<SenderKey<'_>> {
    (keys.iter())
        .map(|(id, public_key)| SenderKey { id, public_key })
        .collect()
}

#[test]
fn the_recorded_answers_replace_the_keys_and_come_back_for_the_acknowledgement() {
    let mut phone = Phone::unpaired();
    let (one, two) = (
        keys_of("sender-keys-current"),
        keys_of("sender-keys-retiring"),
    );
    let answers = |phone: &Phone, keys: &[(String, String)]| {
        put(&phone.alerts, STUDIO, Some(MACHINE), &borrowed(keys)).unwrap()
    };
    let ask = |id: &str| question(id, 5, "Which?");
    let acknowledged = &fixture("push-auth-v1/sender-key-ack.json")["params"]["keyIds"];
    let mut expected: Vec<&str> = acknowledged
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect();
    expected.sort();
    assert_eq!(answers(&phone, &two), expected);
    for (id, signer) in [("a", FIRST), ("b", SECOND)] {
        assert_eq!(
            shown(phone.get(&signed(signer, "delivery", id, &ask(id)))).text,
            "Which?"
        );
    }
    // The second one isn't listed any more, so it isn't acknowledged. An alert that it has sealed can still be on its way.
    assert_eq!(answers(&phone, &one), [FIRST.id()]);
    for (id, signer) in [("c", FIRST), ("d", SECOND)] {
        let show = shown(phone.get(&signed(signer, "delivery", id, &ask(id))));
        assert_eq!(show.not_opened, None);
    }
}

#[test]
fn one_wrong_key_changes_nothing() {
    let phone = Phone::new();
    let (first, second) = (FIRST.id(), SECOND.id());
    let good = SenderKey {
        id: &second,
        public_key: SECOND.public,
    };
    let upper = SECOND.public.to_uppercase();
    for bad in [
        SenderKey {
            id: &first,
            public_key: SECOND.public,
        },
        SenderKey {
            id: &second,
            public_key: &upper,
        },
        SenderKey {
            id: &second,
            public_key: "",
        },
        SenderKey {
            id: "",
            public_key: SECOND.public,
        },
    ] {
        let refused = put(&phone.alerts, STUDIO, None, &[good, bad]);
        assert_eq!(refused, Err(KeysRefused::NotAKey));
    }
    // An empty list is no answer either, and doesn't say that the old keys are over.
    let refused = put(&phone.alerts, STUDIO, None, &[]);
    assert_eq!(refused, Err(KeysRefused::NoKeys));
    let sent = message("delivery", "a", &question("a", 5, "Which?"));
    assert_eq!(shown(phone.ask(&sent).action).text, "Which?");
}

#[test]
fn what_a_computer_calls_itself_stays_known() {
    let mut phone = Phone::new();
    for machine in [None, Some("")] {
        phone.pair(STUDIO, machine, &[FIRST]);
    }
    let other = with(
        &question("a", 5, "Which?"),
        serde_json::json!({"machineId": "other"}),
    );
    let show = shown(phone.hear("delivery", "a", &other));
    assert_eq!(show.not_opened, Some(NotOpened::OtherComputer));
}

#[test]
fn while_the_phone_changes_its_key_both_open() {
    let mut phone = Phone::new();
    let new = phone_key([0x44; 32]);
    let keys = [new.clone(), phone_key(PHONE_KEY)];
    phone
        .alerts
        .put_phone_keys(&known_key(), WRAPPED, &keys)
        .unwrap();
    assert_eq!(
        shown(phone.hear("delivery", "a", &question("a", 5, "Which?"))).text,
        "Which?"
    );
    phone
        .alerts
        .put_phone_keys(&known_key(), WRAPPED, &[new])
        .unwrap();
    let show = shown(phone.hear("delivery", "b", &question("b", 5, "Which?")));
    assert_eq!(show.not_opened, Some(NotOpened::Broken));
}

#[test]
fn a_computer_that_isnt_paired_any_more_is_forgotten_and_its_notifications_are_named() {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, Some(OTHER_MACHINE), &[SECOND]);
    let ask = |id: &str| question(id, 5, "Which?");
    let of_laptop = |id: &str| {
        let text = with(&ask(id), serde_json::json!({"machineId": OTHER_MACHINE}));
        signed(SECOND, "delivery", id, &text)
    };
    phone.hear("delivery", "a", &ask("a"));
    let ticket = shown(phone.get(&of_laptop("b"))).ticket.unwrap();
    let forget = |pairing| phone.alerts.forget_computer(&computer(LAPTOP), pairing);
    // The end of an older pairing comes late.
    assert_eq!(forget(PAIRING - 1), Ok(vec![]));
    let gone = forget(PAIRING).unwrap();
    assert_eq!(gone.len(), 1);
    assert_eq!((&*gone[0].tag, gone[0].ticket), ("b", ticket));
    assert!(phone.alerts.tap(&ticket.to_hex()).is_none());
    // So does an answer from it.
    let late = SenderKey {
        id: &SECOND.id(),
        public_key: SECOND.public,
    };
    let late = put(&phone.alerts, LAPTOP, None, &[late]);
    assert_eq!(late, Err(KeysRefused::OldPairing));
    let dropped = phone.get(&of_laptop("c"));
    assert_eq!(nothing(dropped), Why::NotOpened(NotOpened::RemovedSender));
    // The other one is as it was. And paired again, the first one begins anew.
    assert_eq!(shown(phone.hear("delivery", "d", &ask("d"))).text, "Which?");
    let again = SenderKeys {
        computer: &computer(LAPTOP),
        pairing: PAIRING + 1,
        machine: Some(OTHER_MACHINE),
        keys: &[SenderKey {
            id: &SECOND.id(),
            public_key: SECOND.public,
        }],
        takes_seal_key: false,
        steady: THEN.steady,
    };
    assert_eq!(
        phone.alerts.put_sender_keys(&again).map(ids_alone),
        Ok(vec![SECOND.id()])
    );
    phone.screen.clear();
    assert_eq!(shown(phone.get(&of_laptop("b"))).text, "Which?");
}

#[test]
fn after_signing_out_nothing_is_left() {
    let mut phone = Phone::new();
    let ticket = shown(phone.hear("delivery", "a", &question("a", 5, "Which?")))
        .ticket
        .unwrap();
    phone.alerts.delete_everything().unwrap();
    assert!(
        !phone.folder.file("alerts.db").exists() && !phone.folder.file("alerts.db-wal").exists()
    );
    assert_eq!(phone.alerts.key(), Ok(None));
    assert!(phone.alerts.tap(&ticket.to_hex()).is_none());
    // Also when the file isn't open.
    drop(std::mem::replace(
        &mut phone.alerts,
        Alerts::new(phone.folder.path(), APP),
    ));
    phone.alerts.delete_everything().unwrap();
    assert!(!phone.folder.file("alerts.db").exists());
}

/// The app has ended between the end of a pairing and this file, or the account itself has removed a computer.
#[test]
fn whoever_isnt_paired_at_the_start_is_forgotten() {
    let mut phone = Phone::new();
    phone.pair(LAPTOP, None, &[SECOND]);
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    let paired = |names: &[&str]| -> Vec<_> {
        let paired = names.iter().map(|name| (computer(name), PAIRING));
        paired.collect()
    };
    let both = paired(&[STUDIO, LAPTOP]);
    assert_eq!(phone.alerts.forget_others(&both), Ok(Vec::new()));
    let gone = phone.alerts.forget_others(&paired(&[LAPTOP])).unwrap();
    let tags: Vec<&str> = gone.iter().map(|gone| gone.tag.as_str()).collect();
    assert_eq!(tags, ["a"]);
    let ticket = phone.screen["a"].ticket;
    assert_eq!(Some(gone[0].ticket), ticket);
    // The app has ended before anybody took it away. It's named again, and only while it's there.
    phone.restart();
    let still = |tags: &[&str]| phone.alerts.of_forgotten_computers(tags);
    assert_eq!(still(&["a", "x"]), Ok(gone));
    assert_eq!(still(&["x"]), Ok(Vec::new()));
    assert_eq!(phone.alerts.tap(&ticket.unwrap().to_hex()), None);
    let dropped = phone.hear("delivery", "b", &question("b", 6, "Which?"));
    assert_eq!(nothing(dropped), Why::NotOpened(NotOpened::RemovedSender));
    // The new pairing counts even before this phone has read its sender keys.
    let again = [(computer(LAPTOP), PAIRING), (computer(STUDIO), PAIRING + 1)];
    assert_eq!(phone.alerts.forget_others(&again), Ok(Vec::new()));
    let show = shown(phone.hear("delivery", "b", &question("b", 6, "Which?")));
    assert_eq!(show.not_opened, Some(NotOpened::UnknownSender));
    // Another one with the same name isn't meant.
    phone.pair(LAPTOP, None, &[FIRST]);
    phone.hear(
        "delivery",
        "a",
        &with(
            &question("a", 7, "Which?"),
            serde_json::json!({"machineId": null}),
        ),
    );
    assert_eq!(phone.alerts.of_forgotten_computers(&["a"]), Ok(Vec::new()));
    // Once is enough.
    let again = phone.alerts.forget_others(&paired(&[LAPTOP]));
    assert_eq!(again, Ok(Vec::new()));
}

#[test]
fn a_removed_sender_is_quiet_without_the_phone_key_unless_its_key_is_shared() {
    let mut phone = Phone::new();
    let sender = computer(STUDIO);
    phone.pair(LAPTOP, Some(OTHER_MACHINE), &[FIRST, SECOND]);
    phone.alerts.forget_computer(&sender, PAIRING).unwrap();
    let id = "shared";
    let text = with(
        &question(id, 5, "Which?"),
        serde_json::json!({"machineId": OTHER_MACHINE}),
    );
    assert_eq!(
        shown(phone.get(&signed(FIRST, "delivery", id, &text))).text,
        "Which?"
    );

    phone
        .alerts
        .forget_computer(&computer(LAPTOP), PAIRING)
        .unwrap();
    let sealed = FIRST.seal_with(PHONE, [0x77; 32], text.to_string().as_bytes());
    for message in [
        signed(FIRST, "delivery", id, &text),
        envelope("delivery", id, &base64(&sealed)),
    ] {
        let answer = phone.alerts.alert(&message, None, &[] as &[&str], THEN);
        assert_eq!(
            nothing(answer.action),
            Why::NotOpened(NotOpened::RemovedSender)
        );
        assert!(answer.tells.is_none());
        phone.alerts.done(answer.receipt).unwrap();
    }
    phone.alerts.delete_everything().unwrap();
    phone.screen.clear();
    let show = shown(phone.get(&signed(FIRST, "delivery", id, &text)));
    assert_eq!(show.not_opened, Some(NotOpened::NoKey));
}

/// The numbers of a new `sent.db` begin at 1 again. This file would refuse every answer for good.
#[test]
fn a_file_of_an_earlier_store_is_deleted() {
    let phone = Phone::new();
    let names = [phone_key(PHONE_KEY).public];
    assert_eq!(phone.alerts.has_phone_keys(&names), Ok(true));
    let paired = [(computer(STUDIO), PAIRING - 1)];
    assert_eq!(phone.alerts.forget_others(&paired), Ok(Vec::new()));
    assert_eq!(phone.alerts.has_phone_keys(&names), Ok(false));
    let id = FIRST.id();
    let kept = phone.alerts.put_sender_keys(&SenderKeys {
        computer: &paired[0].0,
        pairing: paired[0].1,
        machine: None,
        keys: &[SenderKey {
            id: &id,
            public_key: FIRST.public,
        }],
        takes_seal_key: false,
        steady: 1,
    });
    assert_eq!(kept.map(ids_alone), Ok(vec![id.clone()]));
}

#[test]
fn the_alerts_of_the_account_are_named_when_they_came_before_it_was_asked() {
    let mut phone = Phone::new();
    let notice = |id: &str| {
        phone_alerts::Message::new([
            ("v", "1"),
            ("kind", "delivery"),
            ("id", id),
            ("server_notice", "device_approval"),
        ])
    };
    phone.get(&notice("first"));
    phone.hear("delivery", "a", &question("a", 5, "Which?"));
    let asked = phone.steady + 1;
    phone.steady += 2;
    phone.get(&notice("second"));
    let tags = |before: i64| -> Vec<String> {
        let gone = phone.alerts.of_the_account(before).unwrap();
        gone.into_iter().map(|gone| gone.tag).collect()
    };
    assert_eq!(tags(asked - 1), [""; 0], "it can have come just then");
    assert_eq!(tags(asked), ["first"]);
    assert_eq!(tags(asked + 5), ["first", "second"]);
}

/// The core forgets a computer while the same alert of it arrives once more. Whoever has read the computer's key a moment before must not
/// take the alert for a new one, because the time of the first showing has gone together with the key.
#[test]
fn an_alert_that_comes_again_while_its_computer_is_forgotten_stays_as_it_is() {
    let phone = Phone::unpaired();
    let alerts = &phone.alerts;
    let sent = message("delivery", "a", &question("a", 5, "Which?"));
    let id = FIRST.id();
    let keys = [SenderKey {
        id: &id,
        public_key: FIRST.public,
    }];
    let mut looks = 0;
    for pairing in PAIRING..PAIRING + 150 {
        let answer = SenderKeys {
            computer: &computer(STUDIO),
            pairing,
            machine: Some(MACHINE),
            keys: &keys,
            takes_seal_key: false,
            steady: THEN.steady,
        };
        alerts.put_sender_keys(&answer).unwrap();
        let first = alerts.alert(&sent, Some(&known_key()), &[] as &[&str], THEN);
        assert_eq!(shown(first.action).text, "Which?");
        alerts.done(first.receipt).unwrap();
        std::thread::scope(|scope| {
            let forgets = scope.spawn(|| alerts.forget_computer(&computer(STUDIO), pairing));
            loop {
                let is_over = forgets.is_finished();
                let again = alerts.alert(&sent, Some(&known_key()), &["a"], THEN);
                assert!(matches!(again.action, Action::Nothing(_)), "{again:?}");
                looks += 1;
                if is_over {
                    break;
                }
            }
            assert_eq!(forgets.join().unwrap().unwrap().len(), 1);
        });
    }
    assert!(looks > 150, "{looks}");
}
