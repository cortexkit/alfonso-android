//! What an answer costs. A count says the same on every computer; a time doesn't.

use std::{collections::HashMap, time::Instant};

use phone_details::{Tab, WorkPage, WorkRow};

use crate::support::*;

fn rows(page: &WorkPage) -> Vec<&WorkRow> {
    page.running
        .iter()
        .chain(&page.paused)
        .chain(&page.others)
        .collect()
}

/// A newest page with `count` works. Those whose places in the list are in `open` run, and all others are done.
fn history(count: i64, open: &[i64]) -> Value {
    let work: Vec<Value> = (0..count)
        .map(|index| {
            let (id, began) = (format!("w{index}"), 1_000_000 - index);
            if open.contains(&index) {
                runs(&id, began)
            } else {
                done(&id, began)
            }
        })
        .collect();
    let running: Vec<Value> = open
        .iter()
        .map(|index| work[*index as usize].clone())
        .collect();
    newest(&work, Some("c"), &running, &[])
}

#[test]
fn a_reading_that_changes_nothing_changes_nothing() {
    let mut phone = Phone::with(&history(20, &[3, 7]));
    phone.reads_older(Tab::Work, &later(&[done("x", 5)], None));
    let before = (
        phone.details.work(),
        phone.details.asks(),
        phone.details.timeline(),
    );
    // Also while it's on its way.
    let request = phone.asks_newest();
    let now = |phone: &Phone| {
        (
            phone.details.work(),
            phone.details.asks(),
            phone.details.timeline(),
        )
    };
    assert_eq!(now(&phone), before);
    phone.is_answered(&request, &history(20, &[3, 7]));
    assert_eq!(now(&phone), before);
}

#[test]
fn one_work_that_ends_is_one_row_that_goes_and_one_that_comes() {
    let mut phone = Phone::with(&history(20, &[3, 7]));
    let before = phone.details.work();
    phone.reads(&history(20, &[3]));
    let after = phone.details.work();
    assert_eq!((before.running.len(), after.running.len()), (2, 1));
    assert_eq!(after.others.len(), before.others.len() + 1);
    let old: HashMap<_, _> = rows(&before)
        .into_iter()
        .map(|row| (row.key.clone(), row))
        .collect();
    let changed: Vec<_> = (rows(&after).into_iter())
        .filter(|row| old[&row.key] != *row)
        .map(|row| &*row.key.id)
        .collect();
    assert_eq!(changed, ["w7"]);
}

#[test]
fn what_no_row_needs_isnt_kept() {
    let mut phone = Phone::with(&history(20, &[]));
    assert!(phone.details.card(&mason("w1")).is_some());
    phone.reads(&newest(&[done("new", 9_000_000)], None, &[], &[]));
    assert!(phone.details.card(&mason("w1")).is_none());
    // When it comes back without its text, the text is asked for anew.
    phone.reads(&newest(
        &[with(done("w1", 5), json!({"prompt": null}))],
        None,
        &[],
        &[],
    ));
    assert!(phone.details.whole_request(&mason("w1")).is_some());
}

/// `cargo test --release -p phone-details -- --ignored --nocapture how_long`
#[test]
#[ignore = "prints times"]
fn how_long_the_largest_page_takes() {
    let long = "Look at the \"reader\" and\nsay what it does. ".repeat(120)[..5_000].to_owned();
    let whole = |index: i64, open: bool| {
        let id = format!("w{index}");
        let one = if open {
            runs(&id, 1_000 - index)
        } else {
            done(&id, 1_000 - index)
        };
        with(
            one,
            json!({"prompt": long, "model": "anthropic/claude-opus-5-5"}),
        )
    };
    let work: Vec<Value> = (0..60).map(|index| whole(index, index < 10)).collect();
    let answer = newest(&work, Some("c"), &work[..10], &[]).to_string();
    let mut took: Vec<_> = (0..200)
        .map(|_| {
            let mut phone = Phone::new();
            let request = phone.asks_newest();
            let start = Instant::now();
            (phone
                .details
                .answered(request.id, answer.as_bytes(), &mut phone.habits))
            .expect("an answer");
            let page = phone.details.work();
            let took = start.elapsed();
            assert_eq!(page.running.len() + page.others.len(), 60);
            took
        })
        .collect();
    took.sort();
    println!(
        "{} bytes: half of them in {:?}, 95 of 100 in {:?}",
        answer.len(),
        took[100],
        took[190]
    );
}
