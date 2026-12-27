//! From "Save" to the word of the vault: one seal, written down before it leaves, and the same bytes each time.

use crate::support::*;

/// A new secret is on its way.
fn begun() -> (Secrets, SheetId, SavingId, Call) {
    let mut all = opened(2, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    let (id, call) = saves(&mut all, sheet, Values::Key(typed(KEY)), 0);
    (all, sheet, id, call)
}

fn stored() -> Vec<u8> {
    answer(json!({"status": "stored", "incarnation": incarnation(9)}))
}

fn already_stored() -> Vec<u8> {
    answer(json!({"status": "already_stored"}))
}

#[test]
fn what_is_stored_closes_the_form() {
    let (mut all, _, id, call) = begun();
    assert_eq!(form(&all).saving, Saving::Under);
    assert!(all.page(NOW).saving.is_empty(), "the form says it itself");
    ends(&mut all, &call, &stored());
    assert_eq!(all.sheet(), None);
    let orders = all.orders();
    assert!(orders.contains(&Order::Forget(id)));
    let _ = only_call(&orders, "secret.list");
}

#[test]
fn a_lost_answer_leaves_the_same_bytes() {
    let (mut all, _, id, call) = begun();
    all.ended(call.id, End::NotKnown, clocks(NOW));
    assert_eq!(form(&all).saving, Saving::Waits(Why::NoAnswer));
    assert_eq!(all.orders(), [], "nothing goes by itself");
    all.try_again(&id, NOW);
    let again = only_call(&all.orders(), "secret.deposit");
    assert_eq!(again.params, call.params);
    ends(&mut all, &again, &already_stored());
    assert_eq!(all.sheet(), None);
}

/// The computer hasn't failed, so it isn't blamed.
#[test]
fn what_the_phone_could_not_write_down_says_so_and_can_go_again() {
    let (mut all, _, id, call) = begun();
    all.ended(call.id, End::NotStored, clocks(NOW));
    assert_eq!(form(&all).saving, Saving::Waits(Why::NotWritten));
    all.try_again(&id, NOW);
    let again = only_call(&all.orders(), "secret.deposit");
    assert_eq!(again.params, call.params);
}

/// Also when the page lives from another vault by then: nobody else could open them.
#[test]
fn the_bytes_go_only_to_the_vault_that_they_are_sealed_for() {
    let (mut all, _, _, call) = begun();
    all.ended(call.id, End::NotKnown, clocks(NOW));
    all.open(NOW);
    let orders = all.orders();
    let again = only_call(&orders, "secret.deposit");
    assert_eq!((&again.computer, &again.params), (&key(0), &call.params));
    all.ended(again.id, End::NotSent, clocks(NOW));
    let list = the_list_of_the_page(&all, &orders);
    all.ended(list.id, End::NotKnown, clocks(NOW));
    assert!(matches!(all.page(NOW).kept, Kept::At { computer, .. } if computer == at(1)));
    assert_eq!(all.sheet(), None);
    let line = all.page(NOW).saving.remove(0);
    assert_eq!((&*line.name, line.computer), ("map-api", at(0)));
    let _ = all.orders();
    all.session(&key(1), false, NOW);
    all.session(&key(1), true, NOW);
    assert_eq!(calls(&all.orders(), "secret.deposit"), []);
    all.session(&key(0), false, NOW);
    all.session(&key(0), true, NOW);
    let again = only_call(&all.orders(), "secret.deposit");
    assert_eq!((again.computer, again.params), (key(0), call.params));
}

#[test]
fn a_new_start_of_the_app_goes_on_with_the_same_bytes() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    let (id, to_seal) = to_seal(&mut all, 0);
    all.sealed(&id, seals(&to_seal, Values::Key(typed(KEY))), NOW);
    let orders = all.orders();
    let Order::Keep(_, line) = &orders[0] else {
        panic!("it's written down first");
    };
    all.kept(&id, true, NOW);
    let call = only_call(&all.orders(), "secret.deposit");

    let start = |computers: Vec<Computer>, now: Millis| {
        let mut all = Secrets::new();
        all.set_computers(computers, now);
        all.restore(None, vec![(id.clone(), line.clone())], now);
        all
    };
    let mut again = start(vec![computer(0)], NOW + DAY - 1);
    assert_eq!(again.orders(), []);
    again.session(&key(0), true, NOW + DAY - 1);
    let sent = only_call(&again.orders(), "secret.deposit");
    assert_eq!(sent.params, call.params);
    // After a day nobody waits for it any more. Whether it was saved after all only a list says.
    let mut late = start(vec![computer(0)], NOW + DAY);
    late.session(&key(0), true, NOW + DAY);
    assert_eq!(calls(&late.orders(), "secret.deposit"), []);
    // And without the pairing nobody could open it.
    let mut unpaired = start(vec![computer(1)], NOW);
    assert_eq!(unpaired.orders(), [Order::Forget(id.clone())]);
    // Bytes of another version of the app are as good as none.
    let mut other = Secrets::new();
    other.set_computers(vec![computer(0)], NOW);
    other.restore(Some(b"{}"), vec![(id.clone(), b"{}".to_vec())], NOW);
    assert_eq!(other.orders(), [Order::Forget(id)]);
}

