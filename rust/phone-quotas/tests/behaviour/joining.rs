//! One account stands there once, and always with the numbers of one reading.

use phone_quotas::{AccountKey, Age, ComputerKey, Event, Tone, WhyStale};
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
