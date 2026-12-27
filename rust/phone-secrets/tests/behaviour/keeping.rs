//! Keeping a secret on one computer only, and sharing it again.

use crate::{recorded::sample, support::*};

const KEEPS: &str = "manage.secret_set_this_computer_only";

fn items(all: &[(char, i64)]) -> Value {
    let one = |(digit, version): &(char, i64)| json!({"item_id": digit.to_string().repeat(32), "version": version});
    all.iter().map(one).collect()
}

/// A row with these versions, as the vault with this life of it lists it.
fn synced(name: &str, life: u64, versions: &[(char, i64)]) -> Value {
    let more = json!({"incarnation": incarnation(life), "sync": {"items": items(versions)}});
    with(secret(name), more)
}

fn only_there(name: &str, life: u64) -> Value {
    let more = json!({"incarnation": incarnation(life), "this_computer_only": true});
    with(secret(name), more)
}

/// Every list that is asked for comes, each from its own computer. Returns the other orders.
fn hears(all: &mut Secrets, lists: &[&[Value]]) -> Vec<Order> {
    let (read, rest): (Vec<Order>, Vec<Order>) = (all.orders().into_iter())
        .partition(|order| matches!(order, Order::Ask(call) if call.operation == "secret.list"));
    for call in calls(&read, "secret.list") {
        let index = (0..3).find(|index| key(*index) == call.computer).unwrap();
        ends(all, &call, &list(lists[index], &[]));
    }
    rest
}

/// The page is open and lives from the first computer. All of them share their permissions, and each has this list.
fn on(lists: &[&[Value]]) -> Secrets {
    let mut all = paired(lists.len());
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        ends(&mut all, &call, &shared_home());
    }
    let _ = hears(&mut all, lists);
    all
}

fn cards_of(all: &Secrets, name: &str) -> Vec<Card> {
    let mut cards = shown(all).cards;
    cards.retain(|card| *card.key.name == *name);
    cards
}

/// The card from the list of this computer.
fn card_at(all: &Secrets, name: &str, index: usize) -> Card {
    let mut cards = cards_of(all, name).into_iter();
    (cards.find(|card| card.key.vault == key(index))).expect("the card")
}

fn question(all: &Secrets) -> KeepQuestion {
    match all.sheet() {
        Some(Sheet::Keep(question)) => question,
        other => panic!("no question: {other:?}"),
    }
}

fn state(all: &Secrets, index: usize) -> ChoiceState {
    question(all).computers[index].state.clone()
}

fn how_far(card: &Card) -> Option<(At, HowFar)> {
    let change = card.keeping.change.clone()?;
    Some((change.computer, change.how_far))
}

/// The one call that keeps or shares a secret.
fn the_change(all: &mut Secrets) -> Call {
    only_call(&all.orders(), KEEPS)
}

fn said(only: bool) -> Vec<u8> {
    answer(json!({"this_computer_only": only}))
}

const V1: [(char, i64); 1] = [('a', 1)];

#[test]
fn waiting_for_the_first_read_does_not_make_a_refresh_block_actions() {
    let mut all = paired(2);
    let mut first = computer(0);
    first.keeps_alone = Some(false);
    all.set_computers(vec![first, computer(1)], NOW);
    all.open(NOW);
    let homes = calls(&all.orders(), "secret.home");
    let one = |index| {
        homes
            .iter()
            .find(|call| call.computer == key(index))
            .unwrap()
    };
    ends(&mut all, one(0), &shared_home());
    let mine = [synced("map", 1, &V1)];
    has_list(&mut all, &list(&mine, &[]));
    let card = card_at(&all, "map", 0);
    assert_eq!(card.keeping.offers, KeepOffer::KeepOn(at(1)));
    assert_eq!(card.keeping.works, Err(ChangeBlocked::Reading));
    assert_eq!(card.delete, Delete::Offered);

    ends(&mut all, one(1), &shared_home());
    assert_eq!(card_at(&all, "map", 0).keeping.works, Ok(()));
    all.open(NOW);
    assert!(all.page(NOW).is_reading);
    let card = card_at(&all, "map", 0);
    assert_eq!(card.keeping.works, Ok(()));
    assert_eq!(card.delete, Delete::Offered);
}

