//! What stands on the page, and in which order.

use phone_quotas::{
    Age, Event, Funding, LimitName, PageState, Shows, Standing, Tone, WhyNoReading, WhyStale,
};
use serde_json::{Value, json};

use crate::support::{MINUTE, Phone, REAL, SECOND, account, usage, with};

fn providers(phone: &Phone) -> Vec<String> {
    let page = phone.page();
    let cards: Vec<_> = page
        .cards
        .iter()
        .map(|card| card.provider.to_string())
        .collect();
    let tiles: Vec<_> = page
        .tiles
        .iter()
        .map(|tile| tile.provider.to_string())
        .collect();
    assert_eq!(cards, tiles, "the strip has the same order");
    cards
}

/// An account whose limits have these names, lengths and numbers.
fn limits(id: &str, primary: Value, more: Value) -> Value {
    with(
        account("claude", id, 0.0, 0),
        json!({"usage": with(json!({"primary": primary}), more)}),
    )
}

fn window(used: f64, minutes: i64) -> Value {
    json!({"usedPercent": used, "windowMinutes": minutes})
}

#[test]
fn the_provider_that_ends_first_stands_first() {
    let answer = usage(&[
        account("one", "a", 10.0, 0),
        json!({"provider": "credit", "account": "a", "usage": {},
            "spend": [{"id": "p", "label": "Credit"}]}),
        account("two", "a", 95.0, 0),
        json!({"provider": "broken", "account": "a", "errorClass": "credential_rejected"}),
        account("three", "a", 10.0, 0),
        account("full", "a", 100.0, 0),
    ]);
    let phone = Phone::that_has_read(&[answer]);
    // Equal ones stay in the order of the computer, and those without a limit come last.
    let expected = ["full", "two", "one", "three", "credit", "broken"];
    assert_eq!(providers(&phone), expected);
    let shows: Vec<_> = phone
        .page()
        .tiles
        .into_iter()
        .map(|tile| tile.shows)
        .collect();
    assert_eq!(shows[4], Shows::Credit);
    assert_eq!(
        shows[5],
        Shows::NoReading,
        "it has no credit that anybody has reported"
    );
    assert!(matches!(
        shows[0],
        Shows::Limit {
            left: 0.0,
            tone: Tone::UsedUp,
            ..
        }
    ));
}

#[test]
fn the_limits_of_several_accounts_are_added_up() {
    let answer = usage(&[
        limits(
            "a",
            window(10.0, 300),
            json!({"secondary": window(120.0, 10_080),
                "extraRateWindows": [{"id": "F", "title": "7 Day (Fable)", "window": window(50.0, 10_080)}]}),
        ),
        limits(
            "b",
            window(30.0, 300),
            json!({"secondary": window(40.0, 10_080), "tertiary": window(60.0, 10_080)}),
        ),
        limits("c", window(20.0, 300), json!({})),
        json!({"provider": "claude", "account": "d", "errorClass": "credential_rejected"}),
    ]);
    let phone = Phone::that_has_read(&[answer]);
    let page = phone.page();
    let [hours, week] = &page.cards[0].together[..] else {
        panic!("only what two of them have: {:?}", page.cards[0].together);
    };
    assert_eq!((&hours.name, hours.accounts), (&LimitName::Hours(5), 3));
    assert_eq!(hours.used, [0.3, 0.2, 0.1]);
    assert!((hours.left - 2.4).abs() < 1e-9);
    // More than all is all, and of two of the same length the fuller one counts.
    assert_eq!((&week.name, week.accounts), (&LimitName::Week, 2));
    assert_eq!(week.used, [1.0, 0.6]);
    assert!((week.left - 0.4).abs() < 1e-9);
    assert_eq!(week.tone, Tone::Tight, "a fifth of it is left");
    let Shows::Limit { name, tone, .. } = &page.tiles[0].shows else {
        panic!("a number");
    };
    assert_eq!((name, *tone), (&LimitName::Week, Tone::Tight));
}

#[test]
fn colours_begin_at_eighty_and_at_a_hundred() {
    for (used, tone) in [
        (0.0, Tone::Plenty),
        (79.9, Tone::Plenty),
        (80.0, Tone::Tight),
        (99.96, Tone::Tight),
        (100.0, Tone::UsedUp),
        (103.5, Tone::UsedUp),
    ] {
        let phone = Phone::that_has_read(&[usage(&[account("claude", "a", used, 0)])]);
        let row = &phone.rows()[0];
        // The number comes out as it was reported, with its decimals.
        assert_eq!(
            (row.limits[0].used_percent, row.limits[0].tone),
            (used, tone)
        );
        assert_eq!(row.point, Some(tone));
    }
}

