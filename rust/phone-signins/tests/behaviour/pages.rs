//! The list, the page of one sign-in, and what isn't known.

use crate::support::*;

#[test]
fn everything_is_read_when_the_page_opens_and_when_the_app_comes_back() {
    let mut all = SignIns::new();
    assert_eq!(
        all.set_computers(vec![computer(0), computer(1)]),
        Orders::default()
    );
    assert_eq!(all.comes_back(), Orders::default(), "no page is open");
    assert_eq!(all.connected(&key(0)), Orders::default());
    let orders = all.open();
    let asked: Vec<_> = orders
        .asks
        .iter()
        .map(|ask| (&ask.computer, ask.what, &*ask.params))
        .collect();
    assert_eq!(
        asked,
        [(&key(0), Asked::List, "{}"), (&key(1), Asked::List, "{}")]
    );
    assert_eq!(
        (Asked::List.service(), Asked::List.operation()),
        ("claustrum", "connectors.list")
    );
    assert_eq!(
        (Asked::Prices.service(), Asked::Prices.operation()),
        ("fusiform", "plan.prices")
    );
    let page = all.page(NOW);
    assert!(page.is_reading && !page.nothing);
    assert_eq!(page.notes.len(), 2);
    assert!(
        page.notes
            .iter()
            .all(|note| matches!(note, Note::NotYetRead(_)))
    );

    let _ = all.heard(orders.asks[0].id, Came::Answer(&list(&[])), NOW);
    let _ = all.heard(orders.asks[1].id, Came::NoAnswer, NOW);
    let page = all.page(NOW);
    assert!(
        !page.is_reading && !page.nothing,
        "one of them hasn't said anything"
    );
    // Only the one that hasn't answered is asked when it's there again.
    assert_eq!(all.connected(&key(0)), Orders::default());
    let orders = all.connected(&key(1));
    let _ = all.heard(orders.asks[0].id, Came::Answer(&list(&[])), NOW);
    assert!(all.page(NOW).nothing);
    assert_eq!(all.comes_back().asks.len(), 2);
    all.close();
    assert_eq!(all.comes_back(), Orders::default());
}

/// The page is closed before the computer has answered, and its caller waits no longer.
#[test]
fn a_reading_that_was_given_up_says_nothing_about_the_computer() {
    let (mut all, asks) = paired(1);
    all.close();
    assert!(all.forgets(asks[0].id));
    let orders = all.open();
    let notes = all.page(NOW).notes;
    assert!(matches!(notes[..], [Note::NotYetRead(_)]), "{notes:?}");
    let _ = all.heard(
        the_list_of(&orders, 0),
        Came::Answer(&list(&[api_key("x")])),
        NOW,
    );
    let page = all.page(NOW);
    assert!(!page.is_reading && page.notes.is_empty());
}

#[test]
fn the_last_list_of_a_silent_computer_stays_and_offers_nothing() {
    let mut all = with_lists(&[&[api_key("x")], &[api_key("y")]]);
    let orders = all.comes_back();
    // While the new list is on its way, everything goes on working.
    assert!(details(&all, &place(0, "x")).can_change);
    let _ = all.heard(orders.asks[0].id, Came::NoAnswer, NOW + 9 * MINUTE);
    let _ = all.heard(
        orders.asks[1].id,
        Came::Answer(&list(&[api_key("y")])),
        NOW + 9 * MINUTE,
    );
    let page = all.page(NOW + 10 * MINUTE);
    let [Note::Silent { computer, since }] = &page.notes[..] else {
        panic!("{:?}", page.notes);
    };
    assert_eq!((&*computer.name, *since), ("studio", Some(NOW)));
    assert_eq!(page.checked_at, None, "the other one was read a minute ago");
    assert_eq!(on(&all), [["studio"], ["mbp"]]);
    let shown = details(&all, &place(0, "x"));
    let offered = [Action::SignOut, Action::KeepOnlyHere, Action::Delete];
    assert!(!shown.can_change && shown.actions == offered);
    assert_eq!(all.tap(&shown.seen, &Action::Delete), Orders::default());
    assert_eq!(change(&all, &place(0, "x")), None);
    assert!(details(&all, &place(1, "y")).can_change);
}

