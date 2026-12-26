//! The ten changes, from the tap to what a list says.

use crate::support::*;

const DONE: &[u8] =
    br#"{"result": {"handles_revoked": 0, "intent_cleared": false, "state_changed": true}}"#;
const REMOVED: &[u8] = br#"{"result": {"handles_deleted": 0, "removed": true}}"#;

fn taps(all: &mut SignIns, id: &str, action: &Action) -> Call {
    let shown = details(all, &place(0, id));
    the_call(all.tap(&shown.seen, action))
}

fn refused(code: &str) -> Vec<u8> {
    json!({"result": {"error": {"code": code, "class": "permanent"}}})
        .to_string()
        .into_bytes()
}

/// The list can have them by their age, and the vault refuses that order.
#[test]
fn the_versions_of_a_key_are_named_in_the_order_of_their_ids() {
    let row = synced(api_key("x"), &[version("j", 4, 1), version("i", 1, 0)]);
    let mut all = one_with(std::slice::from_ref(&row));
    let call = taps(&mut all, "x", &Action::Delete);
    let in_order = json!([{"item_id": "i", "version": 1}, {"item_id": "j", "version": 4}]);
    assert_eq!(params(&call)["items"], in_order);
}

#[test]
fn a_change_is_under_way_until_a_list_has_shown_it() {
    let mut all = one_with(&[api_key("x"), api_key("y")]);
    let x = place(0, "x");
    let call = taps(&mut all, "x", &Action::SignOut);
    assert_eq!(
        (&call.computer, call.kind.operation(), call.kind.waits()),
        (&key(0), "manage.logout", 5 * MINUTE)
    );
    assert_eq!(params(&call), json!({"id": "x", "incarnation": "born-x"}));
    let under_way = |waits_for_person| Some(ChangeState::UnderWay { waits_for_person });
    assert_eq!(change(&all, &x), under_way(false));
    all.asks_person(&key(0), true);
    assert_eq!(change(&all, &x), under_way(true));
    all.asks_person(&key(0), false);

    // A list that was asked for before the end says nothing about it, whatever is in it.
    let early = the_list_of(&all.comes_back(), 0);
    let heard = all.ended(call.id, End::Answer(DONE));
    assert_eq!(change(&all, &x), Some(ChangeState::Done));
    let _ = all.heard(
        early,
        Came::Answer(&list(&[api_key("x"), api_key("y")])),
        NOW,
    );
    assert_eq!(change(&all, &x), Some(ChangeState::Done));
    let shown = details(&all, &x);
    assert!(!shown.can_change, "what stands there is old");
    assert_eq!(
        shown.standing,
        Standing::Works,
        "the list says what it is, and not the phone"
    );
    assert!(details(&all, &place(0, "y")).can_change);

    let ask = the_list_of(&heard.orders, 0);
    let _ = all.heard(
        ask,
        Came::Answer(&list(&[in_state(api_key("x"), "signed_out")])),
        NOW,
    );
    let shown = details(&all, &x);
    assert_eq!(
        (change(&all, &x), shown.standing, shown.can_change),
        (None, Standing::SignedOut, true)
    );
    let offered = [Action::TurnBackOn, Action::KeepOnlyHere, Action::Delete];
    assert_eq!(shown.actions, offered);
}

#[test]
fn what_is_tapped_twice_goes_out_once() {
    let mut all = one_with(&[
        allowed(api_key("x"), &[("cg_1", "Pi")]),
        allowed(api_key("y"), &[("cg_1", "Pi"), ("cg_2", "Bo")]),
    ]);
    let (x, y) = (details(&all, &place(0, "x")), details(&all, &place(0, "y")));
    let _ = the_call(all.tap(&x.seen, &Action::Delete));
    for action in [
        Action::Delete,
        Action::SignOut,
        Action::RemoveAccess("cg_1".into()),
    ] {
        assert_eq!(all.tap(&x.seen, &action), Orders::default());
    }
    // One permission on two rows is one.
    let call = the_call(all.tap(&y.seen, &Action::RemoveAccess("cg_1".into())));
    assert_eq!(params(&call), json!({"grant_id": "cg_1"}));
    assert_eq!(
        all.tap(&y.seen, &Action::RemoveAccess("cg_1".into())),
        Orders::default()
    );
    for id in ["x", "y"] {
        assert!(details(&all, &place(0, id)).access[0].change.is_some());
    }
    // Another one is free, and so is the row itself.
    let _ = the_call(all.tap(&y.seen, &Action::RemoveAccess("cg_2".into())));
    let _ = the_call(all.tap(&y.seen, &Action::SignOut));
}

