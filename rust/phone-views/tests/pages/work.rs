//! Counts the work of one notice. A count says the same on every computer; a time doesn't.

use std::time::Instant;

use phone_views::{Mood, Part};

use crate::support::*;

fn thousand() -> (Phone, Vec<String>) {
    let ids: Vec<String> = (0..1_000)
        .map(|index| format!("fonso-{index:04}"))
        .collect();
    let fonsos: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut phone = studio(&fonsos);
    let lanes = value!({"board": {"statusText": "Looking at the reef", "lanes": [
        {"laneId": "a", "title": "One", "pending": 1, "active": 1, "blocked": 0, "done": 1, "onUser": 0},
        {"laneId": "b", "title": "Two", "pending": 1, "active": 1, "blocked": 0, "done": 1, "onUser": 0},
    ]}});
    let rows: Vec<Value> = fonsos
        .iter()
        .map(|its| with(idle(its, START), lanes.clone()))
        .collect();
    phone.notice("studio", Part::Fleet, &resync(&rows));
    phone.draws();
    (phone, ids)
}

#[test]
fn one_notice_about_one_fonso_among_a_thousand_changes_one_row() {
    let (mut phone, ids) = thousand();
    let before = phone.views.compared();
    let news = value!({"agentId": ids[500], "activity": "busy", "activityAtMs": START + 1});
    phone.notice("studio", Part::Fleet, &patch(&[news]));
    assert_eq!(phone.draws(), 1, "the bell has nothing new");
    assert_eq!(phone.home.drawn, 1);
    assert_eq!(phone.fonso(&ids[500]).mood, Mood::Working);
    assert_eq!(phone.views.compared() - before, 1_000, "each row once");
}

#[test]
fn a_notice_that_changes_nothing_on_a_page_compares_no_row() {
    let (mut phone, ids) = thousand();
    let before = phone.views.compared();
    let news = value!({"agentId": ids[500], "unreadNoticeCount": 7});
    phone.notice("studio", Part::Fleet, &patch(&[news]));
    assert_eq!(phone.draws(), 0);
    assert_eq!(phone.views.compared() - before, 0);
}

/// Not a check, because a time depends on the computer. To be run by hand, in a release build:
/// `cargo test --release -p phone-views -- --ignored --nocapture how_long`
#[test]
#[ignore = "it only measures"]
fn how_long_one_notice_among_a_thousand_takes() {
    let (mut phone, ids) = thousand();
    let mut spans = Vec::new();
    for round in 0..1_001_i64 {
        let fonso = &ids[round as usize % ids.len()];
        let activity = if round % 2 == 0 { "busy" } else { "idle" };
        let news = value!({"agentId": fonso, "activity": activity, "activityAtMs": START + round});
        let body = patch(&[news]);
        let from = Instant::now();
        phone.notice("studio", Part::Fleet, &body);
        phone.draws();
        spans.push(from.elapsed());
        assert_eq!(phone.home.drawn, 1);
    }
    spans.sort();
    println!(
        "one notice among 1,000 Fonsos, taken in and handed out: median {:?}, slowest {:?}",
        spans[spans.len() / 2],
        spans[spans.len() - 1]
    );
}
