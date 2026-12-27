//! The recorded answers of the real services, through the same entrance as in the app.

use std::{fs, path::Path};

use crate::support::*;

fn sample(file: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let listed = fs::read_to_string(root.join("SHA256SUMS")).expect("the list of the samples");
    let is_listed = listed.lines().any(|line| &line[66..] == file);
    assert!(is_listed, "{file} has no checksum");
    let bytes = fs::read(root.join(file)).expect("a sample");
    serde_json::from_slice(&bytes).expect("JSON")
}

fn bytes(value: &Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

/// One computer that has answered with this.
fn answered(body: &Value) -> SignIns {
    let (mut all, asks) = paired(1);
    let heard = all.heard(asks[0].id, Came::Answer(&bytes(body)), NOW);
    assert_eq!(heard, Heard::default());
    assert!(all.page(NOW).notes.is_empty(), "every row can be read");
    all
}

#[test]
fn vault_next_a_moving_sign_in_cannot_be_changed() {
    let vectors = sample("login-move-v1/vectors.json");
    let moving = &vectors["connectors_list_row"];
    let mut all = one_with(std::slice::from_ref(moving));
    let hub = place(0, "oauth:work");
    let destination = |all: &SignIns| {
        let row = details(all, &hub);
        assert!(!row.can_change && row.actions.is_empty());
        assert!(!row.plan_opens && !row.cost_opens && !row.versions_open);
        let Standing::Moving {
            to: Some(to),
            since_ms: Some(1_800_000_000_000),
        } = row.standing
        else {
            panic!("{:?}", row.standing);
        };
        assert_eq!(to.id.as_ref(), vault(1));
        to
    };
    let unknown = destination(&all);
    assert_eq!((unknown.paired, unknown.name), (None, None));
    all.set_account_members([(vault(1).into(), "from account".into())].into());
    assert_eq!(destination(&all).name.as_deref(), Some("from account"));
    let _ = all.set_computers(vec![computer(0), computer(1)]);
    let paired = destination(&all);
    assert_eq!(paired.paired, Some(key(1)));
    assert_eq!(paired.name.as_deref(), Some(NAMES[1]));
    let row = details(&all, &hub);
    assert!(all.tap(&row.seen, &Action::Delete).calls.is_empty());
    assert!(all.open_plans(&row.seen).asks.is_empty());
    all.open_cost(&row.seen);
    assert!(all.sheet().is_none());
}

/// Each row as a line, with its group.
fn lines(all: &SignIns) -> Vec<String> {
    let mut lines = Vec::new();
    for group in all.page(NOW).groups {
        for row in group.rows {
            let plan = row
                .plan
                .map(|plan| format!(", {}", plan.name))
                .unwrap_or_default();
            lines.push(format!(
                "{:?}: {} {:?}{plan}",
                group.kind, row.place.id, row.standing
            ));
        }
    }
    lines
}

/// The vault's own sentence.
const SYNC_IS_OFF: &str = "Sync of saved keys is off on this computer.";

#[test]
fn the_list_of_the_phones_own_route() {
    let sample = sample("manage-phone-v1/cases.json");
    let all = answered(&sample["connectors_list"]["reply"]["body"]);
    assert_eq!(
        lines(&all),
        [
            "AiModels: antigravity:google:manage-condition Condition { reason: Verification, provider: \"Antigravity\" }",
            "AiModels: apikey:anthropic:manage-unpriced Works, max",
            "AiModels: apikey:openai:manage-fixture Works, Plus",
            "AiModels: oauth:anthropic:manage-copy Works",
            "AiModels: oauth:anthropic:manage-imac Works",
            "Other: apikey:active Works",
            "Other: apikey:dead KeyRefused",
            "Other: apikey:openai:manage-synced Works",
            "Other: apikey:sync-listing Works",
        ]
    );
    let shown = |id: &str| details(&all, &place(0, id));
    let fixture = shown("apikey:openai:manage-fixture");
    assert!(fixture.only_here && fixture.can_change);
    assert_eq!(
        fixture.plan,
        Some(Plan {
            name: "Plus".into(),
            by_person: true
        })
    );
    assert_eq!(
        fixture.cost,
        Some(ShownCost {
            cost: Some(Paid::ByPlan),
            by_person: false
        })
    );
    assert_eq!(
        (&*fixture.access[0].name, fixture.access[0].can_remove),
        ("plexus", true)
    );
    let unpriced = shown("apikey:anthropic:manage-unpriced");
    assert_eq!(
        unpriced.cost,
        Some(ShownCost {
            cost: None,
            by_person: false
        })
    );
    assert_eq!(shown("apikey:sync-listing").versions, 2);
    let copy = shown("oauth:anthropic:manage-copy");
    let nobody = Home {
        computer: None,
        place: None,
    };
    assert_eq!(
        copy.what,
        What::Copy {
            home: nobody,
            check: HomeCheck::NotYet
        }
    );
    assert!(!copy.can_change && copy.actions.is_empty());
}

#[test]
fn the_lists_of_the_other_recordings() {
    let all = answered(&sample("connectors-v2.1/inventory.json"));
    assert_eq!(
        lines(&all),
        [
            "AiModels: apikey:openai:personal Works",
            "AiModels: apikey:openai:studio Works",
            "AiModels: oauth:anthropic:personal Works, Pro",
            "AiModels: oauth:anthropic:studio Works, unlisted",
            "Other: apikey:muse SignedOut",
            "Other: apikey:voyage Works",
        ]
    );
    let all = answered(&sample("connectors-v2.1/inventory-groups.json"));
    assert_eq!(
        lines(&all),
        [
            "AiModels: apikey:deepseek Works",
            "AiModels: apikey:fal Works"
        ]
    );

    let sample = sample("this-computer-only-desktop-v1.2/this-computer-only-desktop.json");
    let body = &sample["cases"]["listings"]["connectors.list"]["reply"];
    let all = answered(body);
    let only_here = rows(&all)
        .iter()
        .map(|row| row.lines[0].only_here)
        .collect::<Vec<_>>();
    assert_eq!(only_here, [true, false, true]);
    // The same list from two computers: nothing in it says that it's the same key.
    let (mut all, asks) = paired(2);
    for ask in &asks {
        let _ = all.heard(ask.id, Came::Answer(&bytes(body)), NOW);
    }
    assert!(rows(&all).iter().all(|row| row.lines.len() == 1));
}

/// What a tap makes of a recorded request: the change with this operation on the row that the request names.
fn tapped(all: &mut SignIns, operation: &str, request: &Value) -> Option<Call> {
    let id = match operation {
        "manage.revoke_grant" => "apikey:openai:manage-fixture",
        "manage.sync_resolve" => request["id"].as_str()?.strip_prefix("credential:")?,
        _ => (request.get("id").or_else(|| request.get("credential_id")))?.as_str()?,
    };
    let place = place(0, id);
    let shown = match all.sign_in(&place).shows {
        Shows::Row(shown) => shown,
        _ => return None,
    };
    let action = match operation {
        "manage.logout" => Action::SignOut,
        "manage.remove" => Action::Delete,
        "manage.reactivate" => Action::TurnBackOn,
        "manage.clear_condition" => Action::ClearCondition { confirmed: true },
        "manage.revoke_grant" => Action::RemoveAccess(request["grant_id"].as_str()?.into()),
        "manage.set_plan" => {
            let _ = all.visit(&place);
            let offered = prices(
                "t",
                &[price("openai", "pro", 1), price("openai", "plus", 1)],
            );
            // Nobody reads prices for a copy.
            let asks = all.comes_back().asks;
            if let Some(ask) = asks.iter().find(|ask| ask.what == Asked::Prices) {
                let _ = all.heard(ask.id, Came::Answer(&offered), NOW);
            }
            let _ = all.open_plans(&shown.seen);
            let orders = all.choose_plan(all.sheet()?.id, request["plan_tier"].as_str());
            let ask = orders.asks.first()?.id;
            return all
                .heard(ask, Came::Answer(&offered), NOW)
                .orders
                .calls
                .pop();
        }
        "manage.set_charge_basis" => {
            all.open_cost(&shown.seen);
            let cost = match request["charge_basis"].as_str() {
                None => Cost::Default,
                Some("metered_api") => Cost::PayPerUse,
                Some(_) => Cost::CoveredByPlan,
            };
            return all.choose_cost(all.sheet()?.id, cost).calls.pop();
        }
        "manage.sync_resolve" => {
            all.open_versions(&shown.seen);
            let keep = request["keep"].as_str()?;
            return all.choose_version(all.sheet()?.id, keep).calls.pop();
        }
        other => panic!("{other} isn't a change"),
    };
    all.tap(&shown.seen, &action).calls.pop()
}

/// The recorded list, with the fixture key in the state in which its row offers this operation.
fn list_for(sample: &Value, operation: &str, case: &str) -> Value {
    let mut body = sample["connectors_list"]["reply"]["body"].clone();
    for row in body["result"]["rows"].as_array_mut().expect("rows") {
        if row["id"] == "apikey:openai:manage-fixture" {
            *row = match operation {
                "manage.reactivate" => in_state(row.clone(), "signed_out"),
                "manage.clear_condition" => with(
                    row.clone(),
                    json!({"condition": {"reason": "provider_verification_required"}}),
                ),
                "manage.set_charge_basis" if case == "success.cleared" => with(
                    row.clone(),
                    json!({"charge_basis": "metered_api", "charge_basis_source": "override"}),
                ),
                _ => row.clone(),
            };
        }
        // The same provider as the fixture's plans.
        if operation == "manage.set_plan" {
            *row = with(row.clone(), json!({"fusiform_provider_id": "openai"}));
        }
    }
    body
}

#[test]
fn every_recorded_change_goes_out_as_it_was_recorded_and_is_understood() {
    let sample = sample("manage-phone-v1/cases.json");
    let ops = sample["ops"].as_object().expect("the operations");
    // The other two changes have a recording of their own.
    assert_eq!(ops.len(), ChangeKind::ALL.len() - 2);
    let mut seen = 0;
    for (operation, cases) in ops {
        for (case, recorded) in cases["success"].as_object().expect("cases") {
            // The phone never sets an allowance. It has no field for one.
            if case == "success.allowance" {
                continue;
            }
            let mut all = answered(&list_for(&sample, operation, case));
            let request = &recorded["request"]["params"];
            let call = tapped(&mut all, operation, request)
                .unwrap_or_else(|| panic!("{operation} {case}"));
            assert_eq!(
                (call.kind.operation(), &params(&call)),
                (&**operation, request),
                "{case}"
            );
            assert_eq!(recorded["request"]["method"], **operation);
            assert!(call.kind.can_ask() || recorded.get("confirm").is_none());
            let heard = all.ended(call.id, End::Answer(&bytes(&recorded["reply"]["body"])));
            assert_eq!(heard.unexpected, None, "{operation} {case}");
            assert_eq!(
                how_far(&all, &call, request),
                Some(ChangeState::Done),
                "{operation} {case}"
            );
            seen += 1;
        }
    }
    assert_eq!(seen, 14);
}

fn how_far(all: &SignIns, call: &Call, request: &Value) -> Option<ChangeState> {
    if call.kind == ChangeKind::RemoveAccess {
        let grant = request["grant_id"].as_str()?;
        let page = all.access(&place(0, "apikey:openai:manage-fixture"), grant);
        return page.change.map(|change| change.state);
    }
    let rows = rows(all).into_iter().flat_map(|row| row.lines);
    let mut changes = rows.filter_map(|line| line.change);
    changes.next().map(|change| change.state)
}

#[test]
fn every_recorded_refusal_is_understood() {
    let sample = sample("manage-phone-v1/cases.json");
    let mut seen = 0;
    for (operation, cases) in sample["ops"].as_object().expect("the operations") {
        for (case, recorded) in cases["refusals"].as_object().expect("cases") {
            // Many of them were recorded with a request that this crate never makes. So the answer comes to a good one.
            let good = &cases["success"]["success"]["request"]["params"];
            let on_versions =
                case.starts_with("reviewed_set") && operation != "manage.sync_resolve";
            let good = if on_versions {
                &cases["success"]["success.synced"]["request"]["params"]
            } else {
                good
            };
            let mut all = answered(&list_for(&sample, operation, case));
            let call = tapped(&mut all, operation, good).unwrap_or_else(|| panic!("{operation}"));
            let heard = all.ended(call.id, End::Answer(&bytes(&recorded["reply"]["body"])));
            assert_eq!((heard.unexpected, heard.orders.calls.len()), (None, 0));
            let names_versions = operation == "manage.sync_resolve" || on_versions;
            let expected = match case.split('.').next().expect("a code") {
                "approval_declined" => NotDone::Declined,
                "approval_unavailable" => NotDone::NotAnswered,
                "invalid_params" => NotDone::NotAccepted,
                "manage_home_elsewhere" => NotDone::HomeElsewhere(Home {
                    computer: None,
                    place: None,
                }),
                "not_found" if names_versions => NotDone::RowChanged,
                "not_found" => NotDone::Gone,
                "pairing_unavailable" => NotDone::PairingNotRead,
                "phone_not_attested" => NotDone::PhoneNotAccepted,
                "phone_not_registered" => NotDone::PhoneNotListed,
                "reviewed_set" if case.ends_with("conflict") => NotDone::ChooseVersionFirst,
                "reviewed_set" | "row_changed" => NotDone::RowChanged,
                "store_error" => NotDone::StoreFailed,
                "sync_not_ready" => NotDone::SyncDisabled {
                    message: Some(SYNC_IS_OFF.into()),
                },
                other => panic!("{other} is new"),
            };
            assert_eq!(
                how_far(&all, &call, good),
                Some(ChangeState::NotDone(expected)),
                "{operation} {case}"
            );
            seen += 1;
        }
    }
    assert!(seen > 90, "{seen}");

    // A copy, a row that isn't there and a permission of another page never make a call at all.
    let mut all = answered(&sample["connectors_list"]["reply"]["body"]);
    for (operation, cases) in sample["ops"].as_object().expect("the operations") {
        for case in [
            "manage_home_elsewhere",
            "not_found.target",
            "not_found.fleet",
        ] {
            if let Some(recorded) = cases["refusals"].get(case) {
                let request = &recorded["request"]["params"];
                assert_eq!(
                    tapped(&mut all, operation, request),
                    None,
                    "{operation} {case}"
                );
            }
        }
    }
}

const ONLY_HERE: &str = "manage.set_this_computer_only";

/// The row that a recorded request was made for.
fn row_for(request: &Value) -> Value {
    let row = with(
        api_key(request["credential_id"].as_str().expect("an id")),
        json!({"incarnation": request["incarnation"]}),
    );
    match (request["this_computer_only"] == true, request.get("items")) {
        (false, _) => with(row, json!({"this_computer_only": true})),
        (true, None) => row,
        // As the vault lists them, with more on each than the call may name.
        (true, Some(items)) => {
            let version =
                |one: &Value| with(one.clone(), json!({"owner": owner(1), "in_use": true}));
            let mut all: Vec<Value> = items.as_array().unwrap().iter().map(version).collect();
            all.reverse();
            synced(row, &all)
        }
    }
}

fn only_here(row: &Value, is_kept: bool) -> (SignIns, Call) {
    let mut all = one_with(std::slice::from_ref(row));
    let seen = details(&all, &place(0, row["id"].as_str().unwrap())).seen;
    let action = match is_kept {
        true => Action::KeepOnlyHere,
        false => Action::ShareAgain,
    };
    let call = the_call(all.tap(&seen, &action));
    (all, call)
}

#[test]
fn every_recorded_answer_about_one_computer_is_understood() {
    let sample = sample("manage-this-computer-only-v1/samples.json");
    let cases = &sample["ops"][ONLY_HERE];
    let mut seen = 0;
    for (case, recorded) in cases["success"].as_object().expect("cases") {
        let request = &recorded["request"]["params"];
        assert_eq!(recorded["request"]["method"], ONLY_HERE);
        let row = row_for(request);
        let is_kept = request["this_computer_only"] == true;
        let (mut all, call) = only_here(&row, is_kept);
        assert_eq!(
            (call.kind.operation(), params(&call)),
            (ONLY_HERE, request.clone())
        );
        assert!(call.kind.can_ask());
        let at = place(0, row["id"].as_str().unwrap());
        let heard = all.ended(call.id, End::Answer(&bytes(&recorded["reply"]["body"])));
        assert_eq!(heard.unexpected, None, "{case}");
        assert_eq!(change(&all, &at), Some(ChangeState::Done), "{case}");
        // The answer for the other direction isn't one.
        let (mut all, call) = only_here(&row, is_kept);
        let other = json!({"result": {"this_computer_only": !is_kept}});
        assert!(
            all.ended(call.id, End::Answer(&bytes(&other)))
                .unexpected
                .is_some()
        );
        assert_eq!(change(&all, &at), Some(ChangeState::NotKnown), "{case}");
        seen += 1;
    }
    assert_eq!(seen, 7);
    for (case, recorded) in cases["refusals"].as_object().expect("cases") {
        // Some were recorded with a request that this crate never makes: with versions where there are none to name, or for a
        // sign-in. So the answer comes to a good one.
        let mut request = recorded["request"]["params"].clone();
        if request["this_computer_only"] == false {
            request.as_object_mut().unwrap().remove("items");
        }
        let has_versions = request.get("items").is_some();
        let (mut all, call) = only_here(&row_for(&request), request["this_computer_only"] == true);
        assert_eq!(params(&call), request, "{case}");
        let heard = all.ended(call.id, End::Answer(&bytes(&recorded["reply"]["body"])));
        assert_eq!((heard.unexpected, heard.orders.calls.len()), (None, 0));
        let expected = match case.split('.').next().expect("a code") {
            "approval_declined" => NotDone::Declined,
            "approval_unavailable" => NotDone::NotAnswered,
            "invalid_params" => NotDone::NotAccepted,
            "manage_home_elsewhere" => NotDone::HomeElsewhere(Home {
                computer: None,
                place: None,
            }),
            "not_found" if has_versions => NotDone::RowChanged,
            "not_found" => NotDone::Gone,
            "pairing_unavailable" => NotDone::PairingNotRead,
            "phone_not_attested" => NotDone::PhoneNotAccepted,
            "phone_not_registered" => NotDone::PhoneNotListed,
            "reviewed_set" | "row_changed" | "statement_outdated" => NotDone::RowChanged,
            "store_error" => NotDone::StoreFailed,
            "sync_conflict_unresolved" => NotDone::ChooseVersionFirst,
            "sync_not_ready" => NotDone::SyncDisabled {
                message: Some(SYNC_IS_OFF.into()),
            },
            "sync_update_needed" => NotDone::ComputerTooOld,
            "this_computer_only_not_applicable" => NotDone::NeverShared,
            other => panic!("{other} is new"),
        };
        let at = place(0, request["credential_id"].as_str().unwrap());
        assert_eq!(
            change(&all, &at),
            Some(ChangeState::NotDone(expected)),
            "{case}"
        );
        seen += 1;
    }
    assert_eq!(seen, 7 + cases["refusals"].as_object().unwrap().len());
}

/// The desktop's calls for the same changes, refused for their versions.
#[test]
fn the_refusals_of_a_synced_name() {
    let recorded = sample("sync-change-sets-v1.2/billing.json");
    for (what, cases) in recorded.as_object().expect("cases") {
        for (code, case) in cases.as_object().expect("codes") {
            let mut all = one_with(&[synced(api_key("x"), &[version("i", 1, 0)])]);
            all.open_cost(&details(&all, &place(0, "x")).seen);
            let sheet = all.sheet().expect("a sheet").id;
            let call = the_call(all.choose_cost(sheet, Cost::PayPerUse));
            let _ = all.ended(call.id, End::Answer(&bytes(&case["response"])));
            let expected = match &**code {
                // It got its versions after the person had seen it.
                "not_found" | "statement_outdated" => NotDone::RowChanged,
                "sync_conflict_unresolved" => NotDone::ChooseVersionFirst,
                "sync_update_needed" => NotDone::ComputerTooOld,
                code => NotDone::Refused {
                    code: Some(code.into()),
                },
            };
            assert_eq!(
                change(&all, &place(0, "x")),
                Some(ChangeState::NotDone(expected)),
                "{what}"
            );
        }
    }
}

#[test]
fn vault_causes_keep_the_reason_for_a_sign_in_refusal() {
    for version in ["0.7.0", "next"] {
        let recorded = sample(&format!(
            "vault-causes-v1/{version}/sync-update-needed.json"
        ));
        let listed = recorded["listed"]
            .as_array()
            .unwrap()
            .iter()
            .find(|exchange| exchange["request"]["method"] == "connectors.list")
            .unwrap();
        let target = &listed["response"]["result"]["rows"][0];
        let refused = recorded["refused"]
            .as_array()
            .unwrap()
            .iter()
            .find(|exchange| exchange["request"]["method"] == "operator.op")
            .unwrap();
        let at = place(0, target["id"].as_str().unwrap());
        let mut all = one_with(std::slice::from_ref(target));
        let call = the_call(all.tap(&details(&all, &at).seen, &Action::Delete));
        let _ = all.ended(call.id, End::Answer(&bytes(&refused["response"])));
        assert_eq!(
            change(&all, &at),
            Some(ChangeState::NotDone(NotDone::ComputerTooOld)),
            "{version}"
        );

        let recorded = sample(&format!("vault-causes-v1/{version}/batch-declined.json"));
        let at = place(0, "x");
        let mut all = one_with(&[api_key("x")]);
        let call = the_call(all.tap(&details(&all, &at).seen, &Action::Delete));
        let _ = all.ended(call.id, End::Answer(&bytes(&recorded["body"])));
        assert_eq!(
            change(&all, &at),
            Some(ChangeState::NotDone(NotDone::Declined)),
            "{version}"
        );
    }
}

/// Two computers have saved the same value under one name. That's two versions, and nothing to choose.
#[test]
fn two_versions_of_the_same_value_go_out_together() {
    let recorded = sample("sync-conflict-listing-v1.3/cases.json");
    let row = with(
        api_key("x"),
        json!({"sync": recorded["duplicate_merge"]["inventory"]}),
    );
    let mut all = with_lists(&[std::slice::from_ref(&row), std::slice::from_ref(&row)]);
    assert_eq!(on(&all), [["studio", "mbp"]]);
    let shown = details(&all, &place(1, "x"));
    assert_eq!(shown.versions, 0);
    let call = the_call(all.tap(&shown.seen, &Action::Delete));
    assert_eq!(call.computer, key(1));
    let named = json!([
        {"item_id": "11111111111111111111111111111111", "version": 3},
        {"item_id": "22222222222222222222222222222222", "version": 2},
    ]);
    assert_eq!(params(&call)["items"], named);
}

/// A version that came from another computer has a new name once it's kept, and the list must not say then that somebody else has
/// decided.
#[test]
fn the_row_after_a_version_was_kept() {
    let recorded = sample("manage-resolve-after-v1/cases.json");
    let cases = recorded["cases"].as_array().expect("cases");
    let x = place(0, "apikey:openai:manage-fixture");
    let mut played = 0;
    for case in cases {
        let row = &case["row_before"];
        if row.get("sync_conflict").is_none() {
            // The same request once more. The phone never sends it, because the first list after a lost answer has settled it.
            assert_eq!(row, &case["row_after"]);
            continue;
        }
        played += 1;
        let sent = &case["request"]["params"];
        for is_lost in [false, true] {
            let mut all = one_with(std::slice::from_ref(row));
            all.open_versions(&details(&all, &x).seen);
            let sheet = all.sheet().expect("a sheet").id;
            let keep = sent["keep"].as_str().expect("a version");
            let call = the_call(all.choose_version(sheet, keep));
            // The list has the versions by their age, and the call has to name them by their ids.
            assert_eq!(params(&call), *sent);
            let answer = bytes(&case["reply"]["body"]);
            let end = if is_lost {
                End::NotKnown
            } else {
                End::Answer(&answer)
            };
            let ask = the_list_of(&all.ended(call.id, end).orders, 0);
            let after = list(std::slice::from_ref(&case["row_after"]));
            let _ = all.heard(ask, Came::Answer(&after), NOW);
            // Nothing has to be said when the answer has come: the page of the row shows it.
            let said = is_lost.then_some(ChangeState::Happened);
            assert_eq!(change(&all, &x), said, "{case}");
            assert_eq!(details(&all, &x).versions, 0);
        }
    }
    assert_eq!(played, 2);
}

#[test]
fn the_recorded_prices_around_a_withdrawal() {
    let read = |name: &str| bytes(&sample(&format!("plan-prices-trust-v1/{name}.json")));
    let mut all = one_with(&[api_key("x")]);
    let x = place(0, "x");
    visited(&mut all, &x, &read("verified"));
    let _ = all.open_plans(&details(&all, &x).seen);
    let SheetShows::Plans { plans, .. } = all.sheet().expect("a sheet").shows else {
        panic!("plans")
    };
    let shown: Vec<_> = (plans.iter())
        .map(|plan| {
            (
                &*plan.tier,
                plan.name.as_deref(),
                plan.price.as_ref().map(|price| price.minor_units),
            )
        })
        .collect();
    // "pro" has neither a name nor a price.
    assert_eq!(
        shown,
        [
            ("plus", Some("Plus"), Some(2_000)),
            ("pro_100", None, Some(10_000)),
            ("pro_200", None, Some(20_000)),
            ("pro_500", None, Some(50_000))
        ]
    );
    let month = Price {
        currency: "USD".into(),
        exponent: 2,
        minor_units: 10_000,
        period: Some("month".into()),
    };
    assert_eq!(
        (&*plans[1].provider, &plans[1].price),
        ("OpenAI", &Some(month))
    );

    // "It can't answer now" leaves everything as it is.
    visited(&mut all, &x, &read("unavailable"));
    assert!(details(&all, &x).plan_opens);
    visited(&mut all, &x, &read("withdrawn"));
    assert!(details(&all, &x).prices_withdrawn && !details(&all, &x).plan_opens);
    // The same prices under a new trust count again.
    visited(&mut all, &x, &read("recovered"));
    assert!(!details(&all, &x).prices_withdrawn && details(&all, &x).plan_opens);

    // A sheet that was opened under the old trust is over.
    let mut all = one_with(&[api_key("x")]);
    visited(&mut all, &x, &read("verified"));
    let orders = all.open_plans(&details(&all, &x).seen);
    let _ = all.heard(
        the_prices_of(&orders),
        Came::Answer(&read("recovered")),
        NOW,
    );
    assert_eq!(
        all.sheet().expect("a sheet").shows,
        SheetShows::Over(SheetOver::PricesChanged)
    );
}

/// The client library sends a change only if it's listed as a change, and a question only as a question.
#[test]
fn every_call_stands_among_the_operations_of_the_app() {
    use phone_wire::{
        operations::{Kind, kind_of},
        services::CLAUSTRUM,
    };
    for what in [Asked::List, Asked::Prices] {
        assert_eq!(
            kind_of(what.service(), what.operation()),
            Some(Kind::Question)
        );
    }
    let sample = sample("manage-phone-v1/cases.json");
    for entry in sample["manifest"].as_array().expect("the operations") {
        let name = entry["name"].as_str().expect("a name");
        assert_eq!(
            (kind_of(CLAUSTRUM, name), &entry["kind"]),
            (Some(Kind::Change), &json!("mutate"))
        );
        assert!(ChangeKind::ALL.iter().any(|kind| kind.operation() == name));
    }
    for kind in ChangeKind::ALL {
        assert_eq!(kind_of(CLAUSTRUM, kind.operation()), Some(Kind::Change));
    }
}

/// The catalog's answer as a phone gets it. It has all providers, and more beside the plans than the page needs.
#[test]
fn the_recorded_prices_for_a_phone() {
    let recorded = |name: &str| sample(&format!("plan-prices-phone-v1/{name}.json"));
    let x = place(0, "x");
    let mut every = recorded("every-plan")["response"].clone();
    let trust = every["result"]
        .as_object_mut()
        .unwrap()
        .remove("trust_id")
        .expect("a trust");
    // Only a catalog from before 22 December 2026 names none. Such plans aren't offered.
    let mut all = one_with(&[api_key("x")]);
    visited(&mut all, &x, &bytes(&every));
    assert!(!details(&all, &x).plan_opens);

    every["result"]["trust_id"] = trust;
    visited(&mut all, &x, &bytes(&every));
    let _ = all.open_plans(&details(&all, &x).seen);
    let SheetShows::Plans { plans, .. } = all.sheet().expect("a sheet").shows else {
        panic!("plans")
    };
    let shown: Vec<_> = plans.iter().map(|plan| &*plan.tier).collect();
    let rows = every["result"]["prices"].as_array().unwrap();
    let named: Vec<_> = (rows.iter())
        .filter(|row| row["provider_id"] == "openai")
        .filter(|row| row.get("name").is_some() || row.get("price").is_some())
        .map(|row| row["tier"].as_str().unwrap())
        .collect();
    assert!(named.len() > 5);
    assert_eq!(shown, named);

    // Neither an empty list nor a refusal is a list of plans.
    let refusals = recorded("refusals");
    let refused = (refusals["cases"].as_array().unwrap().iter())
        .map(|case| serde_json::json!({"error": case["error"]}));
    let empty = recorded("no-plans-at-that-time")["response"].clone();
    for answer in refused.chain([empty]) {
        let mut all = one_with(&[api_key("x")]);
        visited(&mut all, &x, &bytes(&answer));
        let _ = all.open_plans(&details(&all, &x).seen);
        let plans = all.sheet().map(|sheet| sheet.shows);
        let is_a_list =
            matches!(&plans, Some(SheetShows::Plans { plans, .. }) if !plans.is_empty());
        assert!(!is_a_list, "{answer}");
    }
}
