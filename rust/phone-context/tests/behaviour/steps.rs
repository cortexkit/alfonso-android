//! How the steps are read, joined and followed.

use phone_context::{Cause, Event, NoSteps, Older, StepKey, StepsStand, Verdict};

use crate::support::*;

fn key(id: &str) -> StepKey {
    StepKey(id.into())
}

#[test]
fn the_watch_comes_first_then_the_older_ones_then_the_feed_to_its_end() {
    let mut phone = Phone::new();
    assert_eq!(phone.find(HISTORY), None, "the watch doesn't stand yet");
    assert_eq!(phone.facts().steps, StepsStand::Reading);
    phone.stands(FEED_WATCH);
    assert_eq!(
        *phone.last(HISTORY),
        json!({"harness": "pi", "session": "s1"})
    );
    assert_eq!(phone.find(FEED), None);
    phone.answers(HISTORY, &older(&[step("a", 10), step("b", 20)], true));
    let first = json!({"harness": "pi", "session": "s1", "limit": 200});
    assert_eq!(*phone.last(FEED), first);
    phone.answers(FEED, &page(&[step("b", 20)], Some("c5"), "c9"));
    assert_eq!(*phone.last(FEED), with(first, json!({"after": "c5"})));
    assert_eq!(phone.facts().steps, StepsStand::Reading);
    // The last page has nothing of this chat, and the feed goes on far behind it.
    phone.answers(FEED, &page(&[], None, "c9"));
    assert_eq!(phone.facts().steps, StepsStand::Current);
    assert_eq!(phone.screen.ids(), ["b", "a"]);
    assert_eq!(phone.facts().older, Older::Exist);
    phone.notice(FEED_WATCH, &json!({"through": "c10"}));
    assert_eq!(phone.last(FEED)["after"], "c9");
}

#[test]
fn a_watch_that_never_says_that_it_stands_doesnt_hold_the_reading_up() {
    let mut phone = Phone::new();
    phone.waits(5 * SECOND);
    phone.answers(HISTORY, &older(&[], false));
    phone.answers(FEED, &page(&[], None, "c1"));
    assert_eq!(phone.find(FEED), None);
    // What has come before it stood is read then.
    phone.stands(FEED_WATCH);
    assert_eq!(phone.last(FEED)["after"], "c1");
}

#[test]
fn notices_lead_to_one_reading_each_at_most() {
    let mut phone = Phone::with(&[]);
    let before = phone.count(FEED);
    phone.notice(FEED_WATCH, &json!({"through": "c1"}));
    assert_eq!(phone.count(FEED), before, "it names what is here");
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    for through in ["c3", "c4", "c5"] {
        phone.notice(FEED_WATCH, &json!({"through": through}));
    }
    assert_eq!(phone.count(FEED), before + 1);
    phone.answers(FEED, &page(&[step("a", 1)], None, "c3"));
    assert_eq!(phone.count(FEED), before + 2);
    phone.answers(FEED, &page(&[step("b", 2)], None, "c5"));
    assert_eq!(phone.count(FEED), before + 2);
    // Something is new, and nobody can read what.
    phone.notice(FEED_WATCH, &json!({"what": 1}));
    assert_eq!(phone.count(FEED), before + 3);
}

#[test]
fn a_step_is_one_step_and_the_last_word_counts() {
    let mut phone = Phone::with(&[step("a", 10), step("b", 20)]);
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    let changed = with(
        step("a", 10),
        json!({"verdict": "bust", "cause": "cache_expired"}),
    );
    // Two in the same moment stay in the order in which they came, the later one above.
    phone.answers(
        FEED,
        &page(&[changed, step("d", 20), step("c", 20)], None, "c2"),
    );
    assert_eq!(phone.screen.ids(), ["c", "d", "b", "a"]);
    let a = &phone.screen.rows[3];
    assert_eq!(
        (&a.verdict, &a.cause),
        (&Verdict::Bust, &Some(Cause::Expired))
    );
    // Its moment is another one now.
    phone.notice(FEED_WATCH, &json!({"through": "c3"}));
    phone.answers(FEED, &page(&[step("a", 30)], None, "c3"));
    assert_eq!(phone.screen.ids(), ["a", "c", "d", "b"]);
    assert_eq!(phone.facts().cache.steps, 4);
}