/// The page comes from one computer out of several, and the person doesn't know which. So they name the one that keeps the secret, and
/// what goes out is that one's own row.
#[test]
fn the_named_computer_is_asked_with_its_own_row() {
    let versions = [('b', 4), ('a', 1)];
    let (first, second) = ([synced("map", 1, &versions)], [synced("map", 2, &versions)]);
    let mut all = on(&[&first, &second]);
    let shared = card(&all, "map");
    assert_eq!(
        (&shared.keeping.offers, shared.keeping.works),
        (&KeepOffer::Choose, Ok(()))
    );
    let sheet = all.press_keep(&shared.key).unwrap();
    let choice = |index, is_picked, state| KeepChoice {
        computer: at(index),
        is_picked,
        state,
    };
    assert_eq!(
        question(&all).computers,
        [
            choice(0, false, ChoiceState::Free),
            choice(1, false, ChoiceState::Free),
        ]
    );
    // Nothing is picked, and so nothing can go out.
    assert!(!question(&all).can_keep && all.orders().is_empty());
    for index in 0..2 {
        all.keep_picked(sheet, &key(index));
    }
    assert_eq!(all.orders(), []);

    all.pick(sheet, &key(1));
    assert_eq!(
        (state(&all, 1), question(&all).can_keep),
        (ChoiceState::Checking, false)
    );
    all.keep_picked(sheet, &key(1));
    // Picking it once more doesn't ask twice.
    all.pick(sheet, &key(1));
    let ask = only_call(&all.orders(), "secret.list");
    assert_eq!(ask.computer, key(1));
    ends(&mut all, &ask, &list(&second, &[]));
    assert_eq!(
        (state(&all, 1), question(&all).can_keep),
        (ChoiceState::Ready, true)
    );
    // The button had another name when it was tapped.
    all.keep_picked(sheet, &key(0));
    assert_eq!(all.orders(), []);
    all.keep_picked(sheet, &key(1));
    all.keep_picked(sheet, &key(1));
    assert_eq!(all.sheet(), None);
    let call = the_change(&mut all);
    assert_eq!(call.computer, key(1));
    let named = items(&[('a', 1), ('b', 4)]);
    assert_eq!(
        params(&call),
        json!({
            "name": "map", "incarnation": incarnation(2), "this_computer_only": true, "items": named,
        })
    );
    let now = card_at(&all, "map", 0);
    let under_way = |waits_for_person| Some((at(1), HowFar::UnderWay { waits_for_person }));
    assert_eq!(how_far(&now), under_way(false));
    assert_eq!(now.keeping.works, Err(ChangeBlocked::Keeping));
    assert_eq!(now.delete, Delete::NotNow(ChangeBlocked::Keeping));
    all.asks_person(&key(1), true);
    assert_eq!(how_far(&card_at(&all, "map", 0)), under_way(true));

    ends(&mut all, &call, &said(true));
    assert_eq!(ended(&all), [Ended::KeptOnOne(KeepEnd::Done)]);
    // Both lists are read anew: that of the computer, and that of the page. The first one hasn't heard of it.
    let _ = hears(&mut all, &[&first, &[only_there("map", 2)]]);
    let old = card_at(&all, "map", 0);
    assert_eq!(how_far(&old), Some((at(1), HowFar::NotHeardHere)));
    assert_eq!(old.keeping.works, Err(ChangeBlocked::Keeping));
    assert_eq!(old.delete, Delete::NotNow(ChangeBlocked::Keeping));
    assert_eq!(
        (all.press_keep(&old.key), all.press_delete(&old.key)),
        (None, None)
    );
    let kept = card_at(&all, "map", 1);
    assert_eq!(kept.only_on, Some(at(1)));
    assert_eq!(
        (kept.keeping.offers, kept.delete),
        (KeepOffer::Share, Delete::Offered)
    );
    // Now it has.
    looks_again(&mut all, &list(&[], &[]));
    assert_eq!(cards_of(&all, "map").len(), 1);
    assert_eq!(card(&all, "map").only_on, Some(at(1)));
}

/// The computer whose list the page has needs no question: its row stands on the page.
#[test]
fn the_computer_of_the_page_is_asked_with_the_row_on_the_page() {
    let rows = [synced("map", 1, &V1)];
    let mut all = on(&[&rows, &[synced("map", 2, &V1)]]);
    let sheet = all.press_keep(&card(&all, "map").key).unwrap();
    all.pick(sheet, &key(0));
    assert!(question(&all).can_keep && all.orders().is_empty());
    all.keep_picked(sheet, &key(0));
    let call = the_change(&mut all);
    assert_eq!(
        (call.computer.clone(), &params(&call)["incarnation"]),
        (key(0), &json!(incarnation(1)))
    );
    ends(&mut all, &call, &said(true));
    assert_eq!(how_far(&card(&all, "map")), Some((at(0), HowFar::Done)));
    has_list(&mut all, &list(&[only_there("map", 1)], &[]));
    let kept = card(&all, "map");
    assert_eq!((how_far(&kept), kept.only_on), (None, Some(at(0))));

    // Sharing it again names no versions.
    all.share(&kept.key);
    let call = the_change(&mut all);
    let expected =
        json!({"name": "map", "incarnation": incarnation(1), "this_computer_only": false});
    assert_eq!((call.computer.clone(), params(&call)), (key(0), expected));
    all.share(&kept.key);
    assert_eq!(all.orders(), [], "one at a time");
    ends(&mut all, &call, &said(false));
    assert_eq!(ended(&all).last(), Some(&Ended::SharedAgain(KeepEnd::Done)));
}