#[test]
fn a_limit_is_named_by_its_title_its_kind_or_its_length() {
    let names = [
        (json!({"windowKind": "five_hour"}), LimitName::Hours(5)),
        (json!({"windowKind": "daily"}), LimitName::Day),
        (json!({"windowMinutes": 1_440}), LimitName::Day),
        (json!({"windowMinutes": 10_080}), LimitName::Week),
        (
            json!({"windowKind": "monthly", "windowMinutes": 43_200}),
            LimitName::Month,
        ),
        (
            json!({"windowKind": "a new one", "windowMinutes": 43_200}),
            LimitName::Days(30),
        ),
        (json!({"windowMinutes": 180}), LimitName::Hours(3)),
        (json!({"windowMinutes": 90}), LimitName::Minutes(90)),
        (json!({"windowMinutes": 0}), LimitName::Unnamed),
        (json!({}), LimitName::Unnamed),
    ];
    for (more, name) in names {
        let window = with(json!({"usedPercent": 1}), more.clone());
        let phone = Phone::that_has_read(&[usage(&[limits("a", window, json!({}))])]);
        assert_eq!(phone.rows()[0].limits[0].name, name, "{more}");
    }
}

#[test]
fn a_limit_without_a_number_is_no_limit() {
    let window = json!({"windowMinutes": 300, "resetsAt": "2026-07-14T17:00:00Z"});
    let raw = json!({"rawUsedPercent": 52.6, "usedPercent": 53});
    let answer = usage(&[limits("a", window, json!({"secondary": raw}))]);
    let phone = Phone::that_has_read(&[answer]);
    let row = &phone.rows()[0];
    assert_eq!(row.limits.len(), 1);
    assert_eq!(row.limits[0].used_percent, 52.6, "the exact one counts");
}

#[test]
fn who_has_nothing_to_see_is_left_out_and_a_refused_sign_in_stays() {
    let broken = |provider: &str, class: &str| json!({"provider": provider, "account": "a", "errorClass": class});
    let answer = usage(&[
        broken("codebuff", "credential_absent"),
        broken("jetbrains", "no_quota_reported"),
        broken("openai-platform", "credential_rejected"),
        broken("claude", "credential_unusable"),
        broken("grok", "a_new_reason"),
        account("claude", "b", 1.0, 0),
    ]);
    let phone = Phone::that_has_read(&[answer]);
    assert_eq!(providers(&phone), ["claude", "openai-platform", "grok"]);
    let ages: Vec<_> = (phone.rows().into_iter())
        .map(|row| (row.age, row.point))
        .collect();
    assert_eq!(
        ages,
        [
            (Age::NoReading(WhyNoReading::SignInBroken), None),
            (Age::Fresh, Some(Tone::Plenty)),
            (Age::NoReading(WhyNoReading::SignInRefused), None),
            (
                Age::NoReading(WhyNoReading::Other("a_new_reason".into())),
                None
            ),
        ]
    );
}

/// The entry is written by hand, as the owner of Usage Limits describes it. The next recorded version of `quota-wire` replaces it.
#[test]
fn an_entry_that_names_no_sign_in_says_what_the_computer_has_written_for_people() {
    const SAYS: &str =
        "Two keys are stored for this provider. Keep one: remove the other in Settings.";
    let broken = |more: serde_json::Value| {
        let mut entry =
            json!({"provider": "claude", "errorClass": "credential_unusable", "error": SAYS});
        entry
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        let phone = Phone::that_has_read(&[usage(&[entry])]);
        phone.rows().first().map(|row| row.age.clone())
    };
    let says = |text: &str| Some(Age::NoReading(WhyNoReading::Says(text.into())));
    assert_eq!(broken(json!({})), says(SAYS));
    assert_eq!(broken(json!({"errorClass": null})), says(SAYS));
    assert_eq!(
        broken(json!({"error": "x".repeat(2_001)})),
        says(&format!("{}…", "x".repeat(2_000)))
    );
    // With one of the two the text is for the log.
    let is_broken = Some(Age::NoReading(WhyNoReading::SignInBroken));
    assert_eq!(broken(json!({"account": "a"})), is_broken);
    assert_eq!(broken(json!({"credentialRef": "key-1"})), is_broken);
    assert_eq!(broken(json!({"error": " "})), is_broken);
    // Whoever has never signed in there still has nothing to see.
    assert_eq!(broken(json!({"errorClass": "credential_absent"})), None);
}