#[test]
fn what_wasnt_reported_isnt_there() {
    let bare = json!({"step_ref": "bare", "occurred_at_ms": 5, "prompt": 0, "verdict": "unknown", "prompt_dropped": false});
    let mut phone = Phone::with(std::slice::from_ref(&bare));
    let row = &phone.screen.rows[0];
    assert_eq!(
        (row.read, row.wrote, row.new, row.out),
        (None, None, None, None)
    );
    assert_eq!((row.kept, &row.cause), (None, &None));
    assert_eq!(phone.facts().cache.read, None);
    // The share goes by the steps that have reported one.
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    let silent = with(
        step("silent", 7),
        json!({"cache_read": null, "prompt": 1_000}),
    );
    phone.answers(FEED, &page(&[step("a", 6), silent], None, "c2"));
    let read = phone.facts().cache.read.expect("one has reported it");
    assert_eq!((read.part, read.is_estimate), (0.9, false));
    phone.notice(FEED_WATCH, &json!({"through": "c3"}));
    let guessed = with(step("a", 6), json!({"estimated": ["cache_read"]}));
    phone.answers(FEED, &page(&[guessed], None, "c3"));
    assert!(phone.facts().cache.read.expect("the same").is_estimate);
    assert!(phone.screen.rows[1].read.expect("a number").is_estimate);
    assert!(!phone.screen.rows[1].out.expect("a number").is_estimate);
}

#[test]
fn steps_that_cant_be_read_are_counted_until_they_can() {
    let without_time = with(step("a", 1), json!({"occurred_at_ms": null}));
    let foreign = with(step("x", 9), json!({"session": "another"}));
    let mut phone = Phone::with(&[without_time.clone(), step("b", 2)]);
    assert_eq!(
        (phone.screen.ids(), phone.facts().unreadable),
        (vec!["b"], 1)
    );
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    phone.answers(FEED, &page(&[without_time, foreign], None, "c2"));
    assert_eq!(
        (phone.screen.ids(), phone.facts().unreadable),
        (vec!["b"], 1)
    );
    phone.notice(FEED_WATCH, &json!({"through": "c3"}));
    phone.answers(FEED, &page(&[step("a", 1)], None, "c3"));
    assert_eq!(
        (phone.screen.ids(), phone.facts().unreadable),
        (vec!["b", "a"], 0)
    );
}

#[test]
fn after_a_break_the_feed_is_read_from_the_last_cursor_a_little_later() {
    let mut phone = Phone::with(&[step("a", 1)]);
    let before = phone.count(FEED);
    phone.watch_ends(FEED_WATCH, Err(refused("lagged")));
    assert_eq!(phone.facts().steps, StepsStand::Reading);
    assert_eq!(phone.find(FEED_WATCH), None);
    phone.waits(SECOND);
    phone.stands(FEED_WATCH);
    phone.waits(3 * SECOND - 1);
    assert_eq!(phone.count(FEED), before);
    phone.waits(1);
    assert_eq!(phone.last(FEED)["after"], "c1");
    phone.answers(FEED, &page(&[], None, "c2"));
    assert_eq!(phone.facts().steps, StepsStand::Current);
    // The second one that ends without a word isn't opened again.
    phone.watch_ends(FEED_WATCH, Ok(()));
    let watches = phone.count(FEED_WATCH);
    for _ in 0..3 {
        phone.answers(FEED, &page(&[], None, "c2"));
        assert_eq!(phone.find(FEED), None);
        phone.waits(5 * SECOND);
    }
    assert_eq!(phone.count(FEED_WATCH), watches);
}

#[test]
fn without_a_watch_the_feed_is_read_every_five_seconds() {
    let mut phone = Phone::new();
    phone.watch_ends(FEED_WATCH, Err(refused("fed_not_exposed")));
    phone.answers(HISTORY, &older(&[], false));
    phone.answers(FEED, &page(&[], None, "c1"));
    phone.waits(5 * SECOND - 1);
    assert_eq!(phone.find(FEED), None);
    phone.waits(1);
    phone.answers(FEED, &page(&[step("a", 1)], None, "c2"));
    assert_eq!(phone.facts().steps, StepsStand::Current);
    // It isn't asked for again in this session, also when the tab comes back.
    phone.happens(Event::Left);
    phone.opens("ag_fay", "pi", "s1");
    assert_eq!(phone.count(FEED_WATCH), 1);
    phone.session(Some(2));
    assert_eq!(phone.count(FEED_WATCH), 2);
}