/// The row of the picked computer says something else than the one on the page.
#[test]
fn nothing_goes_out_when_the_other_computer_has_something_else() {
    let conflict = json!({"sync_conflict": {"candidates": items(&[('a', 1), ('b', 1)])}});
    let broken = json!({"state": "corrupt"});
    let unclear = json!({"sync": {"items": "of tomorrow"}});
    for (theirs, why) in [
        (vec![], NotTheSame::Gone),
        (
            vec![json!({"name": "map", "kind": 5})],
            NotTheSame::CantBeRead,
        ),
        (vec![synced("map", 2, &[('a', 2)])], NotTheSame::Another),
        (
            vec![synced("map", 2, &[('a', 1), ('b', 1)])],
            NotTheSame::Another,
        ),
        (vec![secret("map")], NotTheSame::Another),
        (vec![only_there("map", 2)], NotTheSame::OnlyThereAlready),
        (
            vec![with(synced("map", 2, &V1), conflict)],
            NotTheSame::ChooseVersionFirst,
        ),
        (
            vec![with(synced("map", 2, &V1), broken)],
            NotTheSame::CantBeRead,
        ),
        (
            vec![with(synced("map", 2, &V1), unclear)],
            NotTheSame::CantBeRead,
        ),
    ] {
        let mut all = on(&[&[synced("map", 1, &V1)], &theirs]);
        let sheet = all.press_keep(&card_at(&all, "map", 0).key).unwrap();
        all.pick(sheet, &key(1));
        let _ = hears(&mut all, &[&[], &theirs]);
        assert_eq!(state(&all, 1), ChoiceState::NotTheSame(why), "{theirs:?}");
        assert!(!question(&all).can_keep);
        all.keep_picked(sheet, &key(1));
        assert_eq!(all.orders(), []);
        // Another one can still be picked.
        all.pick(sheet, &key(0));
        assert!(question(&all).can_keep);
    }
    // It doesn't answer, and is asked again at the next tap.
    let mut all = on(&[&[synced("map", 1, &V1)], &[]]);
    let sheet = all.press_keep(&card(&all, "map").key).unwrap();
    all.pick(sheet, &key(1));
    let ask = only_call(&all.orders(), "secret.list");
    all.ended(ask.id, End::NotKnown, clocks(NOW));
    assert_eq!(state(&all, 1), ChoiceState::NoList(Why::NoAnswer));
    all.pick(sheet, &key(1));
    assert_eq!(calls(&all.orders(), "secret.list").len(), 1);
    // A secret that never left its computer is no other one's, whatever they have under its name.
    let rows = [secret("map")];
    let mut all = on(&[&rows, &rows]);
    let sheet = all.press_keep(&card(&all, "map").key).unwrap();
    all.pick(sheet, &key(1));
    let _ = hears(&mut all, &[&rows, &rows]);
    assert_eq!(state(&all, 1), ChoiceState::NotTheSame(NotTheSame::Another));
    all.pick(sheet, &key(0));
    all.keep_picked(sheet, &key(0));
    let sent = params(&the_change(&mut all));
    assert_eq!(
        sent,
        json!({"name": "map", "incarnation": incarnation(1), "this_computer_only": true})
    );
}

#[test]
fn the_button_goes_pale_with_its_computer() {
    let rows = [synced("map", 1, &V1)];
    let mut all = on(&[&rows, &rows, &rows]);
    all.session(&key(2), false, NOW);
    let sheet = all.press_keep(&card(&all, "map").key).unwrap();
    assert_eq!(state(&all, 2), ChoiceState::NotConnected);
    all.pick(sheet, &key(2));
    assert!(!question(&all).computers[2].is_picked);
    all.pick(sheet, &key(1));
    let _ = hears(&mut all, &[&rows, &rows, &rows]);
    assert!(question(&all).can_keep);
    all.session(&key(1), false, NOW);
    assert_eq!(
        (state(&all, 1), question(&all).can_keep),
        (ChoiceState::NotConnected, false)
    );
    all.keep_picked(sheet, &key(1));
    assert_eq!(calls(&all.orders(), KEEPS), []);
    // It's there again, and its row may be another one by now.
    all.session(&key(1), true, NOW);
    let _ = hears(&mut all, &[&rows, &[], &rows]);
    assert_eq!(state(&all, 1), ChoiceState::NotTheSame(NotTheSame::Gone));
    // It isn't paired any more.
    all.set_computers(vec![computer(0), computer(2)], NOW);
    assert!(question(&all).computers.iter().all(|one| !one.is_picked));
}