#[test]
fn the_age_of_a_list_is_said_after_five_minutes() {
    let mut all = one_with(&[api_key("x")]);
    let page = all.page(NOW + 5 * MINUTE - 1);
    assert_eq!(
        (page.checked_at, page.changes_at),
        (None, Some(NOW + 5 * MINUTE))
    );
    let page = all.page(NOW + 5 * MINUTE);
    assert_eq!((page.checked_at, page.changes_at), (Some(NOW), None));
    let orders = all.comes_back();
    assert_eq!(
        all.page(NOW + 6 * MINUTE).checked_at,
        Some(NOW),
        "the new list isn't there yet"
    );
    let _ = all.heard(
        orders.asks[0].id,
        Came::Answer(&list(&[api_key("x")])),
        NOW + 6 * MINUTE,
    );
    assert_eq!(all.page(NOW + 6 * MINUTE).checked_at, None);
}

#[test]
fn an_older_answer_never_replaces_a_newer_one() {
    let mut all = one_with(&[]);
    let first = all.comes_back().asks.remove(0);
    let second = all.comes_back().asks.remove(0);
    let _ = all.heard(second.id, Came::Answer(&list(&[api_key("new")])), NOW);
    let _ = all.heard(first.id, Came::Answer(&list(&[api_key("old")])), NOW);
    assert_eq!(only(&all).place, place(0, "new"));
    // The same one a second time, and one that nobody has asked.
    let _ = all.heard(second.id, Came::NoAnswer, NOW);
    assert!(all.page(NOW).notes.is_empty());
}

#[test]
fn a_computer_that_shows_a_phone_nothing_takes_its_rows_back() {
    let refused: &[u8] =
        br#"{"result": {"error": {"code": "phone_access_off", "class": "permanent"}}}"#;
    for came in [Came::Answer(refused), Came::Refused("phone_access_off")] {
        let mut all = one_with(&[api_key("x")]);
        let ask = the_list_of(&all.comes_back(), 0);
        let _ = all.heard(ask, came, NOW);
        let page = all.page(NOW);
        assert!(page.groups.is_empty() && !page.nothing);
        assert!(matches!(&page.notes[..], [Note::PhoneAccessOff(_)]));
        assert_eq!(all.sign_in(&place(0, "x")).shows, Shows::NotKnown);
    }
    // Any other refusal only says that there's no list now.
    let mut all = one_with(&[api_key("x")]);
    let ask = the_list_of(&all.comes_back(), 0);
    let _ = all.heard(ask, Came::Refused("store_error"), NOW);
    assert_eq!(rows(&all).len(), 1);
    assert!(matches!(
        &all.page(NOW).notes[..],
        [Note::CantRead {
            since: Some(NOW),
            ..
        }]
    ));
}

#[test]
fn what_a_computer_offers_decides_what_is_asked_and_shown() {
    let mut all = SignIns::new();
    let offers = |offers: Option<Offers>| Computer {
        offers,
        ..computer(0)
    };
    let _ = all.set_computers(vec![offers(Some(Offers::of(["agent.details"])))]);
    assert_eq!(all.open(), Orders::default(), "it has no vault");
    assert!(matches!(&all.page(NOW).notes[..], [Note::NotOffered(_)]));
    assert!(!all.page(NOW).nothing);
    // An older vault has a list and lets nobody change it.
    let orders = all.set_computers(vec![offers(Some(Offers::of(["connectors.list"])))]);
    let ask = the_list_of(&orders, 0);
    let _ = all.heard(ask, Came::Answer(&list(&[api_key("x")])), NOW);
    let shown = details(&all, &place(0, "x"));
    assert!(shown.read_only && shown.actions.is_empty() && !shown.cost_opens && !shown.plan_opens);
    assert_eq!(all.tap(&shown.seen, &Action::Delete), Orders::default());
    // As long as nobody knows what it offers, nothing can be changed either, but nobody says that it never can.
    let _ = all.set_computers(vec![offers(None)]);
    let shown = details(&all, &place(0, "x"));
    assert!(!shown.read_only && shown.actions.is_empty());
    let one = Offers::of(["connectors.list", "manage.logout"]);
    let _ = all.set_computers(vec![offers(Some(one))]);
    assert_eq!(details(&all, &place(0, "x")).actions, [Action::SignOut]);
}

