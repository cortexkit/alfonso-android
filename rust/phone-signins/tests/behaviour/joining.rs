//! Which rows of several computers are the same sign-in.

use crate::support::*;

#[test]
fn linked_connections_can_only_use_unique_local_copies() {
    let copy = || copy_of("a", &vault(0));
    let cases = [
        (vec![copy()], ServiceCopy::Unique("a")),
        (vec![copy(), copy()], ServiceCopy::None),
        (vec![account("a")], ServiceCopy::None),
        (vec![], ServiceCopy::None),
    ];
    for (second, expected) in cases {
        let all = with_lists(&[&[account("a")], &second]);
        let copies: Vec<_> = all
            .service_copies(&place(0, "a"))
            .map(|(_, copy)| copy)
            .collect();
        assert_eq!(copies, [ServiceCopy::Unique("a"), expected]);
    }
}

#[test]
fn an_account_is_the_same_where_its_home_and_its_id_are() {
    // The studio keeps it, mbp and attic have copies of it.
    let all = with_lists(&[
        &[account("a")],
        &[copy_of("a", &vault(0))],
        &[copy_of("a", &vault(0))],
    ]);
    let row = only(&all);
    assert_eq!(on(&all), [["studio", "mbp", "attic"]]);
    let home = Home {
        computer: Some(row.lines[0].computer.clone()),
        place: Some(place(0, "a")),
    };
    assert_eq!(
        row.lines[1].what,
        What::Copy {
            home,
            check: HomeCheck::Done
        }
    );

    // Each computer has an account of its own under the same id.
    let all = with_lists(&[&[account("a")], &[account("a")]]);
    assert_eq!(on(&all), [["studio"], ["mbp"]]);

    // The home isn't paired. The copies are the same all the same, and nobody knows a name.
    let all = with_lists(&[&[copy_of("a", STRANGER)], &[copy_of("a", STRANGER)]]);
    assert_eq!(on(&all), [["studio", "mbp"]]);
    let nobody = Home {
        computer: None,
        place: None,
    };
    for line in only(&all).lines {
        assert_eq!(
            line.what,
            What::Copy {
                home: nobody.clone(),
                check: HomeCheck::Done
            }
        );
    }

    // Two copies whose home can't be read aren't the same.
    let all = with_lists(&[&[copy_of("a", "somewhere")], &[copy_of("a", "somewhere")]]);
    assert_eq!(on(&all), [["studio"], ["mbp"]]);
}

#[test]
fn a_vault_is_known_from_the_pairing_or_else_by_its_own_word() {
    let mut all = SignIns::new();
    let unknown = |index| Computer {
        vault: None,
        ..computer(index)
    };
    assert_eq!(
        all.set_computers(vec![unknown(0), computer(1)]),
        Orders::default()
    );
    let orders = all.open();
    let studio = the_list_of(&orders, 0);
    let named = json!({"rows": [account("a")], "computer": vault(0)}).to_string();
    let _ = all.heard(studio, Came::Answer(named.as_bytes()), NOW);
    // The second one calls itself like the first, and nobody believes it.
    let copy = json!({"rows": [copy_of("a", &vault(0)), account("b")], "computer": vault(0)});
    let mbp = the_list_of(&orders, 1);
    let _ = all.heard(mbp, Came::Answer(copy.to_string().as_bytes()), NOW);
    assert_eq!(on(&all), [vec!["studio", "mbp"], vec!["mbp"]]);
    let shown = details(&all, &place(1, "a"));
    assert!(
        matches!(shown.what, What::Copy { home: Home { place: Some(home), .. }, .. } if home == place(0, "a"))
    );
}