/// The sheet belongs to the row that it was opened from.
#[test]
fn the_sheet_ends_with_its_row() {
    let row = synced("map", 1, &V1);
    for after in [
        vec![],
        vec![synced("map", 1, &[('a', 2)])],
        vec![synced("map", 3, &V1)],
        vec![only_there("map", 1)],
        vec![with(row.clone(), json!({"state": "corrupt"}))],
    ] {
        let rows = [row.clone()];
        let mut all = on(&[&rows, &rows]);
        let sheet = all.press_keep(&card(&all, "map").key).unwrap();
        all.pick(sheet, &key(1));
        let _ = hears(&mut all, &[&rows, &rows]);
        looks_again(&mut all, &list(&after, &[]));
        assert_eq!(all.sheet(), None, "{after:?}");
        assert_eq!(ended(&all), [Ended::KeptOnOne(KeepEnd::RowChanged)]);
        all.keep_picked(sheet, &key(1));
        assert_eq!(calls(&all.orders(), KEEPS), []);
    }
    // And with the vault that the page lives from.
    let rows = [row];
    let mut all = on(&[&rows, &rows]);
    all.press_keep(&card(&all, "map").key).unwrap();
    all.session(&key(0), false, NOW);
    all.open(NOW);
    let orders = all.orders();
    let of_first = calls(&orders, "secret.home")
        .into_iter()
        .chain(calls(&orders, "secret.list"));
    for call in of_first.filter(|call| call.computer == key(0)) {
        all.ended(call.id, End::NotSent, clocks(NOW));
    }
    assert_eq!(
        all.page(NOW).kept,
        Kept::At {
            computer: at(1),
            everywhere: true
        }
    );
    assert_eq!(all.sheet(), None);
}

#[test]
fn a_card_offers_only_what_can_be_done() {
    let able = |index: usize, keeps_alone| Computer {
        keeps_alone,
        ..computer(index)
    };
    let plain = synced("map", 1, &V1);
    let conflict = json!({"sync_conflict": {"candidates": items(&[('a', 1), ('b', 1)])}});
    let sudo = json!({"kind": "local_program", "program": "sudo", "targets": [{"user": "root"}]});
    let offers = |row: &Value, second: Option<bool>| {
        let rows = [row.clone()];
        let mut all = on(&[&rows, &rows]);
        all.set_computers(vec![computer(0), able(1, second)], NOW);
        card_at(&all, "map", 0).keeping
    };
    let nothing = Keeping {
        offers: KeepOffer::Nothing,
        works: Err(ChangeBlocked::NotOffered),
        change: None,
    };
    // Only one can do it, so its name stands on the button at once. The other one may still turn out to.
    assert_eq!(offers(&plain, Some(false)).offers, KeepOffer::KeepOn(at(0)));
    assert_eq!(offers(&plain, None).offers, KeepOffer::Choose);
    let choose_first = Keeping {
        offers: KeepOffer::ChooseVersionFirst,
        works: Err(ChangeBlocked::ChooseVersionFirst),
        ..nothing.clone()
    };
    assert_eq!(
        offers(&with(plain.clone(), conflict), Some(true)),
        choose_first
    );
    for more in [
        json!({"state": "corrupt"}),
        sudo,
        json!({"sync": {"items": []}}),
        json!({"sync": 7}),
    ] {
        assert_eq!(offers(&with(plain.clone(), more), Some(true)), nothing);
    }
    let only = only_there("map", 1);
    assert_eq!(offers(&only, Some(true)).offers, KeepOffer::Share);
    assert_eq!(
        offers(&with(only, json!({"state": "corrupt"})), Some(true)),
        nothing
    );

    // Older vaults have one home, and only that one can keep it. One that can't do it at all offers nothing.
    for (can, expected) in [
        (Some(true), KeepOffer::KeepOn(at(0))),
        (Some(false), KeepOffer::Nothing),
        (None, KeepOffer::Nothing),
    ] {
        let mut all = paired(2);
        all.set_computers(vec![able(0, can), computer(1)], NOW);
        all.open(NOW);
        let homes = calls(&all.orders(), "secret.home");
        let own = json!({"home": true, "home_member_id": null});
        ends(&mut all, &homes[0], &answer(own));
        let other = json!({"home": false, "home_member_id": vault(0)});
        ends(&mut all, &homes[1], &answer(other));
        let body = answer(json!({"secrets": [plain.clone()]}));
        has_list(&mut all, &body);
        assert_eq!(card(&all, "map").keeping.offers, expected);
        // Nor is the list of the other one read: it would only be this one again.
        assert_eq!(all.orders(), []);
    }
}

