//! The three sheets: a plan, how it's paid, and a version.

use crate::support::*;

fn offered() -> Vec<u8> {
    prices(
        "t1",
        &[price("openai", "plus", 20), price("openai", "pro", 100)],
    )
}

/// The page of `x` is open, and its plans are known.
fn with_plans(row: &Value) -> SignIns {
    let mut all = one_with(std::slice::from_ref(row));
    visited(&mut all, &place(0, "x"), &offered());
    all
}

fn seen(all: &SignIns) -> Seen {
    details(all, &place(0, "x")).seen
}

/// The sheet with the plans is open, and they were read again.
fn plans_open(row: &Value) -> (SignIns, SheetId) {
    let mut all = with_plans(row);
    let orders = all.open_plans(&seen(&all));
    assert_eq!(orders.asks[0].params, r#"{"provider_id":"openai"}"#);
    let _ = all.heard(the_prices_of(&orders), Came::Answer(&offered()), NOW);
    let sheet = all.sheet().expect("a sheet");
    assert!(sheet.can_choose, "{sheet:?}");
    (all, sheet.id)
}

fn over(all: &SignIns) -> Option<SheetOver> {
    match all.sheet().expect("a sheet").shows {
        SheetShows::Over(over) => Some(over),
        _ => None,
    }
}

fn why(all: &SignIns) -> NotDone {
    match change(all, &place(0, "x")) {
        Some(ChangeState::NotDone(why)) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_plan_leaves_only_after_the_plans_were_read_once_more() {
    let row = synced(api_key("x"), &[version("i", 1, 0)]);
    let (mut all, sheet) = plans_open(&row);
    assert_eq!(
        all.choose_plan(sheet, Some("gold")),
        Orders::default(),
        "it isn't on the sheet"
    );
    let orders = all.choose_plan(sheet, Some("pro"));
    assert!(orders.calls.is_empty());
    assert_eq!(all.sheet(), None);
    assert_eq!(
        change(&all, &place(0, "x")),
        Some(ChangeState::CheckingPrices)
    );
    assert_eq!(all.choose_plan(sheet, Some("pro")), Orders::default());
    let heard = all.heard(the_prices_of(&orders), Came::Answer(&offered()), NOW);
    let call = the_call(heard.orders);
    assert_eq!(
        (call.kind.operation(), call.kind.waits()),
        ("manage.set_plan", MINUTE / 2)
    );
    let sent = json!({"credential_id": "x", "incarnation": "born-x", "plan_tier": "pro", "items": [{"item_id": "i", "version": 1}]});
    assert_eq!(params(&call), sent);
    // The computer never asks who is there for this.
    all.asks_person(&key(0), true);
    let under_way = ChangeState::UnderWay {
        waits_for_person: false,
    };
    assert_eq!(change(&all, &place(0, "x")), Some(under_way));
    // The answer has to name the plan.
    let _ = all.ended(call.id, End::Answer(br#"{"plan_tier": "plus"}"#));
    assert_eq!(change(&all, &place(0, "x")), Some(ChangeState::NotKnown));
    let _ = all.ended(call.id, End::Answer(br#"{"plan_tier": "pro"}"#));
    assert_eq!(change(&all, &place(0, "x")), Some(ChangeState::Done));
}

#[test]
fn a_plan_stays_here_if_anything_has_changed_meanwhile() {
    let withdrawn = br#"{"code": "catalog_withdrawn", "message": "m"}"#;
    let others = prices(
        "t1",
        &[price("openai", "plus", 25), price("openai", "pro", 100)],
    );
    let another_trust = prices(
        "t2",
        &[price("openai", "plus", 20), price("openai", "pro", 100)],
    );
    let nobody_trusts =
        json!({"prices": [price("openai", "plus", 20), price("openai", "pro", 100)]}).to_string();
    for (came, expected) in [
        (Came::NoAnswer, NotDone::PricesNotChecked),
        (Came::Refused("unavailable"), NotDone::PricesNotChecked),
        (
            Came::Answer(br#"{"code": "unavailable", "message": "m"}"#),
            NotDone::PricesNotChecked,
        ),
        (Came::Answer(b"nonsense"), NotDone::PricesNotChecked),
        (
            Came::Answer(nobody_trusts.as_bytes()),
            NotDone::PricesNotChecked,
        ),
        (Came::Answer(&others), NotDone::PricesChanged),
        (Came::Answer(&another_trust), NotDone::PricesChanged),
        (Came::Refused("no_coverage"), NotDone::PricesChanged),
        (Came::Answer(withdrawn), NotDone::PricesWithdrawn),
        (Came::Refused("catalog_withdrawn"), NotDone::PricesWithdrawn),
    ] {
        let (mut all, sheet) = plans_open(&api_key("x"));
        let ask = the_prices_of(&all.choose_plan(sheet, Some("pro")));
        assert!(all.heard(ask, came, NOW).orders.calls.is_empty());
        assert_eq!(why(&all), expected);
    }
    // The row is another one when the prices come.
    let (mut all, sheet) = plans_open(&api_key("x"));
    let ask = the_prices_of(&all.choose_plan(sheet, Some("pro")));
    let _ = hears(&mut all, 0, &list(&[in_state(api_key("x"), "signed_out")]));
    assert_eq!(
        all.heard(ask, Came::Answer(&offered()), NOW).orders,
        Orders::default()
    );
    assert_eq!(why(&all), NotDone::RowChanged);
    // The computer has gone meanwhile.
    let (mut all, sheet) = plans_open(&api_key("x"));
    let ask = the_prices_of(&all.choose_plan(sheet, Some("pro")));
    let list = the_list_of(&all.comes_back(), 0);
    let _ = all.heard(list, Came::NoAnswer, NOW);
    assert_eq!(
        all.heard(ask, Came::Answer(&offered()), NOW).orders,
        Orders::default()
    );
    assert_eq!(why(&all), NotDone::NotReached);
}

#[test]
fn letting_the_vault_find_the_plan_needs_no_prices() {
    let row = with(
        api_key("x"),
        json!({"plan": {"tier": "plus", "name": "Plus", "source": "operator"}}),
    );
    let (mut all, sheet) = plans_open(&row);
    let SheetShows::Plans {
        plans,
        found,
        can_find,
    } = all.sheet().unwrap().shows
    else {
        panic!("plans")
    };
    assert_eq!((found, can_find), (None, true));
    let marks: Vec<_> = plans
        .iter()
        .map(|plan| (&*plan.tier, plan.current, plan.found))
        .collect();
    assert_eq!(marks, [("plus", true, false), ("pro", false, false)]);
    assert_eq!(
        all.choose_plan(sheet, Some("plus")),
        Orders::default(),
        "it has this one"
    );
    let call = the_call(all.choose_plan(sheet, None));
    // The vault refuses a call without the member.
    assert_eq!(
        params(&call),
        json!({"credential_id": "x", "incarnation": "born-x", "plan_tier": null})
    );
    let _ = all.ended(call.id, End::Answer(br#"{"plan_tier": null}"#));
    assert_eq!(change(&all, &place(0, "x")), Some(ChangeState::Done));

    let row = with(
        api_key("x"),
        json!({"plan": {"tier": "plus", "source": "detected"}}),
    );
    let (mut all, sheet) = plans_open(&row);
    let SheetShows::Plans {
        found, can_find, ..
    } = all.sheet().unwrap().shows
    else {
        panic!("plans")
    };
    assert_eq!((found.as_deref(), can_find), (Some("Plan plus"), false));
    assert_eq!(all.choose_plan(sheet, None), Orders::default());
}

#[test]
fn a_plan_opens_only_where_there_are_some() {
    let mut all = one_with(&[api_key("x"), without(api_key("y"), "fusiform_provider_id")]);
    let x = place(0, "x");
    assert!(!details(&all, &x).plan_opens, "nobody has read them");
    assert_eq!(all.open_plans(&seen(&all)), Orders::default());
    assert_eq!(
        all.visit(&place(0, "y")),
        Orders::default(),
        "it has no provider"
    );
    let ask = the_prices_of(&all.visit(&x));
    let _ = all.heard(ask, Came::Refused("no_coverage"), NOW);
    assert!(!details(&all, &x).plan_opens);
    let ask = the_prices_of(&all.visit(&x));
    // One without a name and a price is no plan.
    let nameless = json!({"provider_id": "openai", "tier": "pro", "refusal_reason": "none"});
    let _ = all.heard(
        ask,
        Came::Answer(&prices("t", &[nameless, price("anthropic", "max", 100)])),
        NOW,
    );
    assert!(!details(&all, &x).plan_opens);
    let ask = the_prices_of(&all.visit(&x));
    let _ = all.heard(ask, Came::Answer(&offered()), NOW);
    assert!(details(&all, &x).plan_opens);
}

/// The catalog of a computer couldn't answer, and the computer is there again.
#[test]
fn plans_that_never_came_are_read_when_the_computer_is_there_again() {
    let mut all = with_lists(&[&[api_key("x")], &[api_key("x")]]);
    let ask = the_prices_of(&all.visit(&place(0, "x")));
    let _ = all.heard(ask, Came::Refused("busy"), NOW);
    assert_eq!(all.connected(&key(1)), Orders::default());
    let ask = the_prices_of(&all.connected(&key(0)));
    assert_eq!(all.connected(&key(0)), Orders::default(), "it's on its way");
    let _ = all.heard(ask, Came::Answer(&offered()), NOW);
    assert!(details(&all, &place(0, "x")).plan_opens);
    assert_eq!(all.connected(&key(0)), Orders::default());
}

/// Only the plans before a chosen one is saved can't be given up: the change waits for them.
#[test]
fn the_plans_that_a_choice_waits_for_cannot_be_given_up() {
    let mut all = one_with(&[api_key("x")]);
    let ask = the_prices_of(&all.visit(&place(0, "x")));
    assert!(all.forgets(ask));
    visited(&mut all, &place(0, "x"), &offered());
    let ask = the_prices_of(&all.open_plans(&seen(&all)));
    assert!(all.forgets(ask));
    let sheet = all.sheet().expect("it's open").id;
    let ask = the_prices_of(&all.choose_plan(sheet, Some("pro")));
    all.close();
    assert!(!all.forgets(ask));
    let heard = all.heard(ask, Came::Answer(&offered()), NOW);
    assert_eq!(heard.orders.calls.len(), 1);
}

/// The page can open before its list has come, for example from an alert.
#[test]
fn a_page_that_opens_first_reads_what_it_needs() {
    let mut all = SignIns::new();
    let _ = all.set_computers(vec![computer(0)]);
    let orders = all.visit(&place(0, "x"));
    assert_eq!(orders.asks.len(), 1, "nobody knows the provider yet");
    assert_eq!(all.sign_in(&place(0, "x")).shows, Shows::NotKnown);
    let heard = all.heard(orders.asks[0].id, Came::Answer(&list(&[api_key("x")])), NOW);
    let ask = the_prices_of(&heard.orders);
    let _ = all.heard(ask, Came::Answer(&offered()), NOW);
    assert!(details(&all, &place(0, "x")).plan_opens);
    let again = all.comes_back();
    assert_eq!(
        again.asks.iter().map(|ask| ask.what).collect::<Vec<_>>(),
        [Asked::List, Asked::Prices]
    );
}

#[test]
fn a_sheet_is_over_when_its_row_or_its_plans_change() {
    let (mut all, sheet) = plans_open(&api_key("x"));
    let others = prices("t1", &[price("openai", "pro", 200)]);
    let ask = the_prices_of(&all.comes_back());
    let _ = all.heard(ask, Came::Answer(&others), NOW);
    assert_eq!(over(&all), Some(SheetOver::PricesChanged));
    assert_eq!(all.choose_plan(sheet, Some("pro")), Orders::default());
    // It stays over, also when the old plans come back.
    let ask = the_prices_of(&all.comes_back());
    let _ = all.heard(ask, Came::Answer(&offered()), NOW);
    assert_eq!(over(&all), Some(SheetOver::PricesChanged));

    let (mut all, _) = plans_open(&api_key("x"));
    let ask = the_prices_of(&all.comes_back());
    let _ = all.heard(ask, Came::Refused("catalog_withdrawn"), NOW);
    assert_eq!(over(&all), Some(SheetOver::PricesWithdrawn));

    let mut all = with_plans(&api_key("x"));
    let old = seen(&all);
    all.open_cost(&old);
    let sheet = all.sheet().unwrap().id;
    let _ = hears(&mut all, 0, &list(&[in_state(api_key("x"), "key_refused")]));
    assert_eq!(over(&all), Some(SheetOver::RowChanged));
    assert_eq!(all.choose_cost(sheet, Cost::PayPerUse), Orders::default());
    // One that is opened with the old page is over at once.
    all.open_cost(&old);
    assert_eq!(over(&all), Some(SheetOver::RowChanged));
    let _ = hears(&mut all, 0, &list(&[]));
    all.close_sheet();
    assert_eq!(all.sheet(), None);

    let mut all = with_plans(&api_key("x"));
    all.open_cost(&seen(&all));
    let _ = hears(&mut all, 0, &list(&[]));
    assert_eq!(over(&all), Some(SheetOver::Gone));
}

fn cost_choices(all: &mut SignIns) -> (SheetId, Vec<CostChoice>) {
    let seen = seen(all);
    all.open_cost(&seen);
    let sheet = all.sheet().expect("a sheet");
    let SheetShows::Cost { choices } = sheet.shows else {
        panic!("costs")
    };
    (sheet.id, choices)
}

#[test]
fn the_cost_goes_out_as_the_vault_calls_it() {
    let free = json!({"charge_basis": "metered_api", "charge_basis_source": "override", "charge_allowance": {"amount": "5.00", "unit": "usd"}});
    let row = with(api_key("x"), free);
    let mut all = with_plans(&row);
    let (sheet, choices) = cost_choices(&mut all);
    let lost = Some(Allowance {
        amount: "5.00".into(),
        unit: "usd".into(),
    });
    let shown: Vec<_> = choices
        .iter()
        .map(|one| {
            (
                one.cost,
                one.current,
                one.available,
                one.loses.clone(),
                one.leaves_unknown,
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (Cost::Default, false, true, lost.clone(), false),
            (Cost::PayPerUse, true, true, None, false),
            (Cost::CoveredByPlan, false, true, lost, false),
        ]
    );
    // It's chosen already. Sent once more, it would take the allowance away without a word.
    assert_eq!(all.choose_cost(sheet, Cost::PayPerUse), Orders::default());
    for (cost, word) in [
        (Cost::Default, json!(null)),
        (Cost::CoveredByPlan, json!("subscription_included")),
    ] {
        let mut all = with_plans(&row);
        let (sheet, _) = cost_choices(&mut all);
        let call = the_call(all.choose_cost(sheet, cost));
        assert_eq!(
            params(&call),
            json!({"credential_id": "x", "incarnation": "born-x", "charge_basis": word})
        );
        assert_eq!(
            (call.kind.operation(), call.kind.waits()),
            ("manage.set_charge_basis", 5 * MINUTE)
        );
        let _ = all.ended(
            call.id,
            End::Answer(json!({"charge_basis": word}).to_string().as_bytes()),
        );
        assert_eq!(change(&all, &place(0, "x")), Some(ChangeState::Done));
    }
    let mut all = with_plans(&api_key("x"));
    let (sheet, _) = cost_choices(&mut all);
    assert_eq!(all.choose_version(sheet, "i"), Orders::default());
    assert_eq!(all.choose_plan(sheet, Some("pro")), Orders::default());
    let call = the_call(all.choose_cost(sheet, Cost::PayPerUse));
    assert_eq!(params(&call)["charge_basis"], "metered_api");
}

#[test]
fn a_withdrawn_price_list_makes_the_cost_unknown() {
    let withdraws = |all: &mut SignIns| {
        let ask = the_prices_of(&all.visit(&place(0, "x")));
        let _ = all.heard(ask, Came::Refused("catalog_withdrawn"), NOW);
    };
    let found = with(
        api_key("x"),
        json!({"charge_basis": "metered_api", "charge_basis_source": "method"}),
    );
    let mut all = with_plans(&found);
    let shown = |all: &SignIns| details(all, &place(0, "x"));
    assert_eq!(
        shown(&all).cost,
        Some(ShownCost {
            cost: Some(Paid::PerUse),
            by_person: false
        })
    );
    withdraws(&mut all);
    assert_eq!(
        shown(&all).cost,
        Some(ShownCost {
            cost: None,
            by_person: false
        })
    );
    assert!(shown(&all).prices_withdrawn && !shown(&all).plan_opens);
    let (sheet, choices) = cost_choices(&mut all);
    assert!(!choices[0].available && choices[1].available);
    assert_eq!(all.choose_cost(sheet, Cost::Default), Orders::default());

    let chosen = with(found, json!({"charge_basis_source": "override"}));
    let mut all = with_plans(&chosen);
    withdraws(&mut all);
    assert_eq!(
        shown(&all).cost,
        Some(ShownCost {
            cost: Some(Paid::PerUse),
            by_person: true
        })
    );
    let (sheet, choices) = cost_choices(&mut all);
    assert!(choices[0].available && choices[0].leaves_unknown);
    let _ = the_call(all.choose_cost(sheet, Cost::Default));
    // A list with a trust ends it, and one without doesn't.
    let ask = the_prices_of(&all.visit(&place(0, "x")));
    let without_trust = json!({"prices": []}).to_string();
    let _ = all.heard(ask, Came::Answer(without_trust.as_bytes()), NOW);
    assert!(shown(&all).prices_withdrawn);
    let ask = the_prices_of(&all.visit(&place(0, "x")));
    let _ = all.heard(ask, Came::Answer(&offered()), NOW);
    assert!(!shown(&all).prices_withdrawn);
}

/// An answer that was asked for before the withdrawal can carry prices from before it.
#[test]
fn prices_that_overtake_each_other_count_by_their_question() {
    let mut all = with_plans(&api_key("x"));
    let first = the_prices_of(&all.visit(&place(0, "x")));
    let second = the_prices_of(&all.visit(&place(0, "x")));
    let third = the_prices_of(&all.visit(&place(0, "x")));
    let _ = all.heard(second, Came::Refused("catalog_withdrawn"), NOW);
    let _ = all.heard(first, Came::Answer(&offered()), NOW);
    let _ = all.heard(third, Came::Answer(&prices("t2", &[])), NOW);
    assert!(details(&all, &place(0, "x")).prices_withdrawn);
    let fourth = the_prices_of(&all.visit(&place(0, "x")));
    let _ = all.heard(fourth, Came::Answer(&prices("t2", &[])), NOW);
    assert!(!details(&all, &place(0, "x")).prices_withdrawn);
}

#[test]
fn a_condition_names_the_provider_as_the_catalog_does() {
    let row = with(
        api_key("x"),
        json!({"name": "Antigravity", "condition": {"reason": "provider_verification_required"}}),
    );
    let mut all = one_with(&[row]);
    let standing = |provider: &str| Standing::Condition {
        reason: ConditionReason::Verification,
        provider: provider.into(),
    };
    assert_eq!(only(&all).standing, standing("Antigravity"));
    visited(&mut all, &place(0, "x"), &offered());
    assert_eq!(only(&all).standing, standing("The provider"));
}

#[test]
fn one_of_several_versions_can_be_kept() {
    let versions = [
        version("i", 1, 0),
        with(version("j", 4, 1), json!({"in_use": false})),
        with(version("k", 2, 0), json!({"owner": "f".repeat(32)})),
    ];
    let row = in_conflict(api_key("x"), &versions);
    let mut all = with_lists(&[std::slice::from_ref(&row), &[]]);
    let shown = details(&all, &place(0, "x"));
    assert_eq!((shown.versions, shown.versions_open), (3, true));
    all.open_versions(&shown.seen);
    let sheet = all.sheet().expect("a sheet");
    let SheetShows::Versions { versions } = &sheet.shows else {
        panic!("versions")
    };
    let names: Vec<_> = versions
        .iter()
        .map(|one| {
            (
                one.computer.as_ref().map(|its| its.name.to_string()),
                one.in_use,
            )
        })
        .collect();
    assert_eq!(
        names,
        [
            (Some("studio".into()), true),
            (Some("mbp".into()), false),
            (None, true)
        ]
    );
    assert_eq!(all.choose_version(sheet.id, "l"), Orders::default());
    let call = the_call(all.choose_version(sheet.id, "j"));
    let candidates = json!([{"item_id": "i", "version": 1}, {"item_id": "j", "version": 4}, {"item_id": "k", "version": 2}]);
    assert_eq!(
        params(&call),
        json!({"id": "credential:x", "keep": "j", "candidates": candidates})
    );
    // The answer is lost, and the next list decides. The version that was kept can have become a new one, because it came from
    // another computer. If one stands there that wasn't chosen, somebody else has decided.
    for (left, state) in [
        (version("j", 5, 1), Some(ChangeState::Happened)),
        (version("n", 1, 0), Some(ChangeState::Happened)),
        (version("k", 2, 0), None),
    ] {
        let mut all = with_lists(&[std::slice::from_ref(&row), &[]]);
        all.open_versions(&details(&all, &place(0, "x")).seen);
        let sheet = all.sheet().expect("a sheet").id;
        let call = the_call(all.choose_version(sheet, "j"));
        let ask = the_list_of(&all.ended(call.id, End::NotKnown).orders, 0);
        let now = list(&[synced(api_key("x"), &[left])]);
        let _ = all.heard(ask, Came::Answer(&now), NOW);
        assert_eq!(change(&all, &place(0, "x")), state);
    }

    let mut all = one_with(&[in_conflict(api_key("x"), &[version("i", 1, 0)])]);
    assert!(!details(&all, &place(0, "x")).versions_open);
    all.open_versions(&seen(&all));
    assert_eq!(all.sheet(), None);
}

#[test]
fn a_lost_plan_and_a_lost_cost_are_read_from_the_list() {
    let plan = |source: &str| {
        with(
            api_key("x"),
            json!({"plan": {"tier": "pro", "source": source}}),
        )
    };
    let cost = |basis: &str, source: &str| {
        with(
            api_key("x"),
            json!({"charge_basis": basis, "charge_basis_source": source}),
        )
    };
    let decided = |all: &mut SignIns, call: Call, after: &Value| {
        let ask = the_list_of(&all.ended(call.id, End::NotKnown).orders, 0);
        let _ = all.heard(ask, Came::Answer(&list(std::slice::from_ref(after))), NOW);
        change(all, &place(0, "x"))
    };
    for (after, expected) in [
        (plan("operator"), ChangeState::Happened),
        (plan("detected"), ChangeState::DidNotHappen),
        (api_key("x"), ChangeState::DidNotHappen),
    ] {
        let (mut all, sheet) = plans_open(&api_key("x"));
        let ask = the_prices_of(&all.choose_plan(sheet, Some("pro")));
        let call = the_call(all.heard(ask, Came::Answer(&offered()), NOW).orders);
        assert_eq!(decided(&mut all, call, &after), Some(expected), "{after}");
    }
    let (mut all, sheet) = plans_open(&plan("operator"));
    let call = the_call(all.choose_plan(sheet, None));
    assert_eq!(
        decided(&mut all, call, &plan("detected")),
        Some(ChangeState::Happened)
    );
    for (before, wanted, after, expected) in [
        (
            api_key("x"),
            Cost::PayPerUse,
            cost("metered_api", "override"),
            ChangeState::Happened,
        ),
        (
            api_key("x"),
            Cost::PayPerUse,
            cost("metered_api", "method"),
            ChangeState::DidNotHappen,
        ),
        (
            cost("metered_api", "override"),
            Cost::Default,
            cost("metered_api", "method"),
            ChangeState::Happened,
        ),
        (
            cost("metered_api", "override"),
            Cost::Default,
            cost("metered_api", "override"),
            ChangeState::DidNotHappen,
        ),
    ] {
        let mut all = with_plans(&before);
        let (sheet, _) = cost_choices(&mut all);
        let call = the_call(all.choose_cost(sheet, wanted));
        assert_eq!(decided(&mut all, call, &after), Some(expected), "{after}");
    }
}
