//! What a list shows, and what it says about what can't be shown.

use crate::support::*;

#[test]
fn a_broken_row_costs_no_other_one() {
    let broken = json!({"name": "broken"});
    let odd = with(secret("odd"), json!({"kind": "of_tomorrow"}));
    let half = with(
        secret("half"),
        json!({"fleet_grants": [grant('a', "live"), {"grant_id": "x"}]}),
    );
    let all = opened(1, &list(&[broken, odd, half, json!(7)], &[]));
    let list = shown(&all);
    assert_eq!(list.unreadable, 2);
    let names: Vec<&str> = list.cards.iter().map(|card| &*card.key.name).collect();
    assert_eq!(names, ["half", "odd"]);
    assert_eq!((list.cards[0].here.len(), list.cards[0].unreadable), (1, 1));
    assert_eq!(list.cards[1].kind, SecretKind::Other);
    assert_eq!(list.cards[1].used, Used::Unreadable);
}

/// The next list may still be minutes away.
#[test]
fn a_permission_that_runs_out_says_so_by_itself() {
    let ends = |at: Millis| with(grant('a', "live"), json!({"expires_at_ms": at}));
    let all = opened(1, &github(&[ends(NOW + MINUTE)], &[]));
    let has_ended = |now: Millis| {
        let page = all.page(now);
        let list = page.list.expect("a list");
        (list.cards[0].here[0].has_ended, page.changes_at)
    };
    assert_eq!(has_ended(NOW), (false, Some(NOW + MINUTE)));
    assert_eq!(has_ended(NOW + MINUTE), (true, None));
}

#[test]
fn a_place_with_something_unknown_in_it_is_not_shown_as_less() {
    let rules = json!([{"host": "a.example.com", "path_prefix": "", "of_tomorrow": true}]);
    let mut one = with(secret("one"), json!({"rules": rules}));
    one.as_object_mut().unwrap().remove("host");
    let all = opened(1, &list(&[one], &[]));
    assert_eq!(card(&all, "one").used, Used::Unreadable);
}

#[test]
fn what_is_new_in_the_list_passes_through() {
    let made_up = crate::recorded::sample("made-up/waiting-and-reason-v1.json");
    let mut all = opened(2, made_up["reply"].to_string().as_bytes());
    let map = card(&all, "map-api");
    assert_eq!(map.waiting, [Some(at(1)), None]);
    let Used::Key { to, .. } = map.used else {
        panic!("a key");
    };
    // To a person an IPv6 address stands in brackets.
    assert_eq!(&*to[0].address, "[2001:db8::1]:8443");
    let weather = card(&all, "weather-api");
    assert_eq!(
        weather.broken,
        Some(Broken::Because(text("a_reason_of_tomorrow")))
    );
    all.search("2001:DB8 MAP");
    assert_eq!(shown(&all).cards.len(), 1);
}

#[test]
fn others_have_their_permissions_and_their_own_secrets() {
    let mut body: Value =
        serde_json::from_slice(&github(&[], &[(1, vec![grant('b', "live")])])).unwrap();
    let others = body["result"]["other_computers"].as_array_mut().unwrap();
    others.push(json!({"computer": vault(2), "secrets": [
        {"name": "github", "fleet_grants": [grant('c', "unconfirmed")]},
        {"name": "only-there", "local": true, "fleet_grants": [grant('d', "held")]},
    ]}));
    let mut all = opened(2, body.to_string().as_bytes());
    let github = card(&all, "github");
    assert_eq!(github.others[0].computer, Some(at(1)));
    assert!(!github.others[0].may_differ);
    // The third computer isn't paired with this phone, and hasn't said how it holds the secret.
    assert_eq!(github.others[1].computer, None);
    assert!(github.others[1].may_differ);
    let list = shown(&all);
    assert_eq!(&*list.elsewhere[0].name, "only-there");
    assert_eq!(list.elsewhere[0].others[0].rows[0].state, RowState::NotYet);
    all.search("nothing like it");
    let list = shown(&all);
    assert!(list.cards.is_empty() && list.elsewhere.is_empty() && !list.is_empty);
    all.close();
    all.open(NOW);
    assert_eq!(shown(&all).cards.len(), 1);
}

#[test]
fn a_search_finds_names_addresses_and_automations() {
    let flow = json!({
        "grant_id": "e".repeat(32), "holder": {"kind": "flow", "flow_id": "daily-fetch", "version": 3, "install_id": "i"},
        "duration": "version", "state": "live", "methods": ["GET"],
    });
    let one = with(
        secret("weather"),
        json!({"host": "api.weather.example", "path_prefix": "/v2", "fleet_grants": [flow]}),
    );
    let mut all = opened(1, &list(&[one, secret("github")], &[]));
    for (search, found) in [
        ("WEATHER", 1),
        ("/v2 weather", 1),
        ("daily", 1),
        ("ada", 0),
        ("example", 2),
        ("  ", 2),
    ] {
        all.search(search);
        assert_eq!(shown(&all).cards.len(), found, "{search}");
    }
    let row = &card(&all, "weather").here[0];
    assert!(!row.can_revoke, "an automation loses it with its version");
}