/// The vault of the page is too old for it, and one other computer can do it. Its row is looked at before anything leaves.
#[test]
fn without_a_sheet_the_other_computer_is_asked_for_its_row_first() {
    let start = |theirs: &[Value]| {
        let mut all = on(&[&[synced("map", 1, &V1)], theirs]);
        all.set_computers(
            vec![
                Computer {
                    keeps_alone: Some(false),
                    ..computer(0)
                },
                computer(1),
            ],
            NOW,
        );
        let card = card_at(&all, "map", 0);
        assert_eq!(card.keeping.offers, KeepOffer::KeepOn(at(1)));
        // The button had another name.
        all.keep_on(&card.key, &key(0));
        assert_eq!((all.press_keep(&card.key), all.orders()), (None, vec![]));
        all.keep_on(&card.key, &key(1));
        all.keep_on(&card.key, &key(1));
        assert_eq!(
            how_far(&card_at(&all, "map", 0)),
            Some((at(1), HowFar::Checking))
        );
        all
    };
    let theirs = [synced("map", 2, &V1)];
    let mut all = start(&theirs);
    let _ = hears(&mut all, &[&[], &theirs]);
    let call = the_change(&mut all);
    assert_eq!(
        (call.computer.clone(), &params(&call)["incarnation"]),
        (key(1), &json!(incarnation(2)))
    );

    let theirs = [synced("map", 2, &[('a', 2)])];
    let mut all = start(&theirs);
    assert_eq!(hears(&mut all, &[&[], &theirs]), []);
    assert_eq!(
        ended(&all),
        [Ended::KeptOnOne(KeepEnd::NotTheSame(NotTheSame::Another))]
    );
    assert_eq!(how_far(&card_at(&all, "map", 0)), None);

    let mut all = start(&theirs);
    let ask = only_call(&all.orders(), "secret.list");
    all.ended(ask.id, End::NotSent, clocks(NOW));
    assert_eq!(
        ended(&all),
        [Ended::KeptOnOne(KeepEnd::NotDone(Why::NotReached))]
    );
}

/// A second one could ask the person twice, so the list of the computer decides after a lost answer.
#[test]
fn a_list_of_that_computer_decides_after_a_lost_answer() {
    let mine = [synced("map", 1, &V1)];
    let mut broken = json!({"name": "map"});
    broken["kind"] = json!(5);
    for (after, end) in [
        (vec![only_there("map", 2)], KeepEnd::Done),
        (
            vec![synced("map", 2, &V1)],
            KeepEnd::NotConfirmedStillAsBefore,
        ),
        (vec![only_there("map", 5)], KeepEnd::RowChanged),
        (vec![], KeepEnd::Gone),
        (vec![broken], KeepEnd::NotKnown),
    ] {
        let mut all = on(&[&mine, &[synced("map", 2, &V1)]]);
        let sheet = all.press_keep(&card(&all, "map").key).unwrap();
        all.pick(sheet, &key(1));
        let _ = hears(&mut all, &[&mine, &[synced("map", 2, &V1)]]);
        all.keep_picked(sheet, &key(1));
        let call = the_change(&mut all);
        // This one was asked for before the end, and says nothing about it.
        all.open(NOW);
        let early = calls(&all.orders(), "secret.list");
        all.ended(call.id, End::NotKnown, clocks(NOW));
        assert_eq!(
            how_far(&card_at(&all, "map", 0)),
            Some((at(1), HowFar::NotKnown))
        );
        for ask in early {
            let is_first = ask.computer == key(0);
            ends(
                &mut all,
                &ask,
                &list(if is_first { &mine } else { &after }, &[]),
            );
        }
        assert_eq!(ended(&all), []);
        assert_eq!(all.press_keep(&card_at(&all, "map", 0).key), None);
        // It doesn't answer, and is asked again as soon as it's there.
        let late = calls(&all.orders(), "secret.list");
        let late = late.iter().find(|ask| ask.computer == key(1)).unwrap();
        all.ended(late.id, End::NotKnown, clocks(NOW));
        assert_eq!(
            how_far(&card_at(&all, "map", 0)),
            Some((at(1), HowFar::NotKnown))
        );
        all.session(&key(1), false, NOW);
        all.session(&key(1), true, NOW);
        let _ = hears(&mut all, &[&mine, &after]);
        assert_eq!(ended(&all), [Ended::KeptOnOne(end.clone())], "{after:?}");
        let is_done = end == KeepEnd::Done;
        let old = card_at(&all, "map", 0);
        assert_eq!(how_far(&old).is_some(), is_done);
        assert_eq!(old.keeping.works.is_ok(), !is_done);
    }
}

/// The vault's own sentence.
const SYNC_IS_OFF: &str = "Sync of saved keys is off on this computer.";