/// Its service was updated for a moment, and just then the person pulled the page. The list that is here is from before, so it can say
/// something that isn't so any more, and a change whose answer was lost waits for the next one.
#[test]
fn a_list_that_is_offered_again_is_read_again() {
    let mut all = one_with(&[api_key("x")]);
    let without = Computer {
        offers: Some(Offers::of(["agent.details"])),
        ..computer(0)
    };
    assert_eq!(all.set_computers(vec![without]), Orders::default());
    assert_eq!(
        all.comes_back(),
        Orders::default(),
        "there's nothing to ask"
    );
    let orders = all.set_computers(vec![computer(0)]);
    let ask = the_list_of(&orders, 0);
    let _ = all.heard(ask, Came::Answer(&list(&[api_key("y")])), NOW);
    assert_eq!(rows(&all).len(), 1);
    assert_eq!(details(&all, &place(0, "y")).seen.place(), &place(0, "y"));
}

#[test]
fn a_page_offers_what_its_row_needs() {
    let condition = |reason: &str| {
        let link = "https://example.com/confirm";
        with(
            account("x"),
            json!({"condition": {"reason": reason, "since_ms": 1, "action_url": link}}),
        )
    };
    let confirm = |confirmed| {
        vec![
            Action::ClearCondition { confirmed },
            Action::SignOut,
            Action::Delete,
        ]
    };
    let plain = vec![Action::SignOut, Action::Delete];
    for (row, actions, fix) in [
        (account("x"), plain.clone(), None),
        (
            in_state(account("x"), "needs_sign_in"),
            plain.clone(),
            Some(Fix::SignInAgain),
        ),
        (
            in_state(api_key("x"), "key_refused"),
            vec![Action::SignOut, Action::KeepOnlyHere, Action::Delete],
            Some(Fix::ReplaceKey),
        ),
        (in_state(account("x"), "damaged"), plain.clone(), None),
        (
            in_state(account("x"), "signed_out"),
            vec![Action::TurnBackOn, Action::Delete],
            None,
        ),
        (
            condition("provider_verification_required"),
            confirm(true),
            None,
        ),
        (condition("provider_ineligible"), confirm(false), None),
        (condition("something_new"), confirm(false), None),
        // The condition says nothing as long as nobody is signed in.
        (
            in_state(condition("provider_ineligible"), "needs_sign_in"),
            plain,
            Some(Fix::SignInAgain),
        ),
    ] {
        let shown = details(&one_with(std::slice::from_ref(&row)), &place(0, "x"));
        assert_eq!((shown.actions, shown.fix), (actions, fix), "{row}");
    }
}

#[test]
fn a_copy_offers_nothing_and_leads_to_its_home() {
    let copy = allowed(
        in_state(copy_of("a", &vault(1)), "needs_sign_in"),
        &[("cg_1", "Pi")],
    );
    let all = with_lists(&[&[with(copy, json!({"plan": {"tier": "pro"}}))], &[]]);
    let shown = details(&all, &place(0, "a"));
    let What::Copy { home, .. } = &shown.what else {
        panic!("{:?}", shown.what)
    };
    assert_eq!(home.place, Some(place(1, "a")));
    assert_eq!(
        home.computer.as_ref().map(|computer| &*computer.name),
        Some("mbp")
    );
    assert!(shown.actions.is_empty() && shown.access.is_empty() && !shown.can_change);
    assert!(!shown.cost_opens && !shown.plan_opens && shown.cost.is_none() && shown.fix.is_none());
    // The way leads to a page that says what is known there.
    assert_eq!(all.sign_in(&place(1, "a")).shows, Shows::Gone);
    let mut all = all;
    for action in [
        Action::SignOut,
        Action::Delete,
        Action::RemoveAccess("cg_1".into()),
    ] {
        assert_eq!(all.tap(&shown.seen, &action), Orders::default());
    }
    all.open_cost(&shown.seen);
    assert_eq!(all.sheet(), None);
}