#[test]
fn after_a_day_it_is_over() {
    let ends_with = |body: &[u8]| {
        let (mut all, _, id, call) = begun();
        all.ended(call.id, End::NotKnown, clocks(NOW));
        assert_eq!(all.wake_at(), Some(NOW + DAY));
        all.tick(NOW + DAY - 1);
        assert_eq!(all.orders(), []);
        all.tick(NOW + DAY);
        let orders = all.orders();
        assert_eq!(calls(&orders, "secret.deposit"), []);
        ends(&mut all, &only_call(&orders, "secret.list"), body);
        assert!(all.orders().contains(&Order::Forget(id)));
        assert_eq!(all.wake_at(), None);
        ended(&all)
    };
    assert_eq!(ends_with(&github(&[], &[])), [Ended::NotSaved]);
    // It had arrived.
    assert_eq!(ends_with(&list(&[secret("map-api")], &[])), []);
}

/// The vault didn't know the phone, and telling it the keys took a day.
#[test]
fn a_day_is_a_day_also_while_the_keys_are_told() {
    let sent_after = |passed: Millis| {
        let (mut all, _, _, call) = begun();
        ends(&mut all, &call, &refusal("phone_not_registered"));
        assert_eq!(all.orders(), [Order::Register(key(0))]);
        all.registered(&key(0), Ok(()), clocks(NOW + passed));
        calls(&all.orders(), "secret.deposit").len()
    };
    assert_eq!(sent_after(DAY - 1), 1);
    assert_eq!(sent_after(DAY), 0);
}

/// "Start over" throws the bytes away first. Only then the list is read, and the form is there again without the key.
#[test]
fn starting_over_takes_the_bytes_away_first() {
    let (mut all, sheet, id, call) = begun();
    all.start_over(&id);
    assert_eq!(all.orders(), [], "it's on its way");
    all.ended(call.id, End::NotKnown, clocks(NOW));
    all.start_over(&id);
    assert_eq!(all.orders(), [Order::Forget(id.clone())]);
    assert_eq!(form(&all).saving, Saving::StartingOver);
    all.try_again(&id, NOW);
    assert_eq!(all.orders(), []);
    // The storage couldn't. The next start would find the line, so nobody may say that it's gone.
    all.forgotten(&id, false);
    assert_eq!(form(&all).saving, Saving::Waits(Why::NoAnswer));
    all.start_over(&id);
    all.forgotten(&id, true);
    let page = form(&all);
    assert_eq!((page.id, page.saving), (sheet, Saving::Editing(None)));
    assert_eq!(&*page.name.text, "map-api");
    assert!(!page.sealed[0].is_filled && !page.can_save);
    // The first try had arrived.
    has_list(&mut all, &list(&[secret("map-api")], &[]));
    let taken = Some(TextTrouble::Name(NameTrouble::Taken));
    assert_eq!(form(&all).name.trouble, taken);
}