/// The number by which a vault knows a row stays the same when the state changes. So the phone has to look itself.
#[test]
fn a_row_that_has_changed_since_it_was_shown_isnt_changed() {
    let before = api_key("x");
    for after in [
        in_state(before.clone(), "key_refused"),
        with(before.clone(), json!({"incarnation": "another"})),
        with(
            before.clone(),
            json!({"plan": {"tier": "pro", "source": "detected"}}),
        ),
        synced(before.clone(), &[version("i", 1, 0)]),
        allowed(before.clone(), &[("cg_1", "Pi")]),
        copy_of("x", &vault(1)),
    ] {
        let mut all = one_with(std::slice::from_ref(&before));
        let old = details(&all, &place(0, "x"));
        let _ = hears(&mut all, 0, &list(std::slice::from_ref(&after)));
        assert_eq!(all.tap(&old.seen, &Action::Delete), Orders::default());
        let why = ChangeState::NotDone(NotDone::RowChanged);
        assert_eq!(change(&all, &place(0, "x")), Some(why), "{after}");
    }
    // It says nothing new, or only something that this page doesn't know.
    let mut all = one_with(std::slice::from_ref(&before));
    let old = details(&all, &place(0, "x"));
    let _ = hears(
        &mut all,
        0,
        &list(&[api_key("w"), with(before.clone(), json!({"unheard_of": 5}))]),
    );
    let _ = the_call(all.tap(&old.seen, &Action::Delete));
    // It's gone.
    let mut all = one_with(&[before]);
    let _ = hears(&mut all, 0, &list(&[]));
    assert_eq!(all.tap(&old.seen, &Action::Delete), Orders::default());
}

#[test]
fn deleted_is_said_only_after_the_computer_has_said_it() {
    let mut all = one_with(&[api_key("x")]);
    let x = place(0, "x");
    let call = taps(&mut all, "x", &Action::Delete);
    // An answer that isn't this one's is no yes.
    for body in [&b"{}"[..], br#"{"removed": false}"#, DONE, b"nonsense"] {
        let mut all = one_with(&[api_key("x")]);
        let call = taps(&mut all, "x", &Action::Delete);
        let heard = all.ended(call.id, End::Answer(body));
        assert!(heard.unexpected.is_some());
        assert_eq!(change(&all, &x), Some(ChangeState::NotKnown));
    }
    let heard = all.ended(call.id, End::Answer(REMOVED));
    assert_eq!(change(&all, &x), Some(ChangeState::Done));
    let ask = the_list_of(&heard.orders, 0);
    let _ = all.heard(ask, Came::Answer(&list(&[])), NOW);
    let page = all.sign_in(&x);
    assert_eq!((page.shows, page.change), (Shows::Gone, None));
}

