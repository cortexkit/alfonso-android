use phone_context::{Event, Fills, Older, StepsStand, Tokens};

use crate::support::*;

fn open() -> Phone {
    let mut phone = Phone::alone();
    phone.tracker_session(Some(1), true);
    phone.opens("ag_fay", "pi", "s1");
    phone
}

fn snapshot(steps: &[Value], through: &str, before: Option<&str>) -> Value {
    json!({"result": {"steps": steps, "through": through, "next": before, "earlier_steps": before.is_some()}})
}

#[test]
fn snapshots_catch_up_after_a_late_watch_a_break_or_a_different_notice() {
    for late in [
        "no watch yet",
        "stood late",
        "broken",
        "new notice",
        "two positions",
    ] {
        let mut phone = open();
        match late {
            "no watch yet" | "stood late" => phone.waits(5 * SECOND),
            _ => phone.stands(FEED_WATCH),
        }
        assert!(phone.find(SNAPSHOT).is_some());
        match late {
            "stood late" => phone.stands(FEED_WATCH),
            "broken" => phone.watch_ends(FEED_WATCH, Ok(())),
            "new notice" => phone.notice(FEED_WATCH, &json!({"through": "c2"})),
            "two positions" => {
                phone.notice(FEED_WATCH, &json!({"through": "c0"}));
                phone.notice(FEED_WATCH, &json!({"through": "c1"}));
            }
            _ => {}
        }
        assert!(phone.find(FEED).is_none());
        phone.answers(SNAPSHOT, &snapshot(&[], "c1", None));
        assert!(phone.find(FEED).is_some(), "{late}");
        assert_eq!(phone.last(FEED)["after"], "c1");
        assert_eq!(phone.facts().steps, StepsStand::Reading);
        phone.answers(FEED, &page(&[], None, "c2"));
        assert_eq!(phone.facts().steps, StepsStand::Current);
    }
}

#[test]
fn snapshots_resume_and_reread_when_either_position_expires() {
    let mut phone = open();
    phone.stands(FEED_WATCH);
    phone.answers(SNAPSHOT, &snapshot(&[step("old", 10)], "c1", Some("b1")));
    phone.happens(Event::Left);
    phone.opens("ag_fay", "pi", "s1");
    phone.stands(FEED_WATCH);
    assert_eq!(phone.last(FEED)["after"], "c1");
    phone.fails(FEED, refused("cursor_expired"));
    assert_eq!(
        phone.last(SNAPSHOT),
        &json!({"harness": "pi", "session": "s1"})
    );
    phone.answers(
        SNAPSHOT,
        &snapshot(&[step("keep", 12), step("middle", 20)], "c2", Some("b2")),
    );
    assert_eq!(phone.screen.ids(), ["middle", "keep"]);

    phone.nears_the_end();
    assert_eq!(phone.last(SNAPSHOT)["before"], "b2");
    phone.fails(SNAPSHOT, refused("cursor_expired"));
    assert!(phone.last(SNAPSHOT).get("before").is_none());
    // The overlap is not the oldest step in the new answer, and still joins it to the old list.
    phone.answers(
        SNAPSHOT,
        &snapshot(
            &[step("late", 15), step("middle", 20), step("new", 30)],
            "c3",
            Some("b3"),
        ),
    );
    assert_eq!(phone.screen.ids(), ["new", "middle", "late", "keep"]);
    assert_eq!(phone.facts().older, Older::Exist);
}

#[test]
fn snapshots_and_legacy_never_send_the_other_way_back() {
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&[step("one", 10)], true));
    phone.answers(FEED, &page(&[], None, "legacy"));

    phone.tracker_session(Some(2), true);
    phone.stands(FEED_WATCH);
    assert_eq!(
        phone.last(SNAPSHOT),
        &json!({"harness": "pi", "session": "s1"})
    );
    phone.answers(SNAPSHOT, &snapshot(&[step("one", 10)], "c1", Some("b1")));
    phone.nears_the_end();
    assert_eq!(phone.last(SNAPSHOT)["before"], "b1");
    phone.fails(SNAPSHOT, refused("not_exposed"));
    assert_eq!(
        phone.last(HISTORY),
        &json!({"harness": "pi", "session": "s1"})
    );
    phone.answers(HISTORY, &older(&[step("one", 10)], true));
    assert!(phone.last(FEED).get("after").is_none());
    phone.answers(FEED, &page(&[], None, "legacy-2"));

    phone.tracker_session(Some(2), true);
    phone.stands(FEED_WATCH);
    assert_eq!(phone.count(SNAPSHOT), 2);
    assert_eq!(phone.last(FEED)["after"], "legacy-2");

    phone.tracker_session(Some(3), true);
    phone.stands(FEED_WATCH);
    phone.answers(SNAPSHOT, &snapshot(&[step("one", 10)], "c3", Some("b3")));
    phone.tracker_session(Some(4), false);
    phone.stands(FEED_WATCH);
    assert!(phone.find(HISTORY).is_some());
    assert!(phone.last(HISTORY).get("before_cursor").is_none());
}