/// The answers of both directions, each to a request that this crate makes.
#[test]
fn every_recorded_answer_is_understood() {
    let sample = sample("manage-this-computer-only-v1/samples.json");
    let cases = &sample["ops"][KEEPS];
    // The recorded incarnation is only a word for one that was drawn at random.
    let life = |request: &Value| {
        let mut request = request.clone();
        if request["incarnation"] == "<incarnation>" {
            request["incarnation"] = json!(incarnation(7));
        }
        request
    };
    let start = |request: &Value| {
        let name = request["name"].as_str().unwrap();
        let more = json!({"incarnation": request["incarnation"]});
        let mut row = with(secret(name), more);
        if request["this_computer_only"] == false {
            row["this_computer_only"] = json!(true);
        } else if request.get("items").is_some() {
            row["sync"] = json!({"items": request["items"]});
        }
        let mut all = opened(1, &list(&[row], &[]));
        let key_of = card(&all, name).key;
        match request["this_computer_only"] == true {
            true => all.keep_on(&key_of, &key(0)),
            false => all.share(&key_of),
        }
        let call = the_change(&mut all);
        assert_eq!(params(&call), *request);
        (all, call)
    };
    let mut seen = 0;
    for (case, recorded) in cases["success"].as_object().unwrap() {
        let request = life(&recorded["request"]["params"]);
        assert_eq!(recorded["request"]["method"], KEEPS);
        let (mut all, call) = start(&request);
        ends(
            &mut all,
            &call,
            recorded["reply"]["body"].to_string().as_bytes(),
        );
        let end = match request["this_computer_only"] == true {
            true => Ended::KeptOnOne(KeepEnd::Done),
            false => Ended::SharedAgain(KeepEnd::Done),
        };
        assert_eq!(ended(&all), [end], "{case}");
        // The answer for the other direction isn't one.
        let (mut all, call) = start(&request);
        ends(
            &mut all,
            &call,
            &said(request["this_computer_only"] == false),
        );
        assert_eq!(ended(&all), []);
        let name = request["name"].as_str().unwrap();
        assert_eq!(how_far(&card(&all, name)), Some((at(0), HowFar::NotKnown)));
        seen += 1;
    }
    assert_eq!(seen, 7);
    for (case, recorded) in cases["refusals"].as_object().unwrap() {
        let mut request = life(&recorded["request"]["params"]);
        if request["this_computer_only"] == false {
            // This crate never names versions with "share".
            request.as_object_mut().unwrap().remove("items");
        }
        let has_versions = request.get("items").is_some();
        let (mut all, call) = start(&request);
        ends(
            &mut all,
            &call,
            recorded["reply"]["body"].to_string().as_bytes(),
        );
        let not_done = |why| KeepEnd::NotDone(why);
        let end = match case.split('.').next().unwrap() {
            "approval_declined" => not_done(Why::Declined),
            "approval_unavailable" => not_done(Why::NotAnswered),
            "invalid_params" => not_done(Why::Refused),
            "not_found" if !has_versions => KeepEnd::Gone,
            "not_found" | "reviewed_set" | "row_changed" | "statement_outdated" => {
                KeepEnd::RowChanged
            }
            "pairing_unavailable" | "store_error" => not_done(Why::NotNow),
            "phone_not_attested" => not_done(Why::NoChanges(NoChanges::NotAccepted)),
            "phone_not_registered" => not_done(Why::PhoneNotListed),
            "sync_conflict_unresolved" => not_done(Why::DifferentVersions),
            "sync_not_ready" => not_done(Why::SyncDisabled {
                message: Some(SYNC_IS_OFF.into()),
            }),
            "sync_update_needed" => not_done(Why::ComputerTooOld),
            "this_computer_only_not_applicable" => not_done(Why::NeverShared),
            other => panic!("{other} is new"),
        };
        let end = match request["this_computer_only"] == true {
            true => Ended::KeptOnOne(end),
            false => Ended::SharedAgain(end),
        };
        assert_eq!(ended(&all), [end], "{case}");
        // The list is read anew. Nothing is registered, and nothing goes out a second time.
        let orders = all.orders();
        let _ = only_call(&orders, "secret.list");
        assert_eq!(orders.len(), 1, "{case}: {orders:?}");
        seen += 1;
    }
    assert_eq!(seen, 7 + cases["refusals"].as_object().unwrap().len());
}

