//! Answers that are broken, in whole or in part.

use phone_context::{Event, StepsStand};

use crate::support::*;

#[test]
fn an_answer_without_its_shape_is_a_failure_and_changes_nothing() {
    for body in [
        json!([]),
        json!({"result": 1}),
        json!({"result": {"rows": [step("b", 2)], "next": null}}),
        json!({"result": {"rows": [step("b", 2)], "next": 7, "through": "c2"}}),
        json!({"result": {"next": null, "through": "c2"}}),
    ] {
        let mut phone = Phone::with(&[step("a", 1)]);
        phone.notice(FEED_WATCH, &json!({"through": "c2"}));
        phone.answers(FEED, &body);
        assert_eq!(
            (phone.screen.ids(), phone.facts().steps),
            (vec!["a"], StepsStand::NotRead)
        );
        phone.waits(SECOND);
        assert_eq!(phone.last(FEED)["after"], "c1");
    }
}

#[test]
fn a_broken_number_isnt_a_number_and_a_broken_part_makes_no_breakdown() {
    let odd = with(
        step("a", 1),
        json!({"input": -4, "cache_write": "many", "retention": "all", "estimated": 7}),
    );
    let mut phone = Phone::with(&[odd]);
    let row = &phone.screen.rows[0];
    assert_eq!((row.new, row.wrote, row.kept), (None, None, None));
    assert!(row.read.is_some());
    phone.makes(step("b", 2), "c2");
    phone.waits(5 * SECOND);
    let mut body = breakdown(500, "v2");
    body["result"]["row"]["parts"][0]["part"] = 7.into();
    phone.answers(SECTION, &body);
    assert_eq!(
        (phone.total(), phone.facts().fills_failed),
        (Some(400), true)
    );
}

/// Only what a computer sends can be broken, so nothing that it sends may stop the phone.
#[test]
fn broken_bytes_never_stop_the_phone() {
    let steps = [rebuilt("a", 1, 1), step("b", 2)];
    let bodies = [
        (HISTORY, older(&steps, true)),
        (FEED, page(&steps, Some("c5"), "c9")),
        (SECTION, breakdown(400, "v1")),
        (FEED_WATCH, json!({"through": "c9"})),
        (
            CONTEXT_WATCH,
            json!({"sessions": [{"harness": "pi", "session": "s1"}]}),
        ),
    ];
    let mut read = 0;
    for seed in 0..1_500 {
        let mut random = Random::new(seed);
        let mut phone = Phone::new();
        phone.answers(RUNNER, &runner("runs"));
        phone.stands(FEED_WATCH);
        for (operation, body) in &bodies {
            let mut bytes = body.to_string().into_bytes();
            for _ in 0..random.below(3) {
                let index = random.below(bytes.len());
                match random.below(4) {
                    0 => bytes[index] = random.below(256) as u8,
                    1 => bytes[index] = b"{}[]\",:0\\"[random.below(9)],
                    2 => bytes[index] = b'7',
                    _ => {
                        bytes.remove(index);
                    }
                }
            }
            phone.waits(SECOND);
            let Some(number) = phone.find(operation) else {
                continue;
            };
            if operation.ends_with("subscribe") || operation.ends_with("watch") {
                phone.happens(Event::Notice {
                    number,
                    body: bytes,
                });
            } else {
                phone.open.remove(&number);
                let result = Ok(bytes);
                phone.happens(Event::Answer { number, result });
            }
        }
        read += phone.screen.rows.len();
    }
    assert!(read > 1_000, "nearly nothing was read: {read}");
}
