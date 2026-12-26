//! What a computer can send, and what it costs if something in it is broken.

use crate::support::*;

fn count_unreadable(all: &SignIns) -> u32 {
    let counts = all.page(NOW).notes.into_iter().map(|note| match note {
        Note::RowsUnreadable { count, .. } => count,
        _ => 0,
    });
    counts.sum()
}

#[test]
fn a_broken_row_costs_itself_and_is_counted() {
    let broken = [
        json!("a text"),
        json!(null),
        without(api_key("x"), "id"),
        without(api_key("x"), "incarnation"),
        without(api_key("x"), "status"),
        without(api_key("x"), "kind"),
        without(api_key("x"), "name"),
        with(api_key("x"), json!({"id": 7})),
        with(api_key("x"), json!({"id": "x".repeat(2_000)})),
        // Without its versions, no change of this key could name the right ones.
        with(api_key("x"), json!({"sync": null})),
        with(api_key("x"), json!({"sync": {"items": "none"}})),
        with(api_key("x"), json!({"sync": {"items": [{"item_id": "i"}]}})),
        with(api_key("x"), json!({"sync_conflict": {}})),
    ];
    let mut sent = vec![api_key("before")];
    sent.extend(broken.iter().cloned());
    sent.push(api_key("after"));
    let all = one_with(&sent);
    assert_eq!(rows(&all).len(), 2);
    assert_eq!(count_unreadable(&all), u32::try_from(broken.len()).unwrap());
    // "x" isn't there, and nobody can say that it's gone.
    assert_eq!(all.sign_in(&place(0, "x")).shows, Shows::NotKnown);
}

#[test]
fn unknown_words_never_cost_the_row() {
    let new = with(
        api_key("x"),
        json!({
            "kind": "passkey", "category": "robots", "status": {"state": "on_holiday", "reason": 5},
            "condition": {"reason": "new_moon"}, "charge_basis": "barter", "charge_basis_source": "somebody",
            "plan": {"tier": "gold", "source": "stars"}, "setup": "nothing", "unheard_of": {"a": [1]},
            "this_computer_only": false,
        }),
    );
    let all = one_with(&[new]);
    assert_eq!(count_unreadable(&all), 0);
    let shown = details(&all, &place(0, "x"));
    assert_eq!(shown.standing, Standing::Unknown);
    assert_eq!(
        shown.what,
        What::Other {
            label: Some("x".into())
        }
    );
    let cost = ShownCost {
        cost: None,
        by_person: false,
    };
    assert_eq!(shown.cost, Some(cost));
    assert_eq!(
        shown.plan,
        Some(Plan {
            name: "gold".into(),
            by_person: false
        })
    );
    assert_eq!(all.page(NOW).groups[0].kind, GroupKind::Other);
}

/// What is broken beside a row must never make it look better, or like somebody else's.
#[test]
fn a_broken_part_is_taken_for_the_worse() {
    let all = one_with(&[
        with(api_key("condition"), json!({"condition": "it is stopped"})),
        with(account("copy"), json!({"home_computer": 5})),
        with(
            api_key("permissions"),
            json!({"permissions": ["cg_1", 7], "permission_labels": []}),
        ),
        with(api_key("no-permissions"), json!({"permissions": 5})),
        with(api_key("only-here"), json!({"this_computer_only": "yes"})),
    ]);
    let shown = |id| details(&all, &place(0, id));
    let reason = ConditionReason::Other;
    let stopped = Standing::Condition {
        reason,
        provider: "OpenAI".into(),
    };
    assert_eq!(shown("condition").standing, stopped);
    let copy = shown("copy");
    let home = Home {
        computer: None,
        place: None,
    };
    assert_eq!(
        copy.what,
        What::Copy {
            home,
            check: HomeCheck::NotYet
        }
    );
    assert!(copy.actions.is_empty() && !copy.can_change);
    assert_eq!(
        (
            shown("permissions").access_unnamed,
            shown("no-permissions").access_unnamed
        ),
        (2, 1)
    );
    assert!(shown("only-here").only_here);
}

#[test]
fn texts_have_an_end_and_never_mislead() {
    let all = one_with(&[with(
        account("x"),
        json!({"name": format!("Mail\u{202e}box\n{}", "e".repeat(400)), "label": "  \u{2066}  ",
            "identity": "ada@example.com"}),
    )]);
    let shown = details(&all, &place(0, "x"));
    assert!(shown.name.starts_with("Mail box e") && shown.name.ends_with("e…"));
    assert_eq!(shown.name.chars().count(), 255);
    assert_eq!(shown.what, What::Account { label: None });
    assert_eq!(shown.signed_in_as.as_deref(), Some("ada@example.com"));
    // Without a name a row is called by its id.
    let all = one_with(&[with(api_key("x"), json!({"name": " "}))]);
    assert_eq!(&*only(&all).names[0], "x");
}

#[test]
fn only_a_plain_page_of_the_provider_is_opened() {
    let link = |link: &str| {
        let condition =
            json!({"reason": "provider_verification_required", "since_ms": 1, "action_url": link});
        let all = one_with(&[with(account("x"), json!({"condition": condition}))]);
        details(&all, &place(0, "x")).link
    };
    let good = "https://accounts.example.com/confirm?for=1#now";
    assert_eq!(link(good).as_deref(), Some(good));
    for bad in [
        "http://accounts.example.com",
        "javascript:alert(1)",
        "https://",
        "https:///confirm",
        "https://accounts.example.com@evil.example/",
        "https://accounts.example.com/a b",
        "https://accounts.example.com\\@evil.example/",
        "https://accounts.example.com/\u{202e}",
        &format!("https://accounts.example.com/{}", "a".repeat(3_000)),
    ] {
        assert_eq!(link(bad), None, "{bad}");
    }
}

/// Two rows with one id are both there, and no change could say which one it means.
#[test]
fn an_id_that_comes_twice_offers_no_change() {
    let versions = [version("i", 1, 0)];
    let twice = [
        synced(api_key("x"), &versions),
        in_state(synced(api_key("x"), &versions), "signed_out"),
    ];
    let mut all = with_lists(&[&twice, &[synced(api_key("x"), &versions)]]);
    assert_eq!(on(&all), [["studio"], ["studio"], ["mbp"]]);
    let places: Vec<Place> = rows(&all).into_iter().map(|row| row.place).collect();
    assert_ne!(places[0], places[1]);
    for (place, standing) in places.iter().zip([Standing::Works, Standing::SignedOut]) {
        let shown = details(&all, place);
        assert_eq!(shown.standing, standing);
        assert!(!shown.can_change);
        for action in &shown.actions {
            assert_eq!(all.tap(&shown.seen, action), Orders::default());
        }
    }
    assert!(details(&all, &places[2]).can_change);
}

#[test]
fn what_is_no_list_changes_nothing_that_is_known() {
    for body in [
        "",
        "[]",
        "{",
        r#"{"result": 5}"#,
        r#"{"result": {"version": "v"}}"#,
        r#"{"result": {"rows": {}}}"#,
        r#"{"result": {"error": {"class": "transient"}}}"#,
    ] {
        let mut all = one_with(&[api_key("x")]);
        let heard = hears(&mut all, 0, body.as_bytes());
        assert!(heard.unexpected.is_some(), "{body}");
        assert_eq!(rows(&all).len(), 1);
        let note = &all.page(NOW).notes[0];
        assert!(
            matches!(
                note,
                Note::CantRead {
                    since: Some(NOW),
                    ..
                }
            ),
            "{note:?}"
        );
    }
}