/// The lists before and after a delete, as the vault has recorded them. Only the signature is somebody else's.
#[test]
fn the_recorded_ways_of_a_synced_secret_are_understood() {
    let recorded = sample("phone-synced-change-v1.1/cases.json");
    let own = recorded["rig"]["vaults"]["desk"]["member_id"]
        .as_str()
        .unwrap();
    for (case, way) in recorded["cases"].as_object().unwrap() {
        let mut all = Secrets::new();
        all.set_computers(
            vec![Computer {
                vault: own.into(),
                ..computer(0)
            }],
            NOW,
        );
        all.session(&key(0), true, NOW);
        all.open(NOW);
        let call = only_call(&all.orders(), "secret.home");
        ends(&mut all, &call, &shared_home());
        let mut out = None;
        for step in way["steps"].as_array().unwrap() {
            let (request, reply) = (&step["request"], step["reply"].to_string());
            match request["method"].as_str().unwrap() {
                "secret.list" => {
                    has_list(&mut all, reply.as_bytes());
                    let Some(card) = cards_of(&all, "team-key").pop() else {
                        continue;
                    };
                    let row = &step["reply"]["result"]["secrets"][0];
                    let offers = match row.get("sync_conflict").is_some() {
                        true => KeepOffer::ChooseVersionFirst,
                        false => KeepOffer::KeepOn(at(0)),
                    };
                    assert_eq!(card.keeping.offers, offers, "{case}");
                    if card.keeping.works.is_ok() {
                        // It would name exactly the versions of this list, or none if there are none.
                        let mut other = opened(1, reply.as_bytes());
                        other.keep_on(&self::card(&other, "team-key").key, &key(0));
                        let sent = params(&the_change(&mut other));
                        let bare = |one: &Value| json!({"item_id": one["item_id"], "version": one["version"]});
                        let named = row.get("sync").map(|sync| -> Value {
                            sync["items"].as_array().unwrap().iter().map(bare).collect()
                        });
                        assert_eq!(sent.get("items"), named.as_ref(), "{case}");
                    }
                }
                "secret.delete" if request["params"]["name"].is_string() => {
                    if let Some(card) = cards_of(&all, "team-key").pop()
                        && all.press_delete(&card.key).is_some()
                    {
                        let call = only_call(&all.orders(), "secret.delete");
                        assert_eq!(params(&call), request["params"]);
                        ends(&mut all, &call, reply.as_bytes());
                        out = all.sheet();
                    }
                }
                _ => {
                    let Some(Sheet::Delete(question)) = out.take() else {
                        panic!("{case}: no question")
                    };
                    all.confirm(question.id);
                    let _ = all.orders();
                    all.signed(question.id, Ok(request["params"].to_string()));
                    let call = only_call(&all.orders(), "secret.delete");
                    ends(&mut all, &call, reply.as_bytes());
                }
            }
        }
        let expected = match &**case {
            "delete_granted" | "delete_granted_identical_copies" => Ended::Deleted,
            "delete_refused_two_versions" => Ended::NotDeleted(Why::DifferentVersions),
            // The answer names a set of versions that isn't the newest any more.
            _ => Ended::NotDeletedChanged,
        };
        assert_eq!(ended(&all).first(), Some(&expected), "{case}");
    }
}

// What is kept on another computer

#[test]
fn what_is_kept_elsewhere_has_a_card_of_its_own() {
    let shared = synced("map", 1, &V1);
    let theirs = [
        shared.clone(),
        only_there("vault-key", 2),
        secret("not-synced"),
    ];
    let mut all = on(&[std::slice::from_ref(&shared), &theirs]);
    let names: Vec<String> = shown(&all)
        .cards
        .iter()
        .map(|card| card.key.name.to_string())
        .collect();
    assert_eq!(
        names,
        ["map", "vault-key"],
        "everything else is the business of the page's own vault"
    );
    let kept = card(&all, "vault-key");
    assert_eq!(
        (kept.key.vault.clone(), kept.only_on.clone()),
        (key(1), Some(at(1)))
    );
    assert!(!kept.is_silent && kept.keeping.works.is_ok() && kept.delete == Delete::Offered);
    all.search("vault");
    assert_eq!(shown(&all).cards.len(), 1);
    all.search("");

    // A computer that has gone silent keeps its card, and nothing can be done with it.
    all.session(&key(1), false, NOW);
    let old = card(&all, "vault-key");
    assert!(old.is_silent);
    assert_eq!(old.keeping.works, Err(ChangeBlocked::NoAnswer));
    assert_eq!(old.delete, Delete::NotNow(ChangeBlocked::NoAnswer));
    all.share(&old.key);
    assert_eq!((all.press_delete(&old.key), all.orders()), (None, vec![]));
    all.session(&key(1), true, NOW);
    assert!(!card(&all, "vault-key").is_silent);

    // The same name with another value: two cards. The one of the page's own vault comes first.
    looks_again(
        &mut all,
        &list(&[shared, synced("vault-key", 3, &[('c', 1)])], &[]),
    );
    let both = cards_of(&all, "vault-key");
    let vaults: Vec<_> = both.iter().map(|card| card.key.vault.clone()).collect();
    assert_eq!(vaults, [key(0), key(1)]);
    assert_eq!(
        (both[0].only_on.clone(), both[1].only_on.clone()),
        (None, Some(at(1)))
    );

    // It goes with its computer.
    all.set_computers(vec![computer(0)], NOW);
    assert_eq!(cards_of(&all, "vault-key").len(), 1);
}