#[test]
fn reopening_after_trimming_loaded_pages_keeps_the_opaque_way_back() {
    let mut phone = open();
    phone.stands(FEED_WATCH);
    let steps = |range: std::ops::Range<i64>| {
        range
            .map(|at| with(step(&at.to_string(), at), json!({"cursor": at})))
            .collect::<Vec<_>>()
    };
    phone.answers(
        SNAPSHOT,
        &snapshot(&steps(1001..1201), "live", Some("b1001")),
    );
    phone.nears_the_end();
    phone.answers(
        SNAPSHOT,
        &snapshot(&steps(501..1001), "ignore", Some("b501")),
    );
    phone.nears_the_end();
    phone.answers(SNAPSHOT, &snapshot(&steps(1..501), "ignore", None));
    assert_eq!(phone.screen.rows.len(), 1200);

    phone.happens(Event::Left);
    phone.opens("ag_fay", "pi", "s1");
    phone.stands(FEED_WATCH);
    assert_eq!(phone.last(FEED)["after"], "live");
    phone.answers(FEED, &page(&[], None, "live"));
    assert_eq!(phone.screen.rows.len(), 1000);
    phone.nears_the_end();
    assert_eq!(phone.last(SNAPSHOT)["before"], "b1001");
    assert_eq!(phone.count(HISTORY), 0);
}

#[test]
fn snapshots_keep_the_trackers_order_within_equal_times() {
    let mut phone = open();
    phone.stands(FEED_WATCH);
    let newest = [step("z", 20), step("a", 20)];
    phone.answers(SNAPSHOT, &snapshot(&newest, "live", Some("b1")));
    let earlier = [step("y", 10), step("b", 10)];
    phone.nears_the_end();
    phone.answers(SNAPSHOT, &snapshot(&earlier, "ignored", None));
    // The tab reverses the Tracker's oldest-first order for both pages, not by comparing the references.
    assert_eq!(phone.screen.ids(), ["a", "z", "b", "y"]);
}

#[test]
fn a_tie_across_the_snapshot_boundary_can_change_the_latest_prompt() {
    let first = with(step("first", 10), json!({"prompt": 100}));
    let second = with(step("second", 10), json!({"prompt": 50}));
    let mut newest = vec![second];
    newest.extend((11..210).map(|at| with(step(&at.to_string(), at), json!({"prompt": 0}))));

    let mut legacy = Phone::new();
    legacy.stands(FEED_WATCH);
    legacy.answers(HISTORY, &older(&newest, true));
    legacy.answers(FEED, &page(std::slice::from_ref(&first), None, "live"));

    let mut snapshots = open();
    snapshots.stands(FEED_WATCH);
    snapshots.answers(SNAPSHOT, &snapshot(&newest, "live", Some("b1")));
    snapshots.nears_the_end();
    snapshots.answers(SNAPSHOT, &snapshot(&[first], "ignored", None));
    for phone in [&mut legacy, &mut snapshots] {
        phone.answers(RUNNER, &runner("runs"));
        phone.answers(SECTION, &not_managed());
    }
    let fills = |count| Fills::NotManaged {
        provider: Some(Tokens {
            count,
            is_estimate: false,
        }),
    };
    assert_eq!(legacy.facts().fills, fills(100));
    assert_eq!(snapshots.facts().fills, fills(50));
    assert_eq!(legacy.facts().cache, snapshots.facts().cache);
}

#[test]
fn a_snapshot_prompt_counts_only_until_a_positive_step_as_new_or_newer() {
    let mut phone = open();
    phone.stands(FEED_WATCH);
    let mut answer = snapshot(&[], "c1", None);
    answer["result"]["latest_prompt"] = json!({"prompt": 64, "occurred_at_ms": 20});
    phone.answers(SNAPSHOT, &answer);
    phone.answers(RUNNER, &runner("runs"));
    phone.answers(SECTION, &not_managed());
    let fills = |count| Fills::NotManaged {
        provider: Some(Tokens {
            count,
            is_estimate: false,
        }),
    };
    assert_eq!(phone.facts().fills, fills(64));
    phone.makes(step("before", 19), "c2");
    assert_eq!(phone.facts().fills, fills(64));
    phone.makes(step("same time", 20), "c3");
    assert_eq!(phone.facts().fills, fills(100));
    assert_eq!(phone.facts().cache.steps, 2);
}