#[test]
fn a_page_without_any_account_says_why() {
    let not_yet = usage(&[json!({"provider": "x", "errorClass": "no_quota_reported"})]);
    let phone = Phone::that_has_read(std::slice::from_ref(&not_yet));
    assert_eq!(
        phone.page().state,
        PageState::NotRead,
        "it can't say yet who is signed in there"
    );
    let nothing = with(not_yet, json!({"completeProviders": ["x", "claude"]}));
    let phone = Phone::that_has_read(std::slice::from_ref(&nothing));
    assert_eq!(phone.page().state, PageState::Nothing);

    let mut phone = Phone::with(2);
    assert_eq!(phone.page().state, PageState::Loading);
    let reads = phone.reads();
    phone.answers(reads[0].0, &nothing);
    assert_eq!(
        phone.page().state,
        PageState::Loading,
        "the other one can still have some"
    );
    phone.answers(reads[1].0, &json!({"what": 1}));
    assert_eq!(phone.page().state, PageState::NotRead);

    let mut phone = Phone::with(1);
    phone.computers[0].offers = Some(phone_quotas::Offers {
        reading: false,
        watch: false,
        reset: false,
    });
    phone.tells_its_computers();
    let computers = vec!["studio".into()];
    assert_eq!(phone.page().state, PageState::NotOffered { computers });
}

#[test]
fn an_account_that_cannot_be_read_costs_no_other_one() {
    let broken = with(
        account("claude", "a", 1.0, 0),
        json!({"usage": {"primary": {"usedPercent": "many"}}}),
    );
    let phone = Phone::that_has_read(&[usage(&[broken, account("grok", "b", 2.0, 0)])]);
    assert_eq!(providers(&phone), ["grok"]);
    assert_eq!(phone.page().unreadable, 1);
}

#[test]
fn credit_comes_out_as_it_was_reported() {
    let amount = |minor| json!({"minor": minor, "exponent": 2, "unit": "USD"});
    let answer = usage(&[
        json!({"provider": "x", "account": "a", "usage": {}, "spend": [
            {"id": "p", "label": "Extra", "funding": "purchased", "remaining": amount(1240), "total": amount(2000),
                "expiresAt": "2027-01-03T00:00:00Z"},
            {"id": "q", "remaining": amount(-2), "funding": "a new word"},
            {"id": "r", "funding": "granted"}
        ]}),
    ]);
    let phone = Phone::that_has_read(&[answer]);
    let row = &phone.rows()[0];
    let [extra, empty, unknown] = &row.credit[..] else {
        panic!("three pools");
    };
    assert_eq!(
        (extra.funding, extra.is_empty),
        (Some(Funding::Bought), false)
    );
    assert!((extra.used.expect("both are known") - 0.38).abs() < 1e-9);
    assert_eq!(
        extra.expires_at,
        phone_wire::read_moment("2027-01-03T00:00:00Z")
    );
    assert_eq!(
        (&*empty.label, empty.funding, empty.is_empty),
        ("q", None, true)
    );
    assert_eq!(
        (&unknown.remaining, unknown.used, unknown.is_empty),
        (&None, None, false)
    );
    assert_eq!(
        row.point,
        Some(Tone::Unknown),
        "nobody has reported a limit"
    );
}

#[test]
fn numbers_that_cannot_be_read_anew_say_since_when_and_why() {
    let stale = |class: Value| {
        let stale = json!({"stale": {"since": "2026-07-14T11:00:00Z", "class": class},
            "errorClass": "credential_rejected"});
        usage(&[with(account("codex", "a", 5.0, 0), stale)])
    };
    for (class, why) in [
        (json!("upstream_failed"), Some(WhyStale::ProviderSilent)),
        (json!("auth_failed"), Some(WhyStale::SignInRefused)),
        (json!("credential_rejected"), Some(WhyStale::SignInRefused)),
        (json!("rate_limited"), Some(WhyStale::ProviderLimits)),
        (json!("new_one"), Some(WhyStale::Other("new_one".into()))),
        (json!(null), None),
    ] {
        let phone = Phone::that_has_read(&[stale(class)]);
        let age = Age::Stale {
            read_at: Some(REAL),
            since: Some(REAL - 60 * MINUTE),
            why,
        };
        assert_eq!(phone.rows()[0].age, age);
    }
}

#[test]
fn nothing_jumps_under_a_finger() {
    let of = |one, two| usage(&[account("one", "a", one, 0), account("two", "a", two, 0)]);
    let mut phone = Phone::that_has_read(&[of(50.0, 10.0)]);
    let before = phone.page();
    phone.event(Event::Touched(true));
    phone.event(Event::Refresh);
    phone.answers(phone.read(), &of(20.0, 90.0));
    assert_eq!(phone.page(), before);
    phone.event(Event::Touched(false));
    assert_eq!(providers(&phone), ["two", "one"]);
    assert_eq!(phone.rows()[0].limits[0].used_percent, 90.0);

    // The page leaves the front, and nobody says any more that the finger has gone.
    phone.event(Event::Touched(true));
    phone.event(Event::InFront(false));
    phone.event(Event::InFront(true));
    phone.answers(phone.read(), &of(95.0, 90.0));
    assert_eq!(providers(&phone), ["one", "two"]);
}