#[test]
fn an_expired_cursor_begins_anew_and_leaves_no_hole() {
    let held = [step("a", 10), step("b", 20), step("c", 30)];
    // The new answer reaches down to a step that is here.
    let mut phone = Phone::with(&held);
    phone.notice(FEED_WATCH, &json!({"through": "c9"}));
    phone.fails(FEED, refused("cursor_expired"));
    assert_eq!(phone.screen.ids(), ["c", "b", "a"]);
    assert_eq!(phone.facts().steps, StepsStand::Reading);
    phone.answers(HISTORY, &older(&[step("c", 30), step("d", 40)], true));
    assert_eq!(phone.last(FEED).get("after"), None);
    phone.answers(FEED, &page(&[step("d", 40)], None, "c9"));
    assert_eq!(phone.screen.ids(), ["d", "c", "b", "a"]);
    assert_eq!(phone.facts().older, Older::Nothing);
    // One that was told late during the break could be missing between the others.
    assert_eq!(phone.facts().whole_down_to, Some(key("c")));

    // It doesn't, so nobody knows what is missing below.
    let mut phone = Phone::with(&held);
    phone.notice(FEED_WATCH, &json!({"through": "c9"}));
    phone.fails(FEED, refused("cursor_expired"));
    phone.answers(HISTORY, &older(&[step("x", 50), step("y", 60)], true));
    phone.answers(FEED, &page(&[step("y", 60)], None, "c9"));
    assert_eq!(phone.screen.ids(), ["y", "x"]);
    assert_eq!(phone.facts().older, Older::Exist);

    // The older ones can't be read, so only what the feed has is sure.
    let mut phone = Phone::with(&held);
    phone.notice(FEED_WATCH, &json!({"through": "c9"}));
    phone.fails(FEED, refused("cursor_expired"));
    phone.fails(HISTORY, refused("unknown_harness"));
    assert_eq!(phone.screen.ids(), ["c", "b", "a"]);
    phone.answers(FEED, &page(&[step("y", 60)], None, "c9"));
    assert_eq!(phone.screen.ids(), ["y"]);
    assert_eq!(phone.facts().older, Older::Unknown);
}

#[test]
fn a_cursor_that_the_service_doesnt_know_begins_anew_once() {
    let mut phone = Phone::with(&[step("a", 10)]);
    phone.notice(FEED_WATCH, &json!({"through": "d1"}));
    phone.fails(FEED, refused("invalid_request"));
    phone.answers(HISTORY, &older(&[step("a", 10)], false));
    assert_eq!(phone.last(FEED).get("after"), None);
    phone.fails(FEED, refused("invalid_request"));
    assert_eq!(phone.facts().steps, StepsStand::NotRead);
    assert_eq!(phone.find(HISTORY), None);
    phone.waits(SECOND);
    phone.answers(FEED, &page(&[], None, "d1"));
    assert_eq!(phone.facts().steps, StepsStand::Current);
}

#[test]
fn an_old_step_that_comes_again_isnt_taken_for_the_whole_list() {
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&[step("x", 50), step("y", 60)], true));
    phone.answers(
        FEED,
        &page(&[step("long ago", 3), step("y", 60)], None, "c9"),
    );
    assert_eq!(phone.screen.ids(), ["y", "x", "long ago"]);
    assert_eq!(phone.facts().whole_down_to, Some(key("x")));
    assert_eq!(phone.facts().older, Older::Exist);
}

#[test]
fn what_a_computer_doesnt_show_is_said_and_not_asked_again() {
    for (code, why) in [
        ("not_permitted", NoSteps::NotPermitted),
        ("malformed", NoSteps::CannotFilter),
        ("fed_not_exposed", NoSteps::NotOffered),
        ("fed_unknown_module", NoSteps::NotOffered),
    ] {
        let mut phone = Phone::new();
        phone.stands(FEED_WATCH);
        phone.answers(HISTORY, &older(&[], false));
        phone.fails(FEED, refused(code));
        assert_eq!(phone.facts().steps, StepsStand::Unavailable(why));
        assert_eq!(phone.find(FEED_WATCH), None);
        let counts = |phone: &Phone| [FEED, FEED_WATCH, HISTORY].map(|one| phone.count(one));
        let before = counts(&phone);
        phone.waits(200 * SECOND);
        phone.happens(Event::Left);
        phone.opens("ag_ben", "pi", "s2");
        assert_eq!(phone.facts().steps, StepsStand::Unavailable(why));
        assert_eq!(counts(&phone), before);
        phone.session(Some(2));
        assert_eq!(phone.count(FEED_WATCH), before[1] + 1);
    }
}