#[test]
fn a_key_is_the_same_where_its_id_and_its_versions_are() {
    let one = [version("i", 1, 0)];
    let two = [version("i", 1, 0), version("j", 4, 1)];
    let turned = [version("j", 4, 1), version("i", 1, 0)];
    let key = |versions: &[Value]| synced(api_key("k"), versions);
    let together = |first: Value, second: Value| on(&with_lists(&[&[first], &[second]])).len() == 1;
    assert!(together(key(&one), key(&one)));
    assert!(together(key(&two), key(&turned)), "the order means nothing");
    assert!(!together(key(&one), key(&two)));
    assert!(!together(key(&one), key(&[version("i", 2, 0)])));
    assert!(!together(
        key(&one),
        with(key(&one), json!({"id": "other"}))
    ));
    assert!(!together(api_key("k"), api_key("k")), "nobody shares these");
    assert!(!together(key(&[]), key(&[])));
    assert!(!together(
        key(&[version("i", 0, 0)]),
        key(&[version("i", 0, 0)])
    ));
    let twice = [version("i", 1, 0), version("i", 1, 0)];
    assert!(!together(key(&twice), key(&twice)));
    let alone = with(key(&one), json!({"this_computer_only": true}));
    assert!(!together(alone.clone(), alone.clone()) && !together(key(&one), alone));
    assert!(!together(
        in_conflict(api_key("k"), &two),
        in_conflict(api_key("k"), &two)
    ));
    // Other kinds stay by themselves, even if they say the same.
    let token = with(key(&one), json!({"kind": "token_key"}));
    assert!(!together(token.clone(), token));
}

#[test]
fn a_row_shows_the_worst_state_of_its_computers() {
    let states = [
        "ok",
        "signed_out",
        "condition",
        "new",
        "key_refused",
        "needs_sign_in",
        "damaged",
    ];
    let versions = [version("i", 1, 0)];
    let row = |state: &str| {
        let row = synced(api_key("k"), &versions);
        match state {
            "condition" => with(row, json!({"condition": {"reason": "provider_ineligible"}})),
            state => in_state(row, state),
        }
    };
    for (at, better) in states.iter().enumerate() {
        for worse in &states[at..] {
            for [first, second] in [[better, worse], [worse, better]] {
                let all = with_lists(&[&[row(first)], &[row(second)]]);
                let shown = only(&all);
                let alone = only(&one_with(&[row(worse)])).standing;
                assert_eq!(shown.standing, alone, "{first} and {second}");
                assert_eq!(shown.lines.len(), 2);
            }
        }
    }
}

#[test]
fn the_page_is_in_groups_and_in_the_order_of_the_computers() {
    let named = |id: &str, name: &str, category: Value| {
        with(api_key(id), json!({"name": name, "category": category}))
    };
    let all = with_lists(&[
        &[
            named("1", "Mail", json!("connector")),
            named("2", "Exa", json!("search")),
            named("3", "Cerebras", json!("ai_models")),
            named("4", "Voyage", json!("embeddings")),
            named("5", "Chat", json!("communication")),
        ],
        &[
            named("1", "Cloud", json!("infrastructure")),
            named("2", "Asia", json!("ai_models")),
        ],
    ]);
    let groups = all.page(NOW).groups;
    let names = |group: &Group| -> Vec<String> {
        group
            .rows
            .iter()
            .map(|row| row.names[0].to_string())
            .collect()
    };
    let shown: Vec<_> = groups
        .iter()
        .map(|group| (group.kind, names(group)))
        .collect();
    let texts = |names: &[&str]| {
        names
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        shown,
        [
            (GroupKind::AiModels, texts(&["Cerebras", "Asia"])),
            (GroupKind::Search, texts(&["Exa"])),
            (GroupKind::Cloud, texts(&["Cloud"])),
            (GroupKind::Communication, texts(&["Chat"])),
            (GroupKind::Other, texts(&["Mail", "Voyage"])),
        ]
    );
    // Two computers that disagree about the name and the group.
    let versions = [version("i", 1, 0)];
    let first = synced(named("k", "Exa", json!("search")), &versions);
    let second = synced(named("k", "Exa Search", json!("ai_models")), &versions);
    let all = with_lists(&[&[first], &[second]]);
    assert_eq!(all.page(NOW).groups[0].kind, GroupKind::Other);
    let names: Vec<String> = only(&all).names.iter().map(ToString::to_string).collect();
    assert_eq!(names, ["Exa", "Exa Search"]);
}

/// A row is found by each of its computers, also after another one has become the first.
#[test]
fn a_row_is_found_by_each_of_its_places() {
    let versions = [version("i", 1, 0)];
    let mut all = with_lists(&[
        &[synced(api_key("k"), &versions)],
        &[synced(api_key("k"), &versions)],
    ]);
    let first = all.row(&place(0, "k")).expect("a row");
    assert_eq!(all.row(&place(1, "k")), Some(first));
    let _ = hears(&mut all, 0, &list(&[]));
    assert_eq!(all.row(&place(0, "k")), None);
    assert_eq!(all.row(&place(1, "k")).map(|row| row.lines.len()), Some(1));
}