#[test]
fn an_open_page_follows_its_account_and_not_its_place() {
    let person = |id: &str, used| with(account("codex", "ws", used, 0), json!({"personId": id}));
    let mut phone = Phone::that_has_read(&[usage(&[person("ada", 10.0), person("bob", 20.0)])]);
    let key = phone.rows()[1].key.clone();
    assert_eq!(phone.open(&key).row.limits[0].used_percent, 20.0);

    phone.event(Event::Refresh);
    phone.answers(
        phone.read(),
        &usage(&[person("bob", 30.0), person("ada", 10.0)]),
    );
    let page = phone.quotas.account().expect("it's open");
    assert_eq!(
        (page.row.limits[0].used_percent, page.standing),
        (30.0, Standing::Here)
    );

    // Its person isn't named any more. The page keeps what it knew, and nobody guesses who it is now.
    phone.event(Event::Refresh);
    phone.answers(phone.read(), &usage(&[account("codex", "ws", 99.0, 0)]));
    let page = phone.quotas.account().expect("it's open");
    assert_eq!(page.row.limits[0].used_percent, 30.0);
    assert_eq!(page.standing, Standing::ChooseAgain);

    phone.event(Event::Refresh);
    let nobody = with(usage(&[]), json!({"completeProviders": ["codex"]}));
    phone.answers(phone.read(), &nobody);
    let page = phone.quotas.account().expect("it's open");
    assert_eq!((page.standing, page.resets), (Standing::Gone, None));
    phone.event(Event::Close);
    assert_eq!(phone.quotas.account(), None);
}

#[test]
fn the_numbers_of_a_computer_that_is_away_say_how_old_they_are() {
    let mut phone = Phone::that_has_read(&[usage(&[account("claude", "a", 5.0, 0)])]);
    phone.computers[0].is_here = false;
    phone.tells_its_computers();
    phone.wait(6 * SECOND - 1);
    assert_eq!(phone.rows()[0].age, Age::Fresh, "a short drop never shows");
    assert!(!phone.page().refresh_failed);
    phone.wait(1);
    assert_eq!(
        phone.rows()[0].age,
        Age::Old {
            read_at: Some(REAL)
        }
    );
    assert!(phone.page().refresh_failed);

    phone.computers[0].is_here = true;
    phone.tells_its_computers();
    assert_eq!(phone.rows()[0].age, Age::Fresh);
    phone.event(Event::Read(phone.read(), phone_quotas::Came::NoAnswer));
    assert_eq!(
        phone.rows()[0].age,
        Age::Old {
            read_at: Some(REAL)
        }
    );
    assert_eq!(
        phone.rows()[0].limits[0].used_percent,
        5.0,
        "the last ones stay"
    );
}

/// After a restart, or while the vault is locked, a computer knows nothing about its accounts, and says so.
#[test]
fn an_account_only_goes_when_the_computer_knows_that_it_has_gone() {
    let of = |complete: &[&str], accounts: &[Value]| {
        with(usage(accounts), json!({"completeProviders": complete}))
    };
    let (one, two) = (
        account("claude", "one", 40.0, 0),
        account("claude", "two", 5.0, 0),
    );
    let key = json!({"provider": "openrouter", "credentialRef": "key", "fetchedAt": one["fetchedAt"],
        "usage": {"primary": {"usedPercent": 1, "windowMinutes": 300}}});
    let all = of(&["claude"], &[one.clone(), two.clone(), key]);
    let mut phone = Phone::that_has_read(&[all]);
    let reads = |phone: &mut Phone, answer: Value| {
        phone.event(Event::Refresh);
        phone.answers(phone.read(), &answer);
        let rows = phone.rows().into_iter();
        rows.map(|row| (row.limits[0].used_percent, row.age))
            .collect::<Vec<_>>()
    };
    let old = Age::Old {
        read_at: Some(REAL),
    };

    // It says nothing at all: the accounts stay, as old ones. A key without a name isn't known to be the same one, and goes.
    let kept = [(40.0, old.clone()), (5.0, old.clone())];
    assert_eq!(reads(&mut phone, of(&[], &[])), kept);
    assert_eq!(reads(&mut phone, of(&["codex"], &[])), kept, "still");
    assert_eq!(phone.page().state, PageState::Ready);

    // One of them is there again.
    let one_is_back = [(40.0, Age::Fresh), (5.0, old)];
    assert_eq!(
        reads(&mut phone, of(&[], std::slice::from_ref(&one))),
        one_is_back
    );

    // Somebody has signed out of the other one.
    assert_eq!(
        reads(&mut phone, of(&["claude"], &[one])),
        [(40.0, Age::Fresh)]
    );
    assert_eq!(reads(&mut phone, of(&["claude"], &[])), []);
    assert_eq!(phone.page().state, PageState::Nothing);
}