#[test]
fn a_refusal_for_good_leaves_everything_but_the_value() {
    for (code, why) in [
        ("name_exists", Why::NameTaken),
        ("not_found", Why::SealNotOpened),
        ("deposit_conflict", Why::DeletedSince),
        ("secret_multi_host_disabled", Why::NoSeveral),
        ("secret_basic_auth_disabled", Why::NoSignIn),
        ("secret_local_programs_disabled", Why::NoSudo),
        ("limit_exceeded", Why::TooLong),
        ("invalid_params", Why::Refused),
        ("of_tomorrow", Why::Other(Some(text("of_tomorrow")))),
    ] {
        let (mut all, _, id, call) = begun();
        ends(&mut all, &call, &refusal(code));
        let page = form(&all);
        assert_eq!(page.saving, Saving::Editing(Some(why)), "{code}");
        assert_eq!(&*page.name.text, "map-api");
        assert_eq!(&*page.addresses[0].address.text, "api.example.com");
        assert!(!page.sealed[0].is_filled);
        let orders = all.orders();
        assert!(orders.contains(&Order::Forget(id)));
        assert_eq!(calls(&orders, "secret.deposit"), []);
        let _ = only_call(&orders, "secret.list");
    }
    for (body, why) in [
        (refusal("secret_setup_incomplete"), Why::NotReady),
        (refusal("store_error"), Why::NotNow),
    ] {
        let (mut all, _, _, call) = begun();
        ends(&mut all, &call, &body);
        assert_eq!(form(&all).saving, Saving::Waits(why));
        assert_eq!(all.orders(), [], "the bytes stay");
    }
}

/// No vault 0.7.0 recording of `secret.deposit` refusing because sharing is switched off is available yet.
#[test]
fn a_permanent_sync_setting_refusal_does_not_keep_bytes_to_try_again() {
    let (mut all, _, id, call) = begun();
    let no = answer(
        json!({"error": {"code": "sync_not_ready", "class": "permanent",
        "reason": "secrets_sync_off", "message": "Turn on secret sharing."}}),
    );
    ends(&mut all, &call, &no);
    assert_eq!(
        form(&all).saving,
        Saving::Editing(Some(Why::SyncDisabled {
            message: Some("Turn on secret sharing.".into()),
        }))
    );
    assert!(all.orders().contains(&Order::Forget(id.clone())));
    all.try_again(&id, NOW);
    assert!(calls(&all.orders(), "secret.deposit").is_empty());

    let (mut all, _, id, call) = begun();
    let no = answer(
        json!({"error": {"code": "sync_not_ready", "class": "transient",
        "reason": "secrets_sync_off", "message": "Turn on secret sharing."}}),
    );
    ends(&mut all, &call, &no);
    assert_eq!(form(&all).saving, Saving::Waits(Why::SyncOff));
    all.try_again(&id, NOW);
    assert_eq!(
        only_call(&all.orders(), "secret.deposit").params,
        call.params
    );
}

#[test]
fn the_name_that_was_taken_meanwhile_can_be_changed() {
    let (mut all, sheet, _, call) = begun();
    ends(&mut all, &call, &refusal("name_exists"));
    let _ = all.orders();
    all.edit(sheet, Edit::Name("map-api-2".into()));
    types(&mut all, sheet, Field::Key, KEY);
    assert_eq!(form(&all).saving, Saving::Editing(None));
    all.save(sheet, [7; 10], NOW);
    let (new, _) = to_seal(&mut all, 0);
    // Another saving is another deposit to the vault.
    assert_ne!(&*new.0, "01HF7YAT000000000000000001");
}

/// Until the seal is made, a failure costs nothing: the key stays in its field.
#[test]
fn before_the_seal_the_value_stays() {
    for end in [
        End::NotKnown,
        End::Refused("module_warming"),
        End::Answer(&refusal("secret_setup_incomplete")),
        End::Answer(&keys(1)),
    ] {
        let mut all = opened(2, &github(&[], &[]));
        let sheet = filled(&mut all, "map-api");
        all.save(sheet, FIRST, NOW);
        let call = only_call(&all.orders(), "secret.deposit_keys");
        all.ended(call.id, end, clocks(NOW));
        let page = form(&all);
        assert!(matches!(page.saving, Saving::Editing(Some(_))), "{end:?}");
        assert!(page.sealed[0].is_filled && page.can_save, "{end:?}");
        assert_eq!(all.orders(), [], "{end:?}");
    }
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    let (id, to_seal) = to_seal(&mut all, 0);
    let refused = seals(&to_seal, Values::Key(typed("too short")));
    let trouble = ValueTrouble::TooShort { least: 16 };
    assert_eq!(refused, Err(CantSeal::Field(Field::Key, trouble)));
    all.sealed(&id, refused, NOW);
    assert_eq!(
        form(&all).saving,
        Saving::Editing(Some(Why::Unusable(Some(trouble))))
    );
    assert_eq!(all.orders(), []);
}