#[test]
fn a_reading_that_fails_is_tried_again_less_and_less_often() {
    let mut phone = Phone::with(&[step("a", 1)]);
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    for wait in [1, 2, 4, 8, 16, 32, 60, 60] {
        phone.fails(FEED, phone_context::Failure::WayLost);
        assert_eq!(phone.facts().steps, StepsStand::NotRead);
        assert_eq!(phone.screen.ids(), ["a"]);
        phone.waits(wait * SECOND - 1);
        assert_eq!(phone.find(FEED), None);
        phone.waits(1);
    }
    phone.answers(FEED, &page(&[step("b", 2)], None, "c2"));
    assert_eq!(phone.facts().steps, StepsStand::Current);
    // One that asks for a moment gets it, and that isn't a failure.
    phone.notice(FEED_WATCH, &json!({"through": "c3"}));
    phone.fails(FEED, refused("draining"));
    assert_eq!(phone.facts().steps, StepsStand::Current);
    phone.waits(5 * SECOND);
    phone.answers(FEED, &page(&[], None, "c3"));
}

#[test]
fn the_older_ones_that_failed_dont_hold_the_feed_up() {
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    let number = phone.number(HISTORY);
    assert_eq!(phone.patience[&number], 20 * SECOND);
    phone.open.remove(&number);
    phone.happens(Event::TooSlow(number));
    phone.answers(FEED, &page(&[step("b", 20)], None, "c2"));
    assert_eq!(phone.screen.ids(), ["b"]);
    assert_eq!(phone.facts().steps, StepsStand::NotRead);
    phone.waits(SECOND);
    let number = phone.number(HISTORY);
    assert_eq!(phone.patience[&number], 40 * SECOND);
    phone.answers(HISTORY, &older(&[step("a", 10), step("b", 20)], false));
    assert_eq!(phone.screen.ids(), ["b", "a"]);
    let facts = phone.facts();
    assert_eq!(
        (facts.steps, facts.older),
        (StepsStand::Current, Older::Nothing)
    );
}

#[test]
fn everything_that_the_feed_has_is_held_while_the_tab_is_in_front() {
    let all: Vec<Value> = (0..1_200).map(|at| step(&format!("s{at}"), at)).collect();
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&all[1_000..], true));
    for from in (0..1_200).step_by(200) {
        let next = (from < 1_000).then(|| format!("c{}", from + 200));
        let rows = &all[from as usize..from as usize + 200];
        phone.answers(FEED, &page(rows, next.as_deref(), "c1200"));
    }
    assert_eq!(phone.screen.rows.len(), 1_200);
    let facts = phone.facts();
    assert_eq!(facts.cache.steps, 1_200);
    // The feed doesn't say how far back it has everything, so only the older ones do.
    assert_eq!(facts.whole_down_to, Some(key("s1000")));
    phone.notice(FEED_WATCH, &json!({"through": "c1201"}));
    phone.answers(FEED, &page(&[step("new", 5_000)], None, "c1201"));
    let ids = phone.screen.ids();
    assert_eq!((ids[0], ids[1_200], ids.len()), ("new", "s0", 1_201));
}

#[test]
fn a_service_that_names_the_same_page_again_isnt_asked_for_ever() {
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&[], false));
    phone.answers(FEED, &page(&[], Some("c1"), "c9"));
    phone.answers(FEED, &page(&[], Some("c1"), "c9"));
    assert_eq!(phone.find(FEED), None);
}