/// After a lost answer only a list that was asked for later decides, and nothing is sent meanwhile.
#[test]
fn a_list_decides_after_a_lost_answer() {
    let x = place(0, "x");
    let old = allowed(
        with(
            api_key("x"),
            json!({"condition": {"reason": "provider_ineligible", "since_ms": 1}}),
        ),
        &[("cg_1", "Pi")],
    );
    let off = in_state(api_key("x"), "signed_out");
    let newborn = |row: &Value| with(row.clone(), json!({"incarnation": "another"}));
    let (happened, didnt) = (Some(ChangeState::Happened), Some(ChangeState::DidNotHappen));
    let fixed = without(old.clone(), "condition");
    let confirm = Action::ClearCondition { confirmed: false };
    for (row, action, after, expected) in [
        (
            &old,
            Action::SignOut,
            Some(in_state(old.clone(), "signed_out")),
            happened.clone(),
        ),
        (&old, Action::SignOut, Some(old.clone()), didnt.clone()),
        (&old, Action::SignOut, None, None),
        (&old, Action::SignOut, Some(newborn(&off)), None),
        (
            &off,
            Action::TurnBackOn,
            Some(api_key("x")),
            happened.clone(),
        ),
        (&off, Action::TurnBackOn, Some(off.clone()), didnt.clone()),
        (&old, Action::Delete, None, happened.clone()),
        (&old, Action::Delete, Some(newborn(&old)), happened.clone()),
        (&old, Action::Delete, Some(old.clone()), didnt.clone()),
        (&old, confirm.clone(), Some(fixed), happened),
        (&old, confirm.clone(), Some(old.clone()), didnt),
        (
            &old,
            confirm,
            Some(with(
                old.clone(),
                json!({"condition": {"reason": "provider_ineligible", "since_ms": 2}}),
            )),
            None,
        ),
    ] {
        let mut all = one_with(std::slice::from_ref(row));
        let call = taps(&mut all, "x", &action);
        let early = the_list_of(&all.comes_back(), 0);
        let heard = all.ended(call.id, End::NotKnown);
        assert_eq!(change(&all, &x), Some(ChangeState::NotKnown));
        let after: Vec<Value> = after.into_iter().collect();
        let _ = all.heard(early, Came::Answer(&list(&after)), NOW);
        assert_eq!(change(&all, &x), Some(ChangeState::NotKnown));
        if let Shows::Row(shown) = all.sign_in(&x).shows {
            assert_eq!(all.tap(&shown.seen, &Action::Delete), Orders::default());
        }
        // It doesn't answer at first, and is asked again when it's there.
        let _ = all.heard(the_list_of(&heard.orders, 0), Came::NoAnswer, NOW);
        assert_eq!(change(&all, &x), Some(ChangeState::NotKnown));
        let ask = the_list_of(&all.connected(&key(0)), 0);
        let _ = all.heard(ask, Came::Answer(&list(&after)), NOW);
        assert_eq!(change(&all, &x), expected, "{action:?} {after:?}");
        if let Shows::Row(shown) = all.sign_in(&x).shows {
            let _ = the_call(all.tap(&shown.seen, &Action::Delete));
        }
    }
}

#[test]
fn a_list_that_cant_say_it_decides_nothing() {
    let mut all = one_with(&[api_key("x")]);
    let call = taps(&mut all, "x", &Action::Delete);
    let heard = all.ended(call.id, End::NotKnown);
    let ask = the_list_of(&heard.orders, 0);
    let _ = all.heard(ask, Came::Answer(&list(&[json!("broken")])), NOW);
    let page = all.sign_in(&place(0, "x"));
    assert_eq!(page.shows, Shows::NotKnown);
    assert_eq!(
        page.change.map(|change| change.state),
        Some(ChangeState::NotKnown)
    );
    // The right word comes late, and still counts.
    let _ = all.ended(call.id, End::Answer(REMOVED));
    assert_eq!(change(&all, &place(0, "x")), Some(ChangeState::Done));
}

#[test]
fn a_late_answer_corrects_what_a_list_has_shown() {
    let mut all = one_with(&[api_key("x")]);
    let x = place(0, "x");
    let call = taps(&mut all, "x", &Action::SignOut);
    let ask = the_list_of(&all.ended(call.id, End::NotKnown).orders, 0);
    let _ = all.heard(ask, Came::Answer(&list(&[api_key("x")])), NOW);
    assert_eq!(change(&all, &x), Some(ChangeState::DidNotHappen));
    assert_eq!(all.ended(call.id, End::NotKnown), Heard::default());
    let heard = all.ended(call.id, End::Answer(DONE));
    assert_eq!(
        (change(&all, &x), heard.orders.asks.len()),
        (Some(ChangeState::Done), 1)
    );
    assert_eq!(all.ended(call.id, End::Answer(DONE)), Heard::default());
}