#[test]
fn one_saving_has_one_seal() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    all.save(sheet, [8; 10], NOW);
    let (id, to_seal) = to_seal(&mut all, 0);
    let sealed = || seals(&to_seal, Values::Key(typed(KEY)));
    all.sealed(&id, sealed(), NOW);
    assert_eq!(all.orders().len(), 2);
    all.sealed(&id, sealed(), NOW);
    assert_eq!(all.orders(), []);
    // It isn't sent before it's written down, and not at all if it can't be.
    all.kept(&id, false, NOW);
    assert_eq!(all.orders(), [Order::Forget(id)]);
    assert_eq!(form(&all).saving, Saving::Editing(Some(Why::NotWritten)));
}

/// Whoever closes the form before the seal has saved nothing, and whoever closes it afterwards finds a line on the page.
#[test]
fn a_closed_form_forgets_what_is_not_sealed() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    let (id, to_seal) = to_seal(&mut all, 0);
    all.dismiss(sheet);
    assert_eq!(all.orders(), [Order::Wipe]);
    all.sealed(&id, seals(&to_seal, Values::Key(typed(KEY))), NOW);
    assert_eq!(all.orders(), []);
    assert!(all.page(NOW).saving.is_empty());

    let (mut all, sheet, id, call) = begun();
    all.dismiss(sheet);
    assert_eq!(all.page(NOW).saving[0].id, id);
    // Its name is taken while it's under way.
    let other = all.open_form().unwrap();
    all.edit(other, Edit::Name("map-api".into()));
    let taken = Some(TextTrouble::Name(NameTrouble::Taken));
    assert_eq!(form(&all).name.trouble, taken);
    ends(&mut all, &call, &refusal("name_exists"));
    assert_eq!(ended(&all), [Ended::SavingRefused(Why::NameTaken)]);
    assert_eq!(form(&all).id, other);
}

#[test]
fn a_locked_phone_leaves_the_form_without_the_value() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "map-api");
    all.save(sheet, FIRST, NOW);
    let call = only_call(&all.orders(), "secret.deposit_keys");
    all.wiped();
    let page = form(&all);
    assert_eq!(
        (&*page.name.text, page.sealed[0].is_filled),
        ("map-api", false)
    );
    assert_eq!(page.saving, Saving::Editing(None));
    ends(&mut all, &call, &keys(0));
    assert_eq!(all.orders(), []);
}