/// Each way in which a tab can be left, in each state in which it can be.
#[test]
fn a_tab_that_leaves_ends_everything_whatever_it_was_doing() {
    let states: [fn(&mut Phone); 9] = [
        |_| {},
        |phone| phone.stands(FEED_WATCH),
        |phone| phone.answers(RUNNER, &runner("runs")),
        |phone| phone.fails(RUNNER, refused("not_found")),
        |phone| phone.watch_ends(FEED_WATCH, Ok(())),
        |phone| phone.watch_ends(FEED_WATCH, Err(refused("subscription_capacity"))),
        |phone| {
            phone.stands(FEED_WATCH);
            phone.fails(HISTORY, phone_context::Failure::WayLost);
            phone.fails(FEED, phone_context::Failure::WayLost);
        },
        |phone| {
            phone.stands(FEED_WATCH);
            phone.answers(HISTORY, &older(&[rebuilt("a", 1, 1)], false));
            phone.answers(FEED, &page(&[], Some("c1"), "c2"));
        },
        |phone| *phone = Phone::with(&[rebuilt("a", 1, 1)]),
    ];
    for state in states {
        let mut phone = Phone::new();
        state(&mut phone);
        phone.happens(Event::Left);
        assert!(phone.open.is_empty(), "{:?}", phone.open);
        assert_eq!(phone.contexts.wake_at(), None);
        let asked = phone.asked.len();
        phone.waits(1_000 * SECOND);
        phone.happens(Event::Tick);
        assert_eq!(phone.asked.len(), asked);
        // The next one begins like the first.
        phone.opens("ag_fay", "pi", "s1");
        assert!(phone.asked.len() > asked);
    }
}

#[test]
fn a_tab_that_comes_back_goes_on_from_what_it_holds() {
    let mut phone = Phone::with(&[step("a", 1)]);
    let histories = phone.count(HISTORY);
    phone.happens(Event::Left);
    assert_eq!(
        phone.contexts.heard_at(&"ag_fay".into()),
        Some(phone.now.real)
    );
    phone.waits(3_600 * SECOND);
    phone.opens("ag_fay", "pi", "s1");
    assert_eq!(
        (phone.screen.ids(), phone.facts().steps),
        (vec!["a"], StepsStand::Reading)
    );
    phone.stands(FEED_WATCH);
    assert_eq!(phone.last(FEED)["after"], "c1");
    assert_eq!(phone.count(HISTORY), histories);
    // Without a session it rests, and says so.
    phone.session(None);
    assert_eq!(
        (phone.screen.ids(), phone.facts().steps),
        (vec!["a"], StepsStand::Resting)
    );
}

#[test]
fn three_fonsos_stay_and_another_chat_is_another_page() {
    let mut phone = Phone::with(&[step("a", 1)]);
    for fonso in ["ag_1", "ag_2"] {
        phone.opens(fonso, "pi", fonso);
        assert!(phone.screen.rows.is_empty());
    }
    phone.opens("ag_fay", "pi", "s1");
    assert_eq!(phone.screen.ids(), ["a"]);
    for fonso in ["ag_1", "ag_2", "ag_3"] {
        phone.opens(fonso, "pi", fonso);
    }
    phone.opens("ag_fay", "pi", "s1");
    assert!(phone.screen.rows.is_empty());

    let mut phone = Phone::with(&[step("a", 1)]);
    // For a moment nobody knows where it is.
    let moved = |to| Event::Moved {
        fonso: "ag_fay".into(),
        at: to,
    };
    phone.happens(moved(None));
    assert!(phone.open.is_empty());
    assert_eq!(phone.screen.ids(), ["a"]);
    phone.happens(moved(Some(at("pi", "s1"))));
    assert_eq!(phone.screen.ids(), ["a"]);
    phone.happens(moved(Some(at("pi", "s9"))));
    assert!(phone.screen.rows.is_empty());
    assert_eq!(phone.last(FEED_WATCH)["session"], "s9");
    phone.happens(Event::Unpaired(COMPUTER));
    assert_eq!(phone.contexts.wake_at(), None);
    assert_eq!(phone.contexts.heard_at(&"ag_fay".into()), None);
}

#[test]
fn a_row_says_itself_whether_it_has_lost_cache_that_it_should_have_kept() {
    let words = [
        "cold_start",
        "stable",
        "warning",
        "bust",
        "full_bust",
        "unknown",
        "brand_new",
    ];
    let steps = words.iter().zip(1..);
    let steps: Vec<Value> = steps
        .map(|(word, at)| with(step(word, at), json!({"verdict": word})))
        .collect();
    let phone = Phone::with(&steps);
    let red = phone.screen.rows.iter().filter(|row| row.is_bust);
    let red: Vec<&str> = red.map(|row| &*row.key.0).collect();
    assert_eq!(red, ["full_bust", "bust"]);
}