#[test]
fn the_page_never_waits_for_the_other_lists() {
    let mut all = paired(2);
    all.open(NOW);
    for call in calls(&all.orders(), "secret.home") {
        ends(&mut all, &call, &shared_home());
    }
    let asks = calls(&all.orders(), "secret.list");
    let of = |index: usize| asks.iter().find(|ask| ask.computer == key(index)).unwrap();
    ends(&mut all, of(0), &list(&[secret("map")], &[]));
    assert_eq!(shown(&all).cards.len(), 1);
    assert!(!all.page(NOW).is_reading);
    // One that fails says nothing, and costs the page nothing.
    all.ended(of(1).id, End::NotKnown, clocks(NOW));
    let page = all.page(NOW);
    assert_eq!((page.trouble, page.list.unwrap().cards.len()), (None, 1));
    // They are read again when the app comes back.
    all.open(NOW);
    let again = calls(&all.orders(), "secret.list");
    assert_eq!(again.iter().filter(|ask| ask.computer == key(1)).count(), 1);
}

/// Everything on such a card goes to the computer that has it.
#[test]
fn a_card_of_another_computer_belongs_to_that_computer() {
    let kept = with(
        only_there("vault-key", 2),
        json!({"fleet_grants": [grant('b', "live")]}),
    );
    let theirs = [kept.clone()];
    let mine = [secret("map")];
    let mut all = on(&[&mine, &theirs]);
    let shown = card(&all, "vault-key");

    all.share(&shown.key);
    let call = the_change(&mut all);
    assert_eq!(call.computer, key(1));
    ends(&mut all, &call, &refusal("sync_not_ready"));
    assert_eq!(
        ended(&all),
        [Ended::SharedAgain(KeepEnd::NotDone(Why::SyncOff))]
    );
    let _ = hears(&mut all, &[&mine, &theirs]);

    let sheet = all.press_revoke(&shown.here[0].key, NOW).unwrap();
    let Some(Sheet::Revoke(question)) = all.sheet() else {
        panic!("a question");
    };
    assert!(question.is_here && question.computer == Some(at(1)));
    all.confirm(sheet);
    let call = only_call(&all.orders(), "secret.revoke_grant");
    assert_eq!(call.computer, key(1));
    ends(&mut all, &call, &answer(json!({"outcome": "revoked"})));
    assert_eq!(card(&all, "vault-key").here[0].state, RowState::Removing);
    let theirs = [only_there("vault-key", 2)];
    let _ = hears(&mut all, &[&mine, &theirs]);
    assert_eq!(card(&all, "vault-key").here, []);

    all.press_delete(&shown.key).unwrap();
    let call = only_call(&all.orders(), "secret.delete");
    assert_eq!(
        (call.computer.clone(), params(&call)),
        (key(1), json!({"name": "vault-key"}))
    );
}

/// A line that says only that this computer has permissions for it would be the same thing twice.
#[test]
fn the_card_takes_the_place_of_the_line_about_its_computer() {
    let kept = [with(
        only_there("github", 2),
        json!({"fleet_grants": [grant('b', "live")]}),
    )];
    let elsewhere = |others: &[(usize, Vec<Value>)]| {
        let mut all = on(&[&[], &kept, &[]]);
        looks_again(&mut all, &list(&[], others));
        let list = shown(&all);
        assert_eq!(list.cards.len(), 1);
        list.elsewhere.len()
    };
    let line = |index| (index, vec![grant('b', "live")]);
    assert_eq!(elsewhere(&[line(1)]), 0);
    assert_eq!(elsewhere(&[line(2)]), 1);
    assert_eq!(elsewhere(&[line(1), line(2)]), 1);
}

/// A "share" that comes to nothing doesn't change that the others may not have heard of the "keep" yet.
#[test]
fn a_refused_share_leaves_it_kept() {
    let mine = [synced("map", 1, &V1)];
    let theirs = [only_there("map", 2)];
    let mut all = on(&[&mine, &[synced("map", 2, &V1)]]);
    let sheet = all.press_keep(&card(&all, "map").key).unwrap();
    all.pick(sheet, &key(1));
    let _ = hears(&mut all, &[&mine, &[synced("map", 2, &V1)]]);
    all.keep_picked(sheet, &key(1));
    let call = the_change(&mut all);
    ends(&mut all, &call, &said(true));
    let _ = hears(&mut all, &[&mine, &theirs]);
    all.share(&card_at(&all, "map", 1).key);
    let call = the_change(&mut all);
    let sharing = card_at(&all, "map", 1);
    assert_eq!(sharing.keeping.works, Err(ChangeBlocked::Sharing));
    assert_eq!(sharing.delete, Delete::NotNow(ChangeBlocked::Sharing));
    ends(&mut all, &call, &refusal("approval_declined"));
    let _ = hears(&mut all, &[&mine, &theirs]);
    assert_eq!(
        how_far(&card_at(&all, "map", 0)),
        Some((at(1), HowFar::NotHeardHere))
    );
    // Shared at last, and then every copy is one like before.
    all.share(&card_at(&all, "map", 1).key);
    let call = the_change(&mut all);
    ends(&mut all, &call, &said(false));
    let _ = hears(&mut all, &[&mine, &[synced("map", 2, &[('d', 1)])]]);
    assert_eq!(how_far(&card_at(&all, "map", 0)), None);
}
