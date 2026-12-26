//! Answers that no computer should send. Whatever comes, nothing breaks, and no spending vanishes unsaid.

use crate::support::*;

fn odd(random: &mut Random) -> Value {
    random
        .one_of(&[
            json!(null),
            json!(7),
            json!(-1),
            json!(1.5),
            json!(""),
            json!("limit"),
            json!(true),
            json!([]),
            json!({}),
            json!(i64::MIN),
            json!(i64::MAX),
            json!(u64::MAX),
            json!("overall"),
        ])
        .clone()
}

/// Breaks one member somewhere in the value.
fn spoil(random: &mut Random, value: &mut Value) {
    let inner = match value {
        Value::Object(members) if !members.is_empty() => {
            let names: Vec<String> = members.keys().cloned().collect();
            let name = random.one_of(&names).clone();
            if random.once_in(6) {
                members.remove(&name);
                return;
            }
            members.get_mut(&name)
        }
        Value::Array(all) if !all.is_empty() => {
            let index = random.below(all.len());
            all.get_mut(index)
        }
        _ => None,
    };
    match inner {
        Some(inner) if (inner.is_object() || inner.is_array()) && !random.once_in(3) => {
            spoil(random, inner)
        }
        Some(inner) => *inner = odd(random),
        None => {}
    }
}

#[test]
fn whatever_comes_every_entry_is_there_or_the_whole_reply_is_refused() {
    let whole = with(
        sample("budget-media-v1.7/status.reply.json"),
        json!({"unknown_payer": [{"credential_id": "apikey:x", "calls_this_month": 1}], "alfonso_default": {"day_nanos": 1}}),
    );
    let checked = sample("budget-media-v1.7/media-check.reply.json");
    let events = sample("budget-owner-v1.5/events.reply.json");
    let mut refused = 0;
    cases(2_000, |random| {
        let mut phone = Phone::with(&status(Some(0), 42, 42));
        phone.on(Event::Unfold(ShortList::Fonsos, true));
        phone.on(Event::Pulled);
        let mut body = whole.clone();
        for _ in 0..=random.below(3) {
            spoil(random, &mut body);
        }
        phone.ends(0, STATUS, answer(&body));
        if phone.unexpected.is_some() {
            refused += 1;
            assert_eq!(phone.today(), Some(42), "{body}");
            assert!(phone.page().cannot_read.is_some());
        } else {
            let of = |name: &str| body[name].as_object().expect("a list").len();
            let fonsos = phone.rows(Section::Fonsos).into_iter();
            let fonsos = fonsos.filter(|row| matches!(row.what, What::Fonso { .. }));
            assert_eq!(fonsos.count(), of("alfonso"), "{body}");
        }
        phone.on(Event::CheckProject(Some(text("example-project"))));
        phone.on(Event::CheckFonso(Some("example-agent".into())));
        for (operation, sent) in [(CHECK, &checked), (EVENTS, &events)] {
            let mut body = sent.clone();
            spoil(random, &mut body);
            if phone.asked(0, operation).is_some() {
                phone.ends(0, operation, answer(&body));
            }
            let _ = (phone.page(), phone.budgets.check());
        }
    });
    assert!((200..1_800).contains(&refused), "{refused}");
}

#[test]
fn an_answer_that_makes_no_sense_is_as_good_as_none() {
    let good = status(Some(9), 1, 1);
    let twice = json!({"computer": "a", "limits_match": true, "stale": false, "this": false});
    let mut bodies: Vec<Vec<u8>> = ["", "[]", "null", "{}", "7", r#"{"result": null}"#]
        .map(|text| text.as_bytes().to_vec())
        .to_vec();
    for bad in [
        without(good.clone(), "overall"),
        without(good.clone(), "sign_in"),
        without(good.clone(), "time_zone"),
        with(
            good.clone(),
            json!({"alfonso": {"ada": {"day": period(1)}}}),
        ),
        with(
            good.clone(),
            json!({"project": {"app": with(sums(1, 1), json!({"day": without(period(1), "held_nanos")}))}}),
        ),
        with(good.clone(), json!({"computers": [twice, twice]})),
        with(
            good.clone(),
            json!({"overall": {"day": with(period(1), json!({"priced_nanos": 1.5})), "month": period(1)}}),
        ),
        with(
            good.clone(),
            json!({"overall": {"day": with(period(1), json!({"held_nanos": -1})), "month": period(1)}}),
        ),
    ] {
        bodies.push(bad.to_string().into_bytes());
    }
    bodies.push(format!("{}{}", "[".repeat(5_000), "]".repeat(5_000)).into_bytes());
    let mut huge = good.to_string().into_bytes();
    huge.resize(9 * 1024 * 1024, b' ');
    bodies.push(huge);
    for body in bodies {
        let start = String::from_utf8_lossy(&body[..body.len().min(200)]).into_owned();
        let mut phone = Phone::with(&status(Some(1), 5, 5));
        phone.on(Event::Pulled);
        phone.ends(0, STATUS, End::Answer(body));
        assert!(phone.unexpected.is_some(), "{start}");
        assert_eq!(phone.today(), Some(5), "{start}");
        assert_eq!(phone.page().cannot_read.unwrap().why, Why::NotAnswering);
    }
}

#[test]
fn why_an_answer_cannot_be_read_quotes_nothing_of_it() {
    let mut phone = Phone::front(1);
    let secret = with(
        status(Some(1), 1, 1),
        json!({"status_revision": "a private word"}),
    );
    phone.ends(0, STATUS, answer(&secret));
    let why = phone.unexpected.unwrap();
    assert!(!why.contains("private"), "{why}");
}

#[test]
fn an_answer_may_stand_bare_or_in_a_result() {
    let mut phone = Phone::front(1);
    let bare = status(Some(1), 3, 3).to_string().into_bytes();
    phone.ends(0, STATUS, End::Answer(bare));
    assert_eq!(phone.today(), Some(3));
}

#[test]
fn names_cannot_turn_the_text_around_or_fill_the_page() {
    let reports = json!([{
        "computer": MACHINES[2], "name": format!("a\u{202e}b\n{}", "x".repeat(500)), "limits_match": false, "stale": false,
        "this": false,
    }]);
    let phone = Phone::with(&with(status(Some(1), 1, 1), json!({"computers": reports})));
    let What::About { differ, .. } = phone.shown().rows.remove(0).what else {
        panic!("the first row");
    };
    let name = differ[0].reported.clone().unwrap();
    assert!(name.starts_with("a b x") && name.ends_with('…'));
    assert_eq!(name.chars().count(), 201);
}