#[test]
fn a_page_shows_who_is_signed_in_and_who_may_use_it() {
    let row = allowed(
        with(
            account("x"),
            json!({"identity": "ada@example.com", "label": "work"}),
        ),
        &[("cg_1", "Pi"), ("flow_1", "An automation")],
    );
    let all = one_with(&[row, with(account("y"), json!({"label": "home"}))]);
    let shown = details(&all, &place(0, "x"));
    assert_eq!(shown.signed_in_as.as_deref(), Some("ada@example.com"));
    assert_eq!(
        shown.what,
        What::Account {
            label: Some("work".into())
        }
    );
    let access: Vec<_> = shown
        .access
        .iter()
        .map(|one| (&*one.name, one.can_remove))
        .collect();
    assert_eq!(
        access,
        [("Pi", true), ("An automation", false)],
        "the vault only takes its own back"
    );
    assert_eq!(
        details(&all, &place(0, "y")).signed_in_as.as_deref(),
        Some("home")
    );
    assert!(all.access(&place(0, "x"), "cg_1").access.is_some());
    let gone = all.access(&place(0, "x"), "cg_2");
    assert!(gone.is_gone && gone.access.is_none());
}

#[test]
fn a_search_finds_each_word_wherever_it_stands() {
    let zoe = with(
        account("a"),
        json!({"label": "Zoë", "identity": "zoe@example.com", "plan": {"tier": "t", "name": "Ultra"}}),
    );
    let all = with_lists(&[
        &[zoe, api_key("work")],
        &[copy_of("b", &vault(0)), api_key("home")],
    ]);
    let found = |text: &str| -> Vec<Place> {
        let groups = all.search(text, NOW).groups;
        groups
            .into_iter()
            .flat_map(|group| group.rows)
            .map(|row| row.place)
            .collect()
    };
    let (a, b, work, home) = (
        place(0, "a"),
        place(1, "b"),
        place(0, "work"),
        place(1, "home"),
    );
    assert_eq!(found("ZOE"), std::slice::from_ref(&a));
    assert_eq!(found("example.com"), std::slice::from_ref(&a));
    assert_eq!(found("ultra claude"), std::slice::from_ref(&a));
    assert_eq!(found("openai"), [work.clone(), home.clone()]);
    assert_eq!(found("mbp"), [b.clone(), home.clone()]);
    assert_eq!(
        found("studio"),
        [a.clone(), work.clone(), b.clone()],
        "a copy is found by its home, too"
    );
    assert_eq!(found(" "), [a, work, b, home]);
    assert!(found("nothing").is_empty() && found("openai\nwork x").is_empty());
}

#[test]
fn two_computers_with_one_name_are_told_apart() {
    let mut all = SignIns::new();
    let named = |index| Computer {
        name: "mac".into(),
        ..computer(index)
    };
    let _ = all.set_computers(vec![named(0), named(1), computer(2)]);
    let _ = all.open();
    let marks: Vec<_> = (all.page(NOW).notes.into_iter())
        .map(|note| match note {
            Note::NotYetRead(computer) => computer.mark.as_ref().map(ToString::to_string),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        marks,
        [
            Some("key-of-s".to_owned()),
            Some("key-of-m".to_owned()),
            None
        ]
    );
}

#[test]
fn an_unpaired_computer_takes_everything_with_it() {
    let mut all = with_lists(&[&[api_key("x")], &[api_key("y")]]);
    let shown = details(&all, &place(0, "x"));
    let call = the_call(all.tap(&shown.seen, &Action::SignOut));
    let ask = the_list_of(&all.comes_back(), 0);
    let _ = all.set_computers(vec![computer(1)]);
    assert_eq!(on(&all), [["mbp"]]);
    let page = all.sign_in(&place(0, "x"));
    assert_eq!(
        (page.shows, page.computer, page.change),
        (Shows::Gone, None, None)
    );
    // It's paired again, and what was meant for the old pairing means nothing.
    let orders = all.set_computers(vec![computer(0), computer(1)]);
    assert_eq!(orders.asks.len(), 1);
    assert_eq!(
        all.heard(ask, Came::Answer(&list(&[api_key("x")])), NOW),
        Heard::default()
    );
    let done = br#"{"state_changed": true}"#;
    assert_eq!(all.ended(call.id, End::Answer(done)), Heard::default());
    assert_eq!(on(&all), [["mbp"]]);
    let _ = all.heard(orders.asks[0].id, Came::Answer(&list(&[api_key("x")])), NOW);
    assert_eq!(
        all.tap(&shown.seen, &Action::SignOut),
        Orders::default(),
        "that was another row"
    );
}
