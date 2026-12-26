//! One account stands there once, and always with the numbers of one reading.

use phone_quotas::{AccountKey, Age, ComputerKey, Event, Standing, Tone, WhyStale};
use serde_json::{Value, json};

use crate::support::{MINUTE, Phone, account, usage, with};

/// What each row shows: the account, how much is used, and whose reading it is.
fn rows(answers: &[Value]) -> Vec<(f64, String, Vec<String>)> {
    let mut phone = Phone::that_has_read(answers);
    let keys: Vec<AccountKey> = phone.rows().into_iter().map(|row| row.key).collect();
    let mut rows = Vec::new();
    for key in keys {
        let page = phone.open(&key);
        let used = page
            .row
            .limits
            .first()
            .map_or(-1.0, |limit| limit.used_percent);
        let computers = page.computers.iter().map(|key| key.to_string());
        rows.push((used, page.read_by.to_string(), computers.collect()));
    }
    rows
}

fn on(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn an_account_of_three_computers_is_one_row_with_the_newest_reading() {
    let of = |used, read_at| usage(&[account("claude", "a", used, read_at)]);
    let found = rows(&[of(10.0, MINUTE), of(30.0, 3 * MINUTE), of(20.0, 2 * MINUTE)]);
    let all = on(&["studio", "laptop", "attic"]);
    assert_eq!(found, [(30.0, "laptop".into(), all)]);
}

#[test]
fn what_differs_in_one_byte_is_another_account() {
    let a = account("claude", "a", 1.0, 0);
    for other in [
        account("claude", "A", 1.0, 0),
        account("claude", "a ", 1.0, 0),
        account("claude-console", "a", 1.0, 0),
        with(a.clone(), json!({"personId": "p"})),
    ] {
        let info = json!({"accountInfo": {"email": "ada@example.com"}, "credentialRef": "same"});
        let (one, other) = (with(a.clone(), info.clone()), with(other, info));
        assert_eq!(rows(&[usage(&[one]), usage(&[other])]).len(), 2);
    }
}

#[test]
fn a_row_without_an_account_is_never_joined() {
    for missing in [json!({"account": null}), json!({"account": ""})] {
        let key = with(account("openrouter", "", 1.0, 0), missing);
        // Not even two on one computer.
        let found = rows(&[usage(&[key.clone(), key.clone()]), usage(&[key])]);
        let whose: Vec<_> = found.iter().map(|(_, from, _)| from.as_str()).collect();
        assert_eq!(whose, ["studio", "studio", "laptop"]);
    }
}

#[test]
fn a_chatgpt_row_without_a_person_is_joined_with_nothing() {
    let nobody = account("codex", "ws", 1.0, 0);
    let ada = with(nobody.clone(), json!({"personId": "ada"}));
    let bob = with(nobody.clone(), json!({"personId": "bob"}));
    let answers = [
        usage(std::slice::from_ref(&nobody)),
        usage(&[ada.clone(), bob]),
        usage(&[nobody, ada]),
    ];
    let found = rows(&answers);
    let computers: Vec<_> = found.into_iter().map(|(.., computers)| computers).collect();
    assert_eq!(
        computers,
        [
            on(&["studio"]),
            on(&["laptop", "attic"]),
            on(&["laptop"]),
            on(&["attic"])
        ]
    );
}

#[test]
fn a_sound_reading_counts_before_a_newer_one_with_a_trouble_for_a_quarter_of_an_hour() {
    let newest = 60 * MINUTE;
    for trouble in [
        json!({"stale": {"since": "2026-07-14T12:00:00Z", "class": "upstream_failed"}}),
        json!({"errorClass": "credential_rejected"}),
    ] {
        for (older, counts) in [(15 * MINUTE, 20.0), (15 * MINUTE + 1, 10.0)] {
            let bad = with(account("claude", "a", 10.0, newest), trouble.clone());
            let good = account("claude", "a", 20.0, newest - older);
            let found = rows(&[
                usage(std::slice::from_ref(&bad)),
                usage(std::slice::from_ref(&good)),
            ]);
            assert_eq!(found[0].0, counts, "{older}");
            let found = rows(&[usage(&[good]), usage(&[bad])]);
            assert_eq!(found[0].0, counts, "{older}");
        }
    }
}

#[test]
fn a_computer_without_any_reading_of_it_takes_nothing_away() {
    let broken = json!({"provider": "claude", "account": "a", "errorClass": "credential_rejected"});
    let good = account("claude", "a", 20.0, 0);
    let found = rows(&[usage(&[broken]), usage(&[good])]);
    assert_eq!(found, [(20.0, "laptop".into(), on(&["studio", "laptop"]))]);
}

/// The whole entry counts. Its credit and its resets aren't mixed with those of another reading.
#[test]
fn nothing_is_put_together_from_two_readings() {
    let pool = |minor| json!({"id": "p", "label": "Credit", "remaining": {"minor": minor, "exponent": 2, "unit": "USD"}});
    let old = with(
        account("claude", "a", 10.0, 0),
        json!({"spend": [pool(500), pool(100)], "savedResets": {"availableCount": 3}}),
    );
    let new = with(
        account("claude", "a", 20.0, 1),
        json!({"spend": [pool(400)]}),
    );
    let phone = Phone::that_has_read(&[usage(&[old]), usage(&[new])]);
    let row = &phone.rows()[0];
    assert_eq!((row.credit.len(), row.saved_resets), (1, 0));
    assert_eq!(
        row.credit[0].remaining.as_ref().map(|left| left.minor),
        Some(400)
    );
}

#[test]
fn an_older_answer_after_a_newer_one_changes_nothing() {
    let mut phone = Phone::that_has_read(&[usage(&[account("claude", "a", 50.0, 5 * MINUTE)])]);
    phone.event(Event::Refresh);
    let stale = json!({"stale": {"class": "upstream_failed"}});
    let older = with(account("claude", "a", 10.0, 4 * MINUTE), stale);
    phone.answers(phone.read(), &usage(&[older, account("grok", "b", 1.0, 0)]));
    let rows = phone.rows();
    assert_eq!(rows[1].limits[0].used_percent, 1.0, "the rest of it counts");
    let claude = &rows[0];
    assert_eq!(
        (claude.limits[0].used_percent, &claude.age),
        (50.0, &Age::Fresh)
    );

    // The same moment with a trouble is news: the computer couldn't read it anew.
    phone.event(Event::Refresh);
    let stale = json!({"stale": {"class": "rate_limited"}});
    let same = with(account("claude", "a", 50.0, 5 * MINUTE), stale);
    phone.answers(phone.read(), &usage(&[same]));
    let why = Some(WhyStale::ProviderLimits);
    assert!(matches!(&phone.rows()[0].age, Age::Stale { why: its, .. } if *its == why));
}

#[test]
fn a_computer_that_is_unpaired_takes_its_numbers_along() {
    let of = |used, read_at| usage(&[account("claude", "a", used, read_at)]);
    let mut phone = Phone::that_has_read(&[of(10.0, 0), of(100.0, 1)]);
    let key = phone.rows()[0].key.clone();
    assert_eq!(phone.open(&key).row.point, Some(Tone::UsedUp));
    phone.computers.pop();
    phone.tells_its_computers();
    let page = phone.quotas.account().expect("it's the same account");
    assert_eq!(page.row.limits[0].used_percent, 10.0);
    assert_eq!(page.read_by, ComputerKey::from("studio"));
    assert_eq!(page.computers.len(), 1);
}

/// An id of a key has 32 of these characters.
fn id(name: &str) -> String {
    let digits: String = name.bytes().map(|byte| format!("{byte:02x}")).collect();
    format!("{digits:0>32}")
}

/// A stored key of a provider that doesn't say whose it is.
fn stored(
    same_key: Option<&str>,
    label: Option<&str>,
    used: f64,
    read_at: phone_quotas::Millis,
) -> Value {
    let mut key = account("deepseek", "", used, read_at);
    let members = key.as_object_mut().expect("an object");
    members.remove("account");
    if let Some(name) = same_key {
        members.insert("sameKey".to_owned(), json!(id(name)));
    }
    if let Some(label) = label {
        members.insert("label".to_owned(), json!(label));
    }
    key
}

fn names(phone: &Phone) -> Vec<Option<String>> {
    let rows = phone.rows().into_iter();
    rows.map(|row| row.name.map(|name| name.to_string()))
        .collect()
}

#[test]
fn each_stored_key_has_its_line_and_nothing_is_added_up() {
    let bare = stored(Some("k1"), None, 10.0, 0);
    let server = stored(Some("k2"), Some("server"), 70.0, 0);
    let phone = Phone::that_has_read(&[usage(&[bare, server])]);
    assert_eq!(names(&phone), [None, Some("Deepseek · server".into())]);
    let page = phone.page();
    let card = &page.cards[0];
    assert_eq!((&card.together[..], card.known, card.keys), (&[][..], 0, 2));
    let used = |place: usize| page.cards[0].accounts[place].limits[0].used_percent;
    assert_eq!((used(0), used(1)), (10.0, 70.0));
}

/// Beside accounts that are known they aren't counted either.
#[test]
fn a_key_does_not_count_among_accounts() {
    let known = |id, used| account("deepseek", id, used, 0);
    let key = stored(Some("k1"), None, 100.0, 0);
    let answers = [usage(&[known("a", 20.0), key.clone(), known("b", 60.0)])];
    let phone = Phone::that_has_read(&answers);
    let card = &phone.page().cards[0];
    let together = &card.together[0];
    assert_eq!((together.accounts, &together.used), (2, &vec![0.6, 0.2]));
    assert_eq!((card.known, card.keys), (2, 1));
    let phone = Phone::that_has_read(&[usage(&[known("a", 20.0), key])]);
    assert_eq!(phone.page().cards[0].together, []);
}

#[test]
fn the_same_key_on_two_computers_is_one_line() {
    let here = stored(Some("k1"), None, 10.0, 0);
    let there = stored(Some("k1"), Some("copy"), 30.0, MINUTE);
    let answers = [usage(&[here]), usage(&[there])];
    let all = on(&["studio", "laptop"]);
    assert_eq!(rows(&answers), [(30.0, "laptop".into(), all)]);
    let phone = Phone::that_has_read(&answers);
    assert_eq!(names(&phone), [Some("Deepseek · copy".into())]);
}

/// The word of the first computer counts, whoever has read the provider last.
#[test]
fn a_line_does_not_change_its_name_with_each_reading() {
    for (first, second) in [(0, MINUTE), (MINUTE, 0)] {
        let here = stored(Some("k1"), Some("server"), 10.0, first);
        let there = stored(Some("k1"), Some("copy"), 10.0, second);
        let phone = Phone::that_has_read(&[usage(&[here]), usage(&[there])]);
        assert_eq!(names(&phone), [Some("Deepseek · server".into())]);
    }
}

/// Two computers can use one word for different keys, and one key can have the same name everywhere.
#[test]
fn neither_a_label_nor_a_sign_in_makes_two_keys_one() {
    for (one, other) in [
        (Some("k1"), Some("k2")),
        (None, None),
        (Some("k1"), None),
    ] {
        let key = |same| usage(&[stored(same, Some("server"), 10.0, 0)]);
        assert_eq!(rows(&[key(one), key(other)]).len(), 2, "{one:?} {other:?}");
    }
    // What isn't an id can stand at many keys.
    for id in ["", " ", "k1", &"g".repeat(32), &"0".repeat(31)] {
        let key = with(stored(None, None, 10.0, 0), json!({"sameKey": id}));
        assert_eq!(rows(&[usage(&[key.clone()]), usage(&[key])]).len(), 2, "{id:?}");
    }
}

/// An account that is known goes by itself, whatever the key says.
#[test]
fn the_id_of_a_key_does_not_join_two_accounts() {
    let same = id("k1");
    let of = |id| {
        with(
            account("claude", id, 10.0, 0),
            json!({"sameKey": same, "label": "server"}),
        )
    };
    let phone = Phone::that_has_read(&[usage(&[of("a")]), usage(&[of("b")])]);
    assert_eq!(names(&phone), [Some("a".into()), Some("b".into())]);
}

/// It gets an id as soon as a second computer has it, and another one when it's replaced.
#[test]
fn the_page_of_a_key_stays_with_it_when_its_id_changes() {
    let of = |id, used| {
        let other = with(
            stored(Some("other"), None, 99.0, 0),
            json!({"credentialRef": "other"}),
        );
        usage(&[other, stored(id, Some("server"), used, 0)])
    };
    let mut phone = Phone::that_has_read(&[of(None, 1.0)]);
    let key = phone.rows()[1].key.clone();
    assert_eq!(phone.open(&key).row.limits[0].used_percent, 1.0);
    for (id, used) in [
        (Some("k1"), 2.0),
        (Some("k2"), 3.0),
        (None, 4.0),
        (Some("k2"), 5.0),
    ] {
        phone.event(Event::Refresh);
        phone.answers(phone.read(), &of(id, used));
        let page = phone.quotas.account().expect("it's open");
        assert_eq!(
            (page.standing, page.row.limits[0].used_percent),
            (Standing::Here, used)
        );
    }
    // Then it's really gone, though another key is there.
    phone.event(Event::Refresh);
    let other = with(
        stored(Some("other"), None, 99.0, 0),
        json!({"credentialRef": "other"}),
    );
    let rest = with(usage(&[other]), json!({"completeProviders": ["deepseek"]}));
    phone.answers(phone.read(), &rest);
    let page = phone.quotas.account().expect("it's open");
    assert_eq!(
        (page.standing, page.row.limits[0].used_percent),
        (Standing::Gone, 5.0)
    );
}

/// While its vault is locked, a computer names no keys. They stay like accounts, but never beside themselves with another id.
#[test]
fn a_key_with_an_id_stays_until_the_computer_knows_that_it_has_gone() {
    let of = |complete: &[&str], keys: &[Value]| {
        with(usage(keys), json!({"completeProviders": complete}))
    };
    let key = |id, used| stored(Some(id), Some("server"), used, 0);
    let mut phone = Phone::that_has_read(&[of(&["deepseek"], &[key("k1", 1.0)])]);
    let mut reads = |answer: Value| {
        phone.event(Event::Refresh);
        phone.answers(phone.read(), &answer);
        let rows = phone.rows().into_iter();
        rows.map(|row| row.limits.first().map(|limit| limit.used_percent))
            .collect::<Vec<_>>()
    };
    assert_eq!(reads(of(&[], &[])), [Some(1.0)]);
    assert_eq!(reads(of(&[], &[key("k2", 2.0)])), [Some(2.0)], "replaced");
    let without = stored(None, Some("server"), 3.0, 0);
    assert_eq!(
        reads(of(&[], &[without])),
        [Some(3.0)],
        "it has lost its id for a moment"
    );
    assert_eq!(reads(of(&[], &[key("k2", 4.0)])), [Some(4.0)]);
    let about_all =
        json!({"provider": "deepseek", "errorClass": "credential_unusable", "error": "Two keys."});
    assert_eq!(
        reads(of(&[], &[about_all])),
        [None],
        "one row speaks for all keys"
    );
    assert_eq!(reads(of(&[], &[key("k2", 5.0)])), [Some(5.0)]);
    assert_eq!(reads(of(&["deepseek"], &[])), []);
}