#[test]
fn a_service_key_file_keeps_its_last_line_break() {
    let mut all = paired(1);
    let sheet = all
        .open_service(&key(0), "test_service", "install:one")
        .unwrap();
    let describe = only_call(&all.orders(), "connect.describe");
    ends(
        &mut all,
        &describe,
        &answer(json!({"providers": {"test_service": {
            "display_name": "Test Service", "mode": "key", "fields": [{"name": "private_key", "kind": "file", "max_bytes": 4096}],
        }}})),
    );
    let field = service(&all).sealed[0].field.clone();
    let value = "line one\r\nline two\n";
    types(&mut all, sheet, field.clone(), value);
    let Field::Part(part) = field else {
        panic!("a field of the service")
    };
    let (_, call) = saves(
        &mut all,
        sheet,
        Values::Fields(vec![(part, typed(value))]),
        0,
    );
    let made = params(&call);
    let bound_to = json!({
        "connect_ref": "install:one", "deposit_id": made["deposit_id"], "member_id": vault(0), "provider": "test_service",
    });
    assert_eq!(
        opens(&made, "ck-key-deposit/v1", bound_to.to_string().as_bytes()),
        Some(br#"{"private_key":"line one\r\nline two\n"}"#.to_vec())
    );
}

#[test]
fn a_service_says_its_fields_and_its_note() {
    let mut all = paired(1);
    let sheet = all.open_service(&key(0), "google", "install:one").unwrap();
    let call = only_call(&all.orders(), "connect.describe");
    assert_eq!(params(&call), json!({"providers": ["google"]}));
    ends(&mut all, &call, &crate::recorded::about_the_services());
    let about = service(&all).about.unwrap();
    assert_eq!(&*about.name, "Google AI Studio (API Key)");
    let page = "https://aistudio.google.com/apikey";
    assert_eq!(about.key_page.as_deref(), Some(page));
    assert!(about.note.is_some());
    assert!(!service(&all).sealed[0].is_plain);
    all.save(sheet, FIRST, NOW);
    assert_eq!(all.orders(), [], "nothing is typed yet");

    let several = answer(json!({"providers": {"appstoreconnect": {
        "display_name": "App Store Connect", "mode": "key", "connected": false,
        "fields": [
            {"name": "issuer_id", "label": "Issuer ID", "kind": "text", "max_bytes": 36},
            {"name": "private_key", "label": "Private key (.p8)", "kind": "file", "max_bytes": 4096},
            {"name": "token", "kind": "secret"},
            {"name": "other", "kind": "future_format"},
        ],
    }}}));
    let sheet = all
        .open_service(&key(0), "appstoreconnect", "install:two")
        .unwrap();
    let call = only_call(&all.orders(), "connect.describe");
    ends(&mut all, &call, &several);
    let page = service(&all);
    assert_eq!(page.about.unwrap().note, None);
    assert_eq!(page.sealed[1].label, Some(text("Private key (.p8)")));
    assert_eq!(
        page.sealed
            .iter()
            .map(|one| (one.is_a_file, one.is_plain))
            .collect::<Vec<_>>(),
        [(false, true), (true, false), (false, false), (false, false)]
    );
    types(
        &mut all,
        sheet,
        page.sealed[0].field.clone(),
        &"0".repeat(37),
    );
    let trouble = Some(ValueTrouble::TooLong { most: 36 });
    assert_eq!(service(&all).sealed[0].trouble, trouble);
    assert!(!service(&all).can_save);

    // One that signs in by itself has no key, and one that the vault doesn't know has none either.
    for about in [
        json!({"unknown": true}),
        json!({"display_name": "Ada", "mode": "browser", "connected": false}),
    ] {
        let mut all = paired(1);
        let _ = all.open_service(&key(0), "other", "install:one").unwrap();
        let call = only_call(&all.orders(), "connect.describe");
        ends(
            &mut all,
            &call,
            &answer(json!({"providers": {"other": about}})),
        );
        assert_eq!(service(&all).trouble, Some(Why::NoSuchService));
    }
}

/// The key of a service goes to the vault of the automation's own computer, wherever the page of the secrets is.
#[test]
fn a_service_belongs_to_its_computer() {
    let mut all = opened(2, &github(&[], &[]));
    let sheet = all.open_service(&key(1), "openai", "install:one").unwrap();
    let call = only_call(&all.orders(), "connect.describe");
    ends(&mut all, &call, &crate::recorded::about_the_services());
    let field = service(&all).sealed[0].field.clone();
    types(&mut all, sheet, field.clone(), " \tsk-any\n ");
    all.close();
    let Field::Part(part) = field else {
        panic!("a field of the service");
    };
    let values = Values::Fields(vec![(part, typed(" \tsk-any\n "))]);
    let (_, call) = saves(&mut all, sheet, values, 1);
    assert_eq!((&call.computer, call.operation), (&key(1), "key.deposit"));
    let made = params(&call);
    let bound_to = json!({
        "connect_ref": "install:one", "deposit_id": made["deposit_id"], "member_id": vault(1), "provider": "openai",
    });
    // The vault trims it. The phone seals what was typed.
    let plain = json!({"key": " \tsk-any\n "}).to_string().into_bytes();
    assert_eq!(
        opens(&made, "ck-key-deposit/v1", bound_to.to_string().as_bytes()),
        Some(plain)
    );
    assert_eq!(
        opens(&made, SECRET_INFO, bound_to.to_string().as_bytes()),
        None
    );
    ends(
        &mut all,
        &call,
        &answer(json!({"id": "apikey:openai", "incarnation": incarnation(3)})),
    );
    assert!(service(&all).is_saved);
}

/// No vault 0.7.0 recording of `connect.describe` with `media_choice` is available yet.
#[test]
fn the_service_form_warns_about_media_only_when_the_vault_says_so() {
    for (choice, expected) in [
        (Some(json!(true)), true),
        (Some(json!(false)), false),
        (Some(json!("true")), false),
        (Some(json!(null)), false),
        (None, false),
    ] {
        let mut all = opened(1, &github(&[], &[]));
        all.open_service(&key(0), "openai", "install:one").unwrap();
        let call = only_call(&all.orders(), "connect.describe");
        let mut row = json!({"mode": "key", "display_name": "OpenAI"});
        if let Some(choice) = choice {
            row["media_choice"] = choice;
        }
        ends(
            &mut all,
            &call,
            &answer(json!({"providers": {"openai": row}})),
        );
        assert_eq!(service(&all).about.unwrap().media_choice, expected, "{row}");
    }
}