#[test]
fn an_access_is_gone_when_a_list_says_so() {
    let row = allowed(api_key("x"), &[("cg_1", "Pi"), ("cg_2", "Bo")]);
    let with_an_unnamed_one = with(row.clone(), json!({"permissions": ["cg_2", "cg_3"]}));
    for (after, state, is_gone) in [
        (
            allowed(api_key("x"), &[("cg_2", "Bo")]),
            Some(ChangeState::Happened),
            true,
        ),
        (row.clone(), Some(ChangeState::DidNotHappen), false),
        // It can be the one without a name.
        (with_an_unnamed_one, Some(ChangeState::NotKnown), false),
    ] {
        let mut all = one_with(std::slice::from_ref(&row));
        let call = taps(&mut all, "x", &Action::RemoveAccess("cg_1".into()));
        let ask = the_list_of(&all.ended(call.id, End::NotKnown).orders, 0);
        let _ = all.heard(ask, Came::Answer(&list(&[after])), NOW);
        let page = all.access(&place(0, "x"), "cg_1");
        assert_eq!(
            (page.change.map(|change| change.state), page.is_gone),
            (state, is_gone)
        );
    }
    // Only "revoked" is a yes.
    for (body, state) in [
        (&br#"{"outcome": "revoked"}"#[..], ChangeState::Done),
        (br#"{"outcome": "pending"}"#, ChangeState::NotKnown),
    ] {
        let mut all = one_with(std::slice::from_ref(&row));
        let call = taps(&mut all, "x", &Action::RemoveAccess("cg_1".into()));
        let _ = all.ended(call.id, End::Answer(body));
        let page = all.access(&place(0, "x"), "cg_1");
        assert_eq!(page.change.map(|change| change.state), Some(state));
    }
}

#[test]
fn every_refusal_has_its_own_code() {
    let nobody = Home {
        computer: None,
        place: None,
    };
    for (code, why) in [
        ("approval_declined", NotDone::Declined),
        ("approval_unavailable", NotDone::NotAnswered),
        ("row_changed", NotDone::RowChanged),
        ("not_found", NotDone::Gone),
        (
            "manage_home_elsewhere",
            NotDone::HomeElsewhere(nobody.clone()),
        ),
        ("credential_id_is_remote", NotDone::HomeElsewhere(nobody)),
        ("sync_conflict_unresolved", NotDone::ChooseVersionFirst),
        ("sync_not_ready", NotDone::SyncNotReady),
        ("sync_update_needed", NotDone::ComputerTooOld),
        ("statement_outdated", NotDone::RowChanged),
        ("this_computer_only_not_applicable", NotDone::NeverShared),
        ("pairing_unavailable", NotDone::PairingNotRead),
        ("phone_not_registered", NotDone::PhoneNotListed),
        ("phone_not_attested", NotDone::PhoneNotAccepted),
        ("phone_access_off", NotDone::PhoneAccessOff),
        ("invalid_params", NotDone::NotAccepted),
        ("store_error", NotDone::StoreFailed),
        ("needs_reauth", NotDone::SignInFirst),
        (
            "something_new",
            NotDone::Refused {
                code: Some("something_new".into()),
            },
        ),
        ("Ada's key!", NotDone::Refused { code: None }),
    ] {
        for in_the_answer in [true, false] {
            let mut all = one_with(&[api_key("x")]);
            let call = taps(&mut all, "x", &Action::Delete);
            let body = refused(code);
            let end = if in_the_answer {
                End::Answer(&body)
            } else {
                End::Refused(code)
            };
            let heard = all.ended(call.id, end);
            // The list is read anew, and nothing goes out a second time.
            assert_eq!((heard.orders.asks.len(), heard.orders.calls.len()), (1, 0));
            let state = Some(ChangeState::NotDone(why.clone()));
            assert_eq!(change(&all, &place(0, "x")), state);
            // Whoever reads it can still read it after the list has come.
            let ask = the_list_of(&heard.orders, 0);
            let _ = all.heard(ask, Came::Answer(&list(&[api_key("x")])), NOW);
            assert_eq!(change(&all, &place(0, "x")), state);
            assert!(details(&all, &place(0, "x")).can_change);
        }
    }
    // With versions in the call, the same word says that they aren't the newest any more.
    let mut all = one_with(&[synced(api_key("x"), &[version("i", 1, 0)])]);
    let call = taps(&mut all, "x", &Action::Delete);
    let _ = all.ended(call.id, End::Answer(&refused("not_found")));
    assert_eq!(
        change(&all, &place(0, "x")),
        Some(ChangeState::NotDone(NotDone::RowChanged))
    );
    // One that never left.
    let mut all = one_with(&[api_key("x")]);
    let call = taps(&mut all, "x", &Action::Delete);
    assert_eq!(all.ended(call.id, End::NotSent), Heard::default());
    assert_eq!(
        change(&all, &place(0, "x")),
        Some(ChangeState::NotDone(NotDone::NotReached))
    );
}

/// No vault 0.7.0 recording of a sign-in change refused because sharing is switched off is available yet.
#[test]
fn only_a_known_permanent_sync_refusal_gives_the_page_the_vaults_sentence() {
    for (class, reason, disabled) in [
        ("permanent", Some("secrets_sync_off"), true),
        ("permanent", Some("login_sharing_off"), true),
        ("permanent", Some("member_mapping_off"), true),
        ("permanent", Some("a_later_reason"), false),
        ("permanent", None, false),
        ("transient", Some("secrets_sync_off"), false),
    ] {
        let mut all = one_with(&[api_key("x")]);
        let call = taps(&mut all, "x", &Action::Delete);
        let body = json!({"error": {"code": "sync_not_ready", "class": class, "reason": reason,
            "message": "Turn on sharing.\u{202e}"}})
        .to_string();
        let _ = all.ended(call.id, End::Answer(body.as_bytes()));
        let why = if disabled {
            NotDone::SyncDisabled {
                message: Some("Turn on sharing. ".into()),
            }
        } else {
            NotDone::SyncNotReady
        };
        assert_eq!(
            change(&all, &place(0, "x")),
            Some(ChangeState::NotDone(why)),
            "{body}"
        );
    }
}

#[test]
fn a_refusal_names_the_home_by_its_paired_name() {
    let mut all = with_lists(&[&[api_key("x")], &[]]);
    let call = taps(&mut all, "x", &Action::Delete);
    let body = json!({"error": {"code": "manage_home_elsewhere", "class": "permanent", "detail": {"home_computer": vault(1)}}});
    let _ = all.ended(call.id, End::Answer(body.to_string().as_bytes()));
    let Some(ChangeState::NotDone(NotDone::HomeElsewhere(home))) = change(&all, &place(0, "x"))
    else {
        panic!("a home");
    };
    assert_eq!(
        (home.computer.map(|one| one.name.to_string()), home.place),
        (Some("mbp".into()), Some(place(1, "x")))
    );
}

#[test]
fn a_closed_page_forgets_what_was_read_and_nothing_that_is_under_way() {
    let mut all = one_with(&[api_key("x"), api_key("y")]);
    let _ = all.visit(&place(0, "x"));
    let call = taps(&mut all, "x", &Action::SignOut);
    let _ = all.ended(call.id, End::Answer(&refused("approval_declined")));
    let other = taps(&mut all, "y", &Action::SignOut);
    all.leave();
    assert_eq!(change(&all, &place(0, "x")), None);
    all.close();
    assert!(change(&all, &place(0, "y")).is_some());
    // Nobody looks, so nothing is read. It's done when the page opens again.
    let heard = all.ended(other.id, End::Answer(DONE));
    assert_eq!(
        (heard.orders, change(&all, &place(0, "y"))),
        (Orders::default(), Some(ChangeState::Done))
    );
    let ask = the_list_of(&all.open(), 0);
    let _ = all.heard(
        ask,
        Came::Answer(&list(&[in_state(api_key("y"), "signed_out")])),
        NOW,
    );
    assert_eq!(change(&all, &place(0, "y")), None);
}

#[test]
fn versions_go_out_exactly_when_the_row_has_some() {
    let versions = [version("i", 3, 0), version("j", 1, 1)];
    let named = json!([{"item_id": "i", "version": 3}, {"item_id": "j", "version": 1}]);
    let mut all = one_with(&[
        synced(api_key("x"), &versions),
        api_key("y"),
        synced(api_key("z"), &[]),
    ]);
    let sent = params(&taps(&mut all, "x", &Action::Delete));
    assert_eq!(
        sent,
        json!({"id": "x", "incarnation": "born-x", "items": named})
    );
    let sent = params(&taps(&mut all, "y", &Action::Delete));
    assert_eq!(sent, json!({"id": "y", "incarnation": "born-y"}));
    let sent = params(&taps(&mut all, "z", &Action::Delete));
    assert_eq!(
        sent,
        json!({"id": "z", "incarnation": "born-z", "items": []})
    );
    // These never take any.
    let mut all = one_with(&[synced(api_key("x"), &versions)]);
    assert_eq!(
        params(&taps(&mut all, "x", &Action::SignOut)),
        json!({"id": "x", "incarnation": "born-x"})
    );
}

const KEPT: &[u8] = br#"{"result": {"this_computer_only": true}}"#;

fn only(row: &Value) -> Value {
    with(
        without(row.clone(), "sync"),
        json!({"this_computer_only": true}),
    )
}

#[test]
fn a_key_is_kept_on_one_computer_only_where_nothing_is_lost_by_it() {
    let key = synced(api_key("x"), &[version("i", 1, 0)]);
    for (row, offered) in [
        (key.clone(), Some(Action::KeepOnlyHere)),
        (api_key("x"), Some(Action::KeepOnlyHere)),
        (
            with(key.clone(), json!({"kind": "token_key"})),
            Some(Action::KeepOnlyHere),
        ),
        (
            in_state(key.clone(), "signed_out"),
            Some(Action::KeepOnlyHere),
        ),
        (only(&key), Some(Action::ShareAgain)),
        // The others would delete their good copies.
        (in_state(key.clone(), "damaged"), None),
        // One of the two is chosen first.
        (
            in_conflict(api_key("x"), &[version("i", 1, 0), version("j", 1, 1)]),
            None,
        ),
        (account("x"), None),
        (copy_of("x", &vault(1)), None),
    ] {
        let mut all = one_with(std::slice::from_ref(&row));
        let shown = details(&all, &place(0, "x"));
        for action in [Action::KeepOnlyHere, Action::ShareAgain] {
            let is_offered = Some(&action) == offered.as_ref();
            assert_eq!(shown.actions.contains(&action), is_offered, "{row}");
            if !is_offered {
                assert_eq!(all.tap(&shown.seen, &action), Orders::default(), "{row}");
            }
        }
    }
    // A computer that can't do it yet offers neither.
    let mut old = computer(0);
    let changes = old
        .offers
        .as_mut()
        .map(|offers| &mut offers.changes)
        .unwrap();
    changes.retain(|kind| kind.operation() != "manage.set_this_computer_only");
    let mut all = one_with(&[key.clone(), only(&api_key("y"))]);
    let _ = all.set_computers(vec![old]);
    for id in ["x", "y"] {
        assert_eq!(
            details(&all, &place(0, id)).actions,
            [Action::SignOut, Action::Delete]
        );
    }
}

/// Until the others have heard of it they list their copies as before. A yes there would leave the key on two computers.
#[test]
fn a_key_that_is_kept_on_one_computer_cant_be_kept_on_a_second_one() {
    let key = synced(api_key("x"), &[version("j", 2, 1), version("i", 1, 0)]);
    let (one, other) = (place(0, "x"), place(1, "x"));
    let kept_on = |all: &SignIns, at: &Place| {
        let kept = details(all, at).kept_on;
        kept.map(|kept| (kept.computer.name.to_string(), kept.is_done))
    };
    for is_lost in [false, true] {
        let mut all = with_lists(&[std::slice::from_ref(&key), std::slice::from_ref(&key)]);
        let old = details(&all, &other);
        let call = taps(&mut all, "x", &Action::KeepOnlyHere);
        assert_eq!(
            (kept_on(&all, &one), kept_on(&all, &other)),
            (None, Some(("studio".into(), false)))
        );
        let end = match is_lost {
            true => End::NotKnown,
            false => End::Answer(KEPT),
        };
        let ask = the_list_of(&all.ended(call.id, end).orders, 0);
        assert_eq!(kept_on(&all, &other), Some(("studio".into(), !is_lost)));
        let _ = all.heard(ask, Came::Answer(&list(&[only(&key)])), NOW);
        assert_eq!(change(&all, &one), is_lost.then_some(ChangeState::Happened));
        assert_eq!(on(&all), [["studio"], ["mbp"]], "it's a row of its own now");
        // Also after the page was closed.
        all.close();
        let _ = all.open();
        assert_eq!(kept_on(&all, &other), Some(("studio".into(), true)));
        for action in [Action::KeepOnlyHere, Action::Delete] {
            assert!(!details(&all, &other).actions.contains(&action));
            assert_eq!(all.tap(&old.seen, &action), Orders::default());
        }
        // The same name with another key in it isn't meant.
        let another = synced(api_key("x"), &[version("k", 1, 1)]);
        let _ = hears(&mut all, 1, &list(&[another]));
        assert_eq!(kept_on(&all, &other), None);
        let _ = hears(&mut all, 1, &list(std::slice::from_ref(&key)));
        assert!(kept_on(&all, &other).is_some());
        // Somebody has shared it again at the computer.
        let _ = hears(&mut all, 0, &list(std::slice::from_ref(&key)));
        assert_eq!(kept_on(&all, &other), None);
        assert!(
            details(&all, &other)
                .actions
                .contains(&Action::KeepOnlyHere)
        );
    }
    // It was refused.
    let mut all = with_lists(&[std::slice::from_ref(&key), std::slice::from_ref(&key)]);
    let call = taps(&mut all, "x", &Action::KeepOnlyHere);
    let _ = all.ended(call.id, End::Answer(&refused("approval_declined")));
    assert_eq!(kept_on(&all, &other), None);
}

#[test]
fn a_list_says_whether_a_key_is_kept_on_one_computer_after_a_lost_answer() {
    let key = synced(api_key("x"), &[version("i", 1, 0)]);
    let another = with(only(&key), json!({"incarnation": "another"}));
    let (happened, didnt) = (Some(ChangeState::Happened), Some(ChangeState::DidNotHappen));
    for (before, action, after, expected) in [
        (
            key.clone(),
            Action::KeepOnlyHere,
            Some(only(&key)),
            happened.clone(),
        ),
        (
            key.clone(),
            Action::KeepOnlyHere,
            Some(key.clone()),
            didnt.clone(),
        ),
        (key.clone(), Action::KeepOnlyHere, Some(another), None),
        (key.clone(), Action::KeepOnlyHere, None, None),
        (only(&key), Action::ShareAgain, Some(key.clone()), happened),
        (only(&key), Action::ShareAgain, Some(only(&key)), didnt),
    ] {
        let mut all = one_with(&[before]);
        let call = taps(&mut all, "x", &action);
        let ask = the_list_of(&all.ended(call.id, End::NotKnown).orders, 0);
        let after: Vec<Value> = after.into_iter().collect();
        let _ = all.heard(ask, Came::Answer(&list(&after)), NOW);
        assert_eq!(
            change(&all, &place(0, "x")),
            expected,
            "{action:?} {after:?}"
        );
    }
}
