//! How long one alert takes. The numbers are for a person to read; no test depends on them.

use std::time::{Duration, Instant};

use phone_alerts::{Alerts, OpenKey, Zeroizing};

use crate::support::*;

fn print(what: &str, mut took: Vec<Duration>) {
    took.sort();
    let of = |part: usize| took[took.len() * part / 100];
    println!(
        "{what}: half of them in {:?}, 95 of 100 in {:?}",
        of(50),
        of(95)
    );
}

/// `cargo test --release -p phone-alerts -- --ignored --nocapture how_long`
#[test]
#[ignore = "prints times"]
fn how_long_one_alert_takes() {
    const TIMES: usize = 500;
    let mut phone = Phone::new();
    // As after a month with many alerts.
    for number in 0..2_000 {
        let id = format!("old-{number}");
        phone.hear("delivery", &id, &question(&id, 5, "Which?"));
        phone.screen.clear();
    }
    let messages: Vec<_> = (0..2 * TIMES)
        .map(|number| {
            let id = format!("new-{number}");
            message("delivery", &id, &question(&id, 5, "Which?"))
        })
        .collect();
    let (open, closed) = messages.split_at(TIMES);
    let mut answers = Vec::new();
    let took = open.iter().map(|message| {
        let start = Instant::now();
        let answer = phone.ask(message);
        answers.push(start.elapsed());
        phone.alerts.done(answer.receipt).unwrap();
        start.elapsed()
    });
    print("open file, the whole alert", took.collect());
    print("open file, until it shows", answers);

    let Phone { folder, alerts, .. } = phone;
    drop(alerts);
    let mut answers = Vec::new();
    let took = closed.iter().map(|message| {
        let start = Instant::now();
        let alerts = Alerts::new(folder.path(), APP);
        assert_eq!(alerts.key().unwrap().as_deref(), Some(WRAPPED));
        let key = OpenKey::from_unwrapped(Zeroizing::new((100..132).collect())).unwrap();
        let answer = alerts.alert(message, Some(&key), &[] as &[&str], THEN);
        answers.push(start.elapsed());
        assert_eq!(shown(answer.action).text, "Which?");
        alerts.done(answer.receipt).unwrap();
        let took = start.elapsed();
        drop(alerts);
        took
    });
    print("closed file, the whole alert", took.collect());
    print("closed file, until it shows", answers);
}
