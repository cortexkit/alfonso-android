//! The way back to the first recorded step.

use phone_context::{Event, Failure, Older, StepKey, StepsStand};

use crate::support::*;

/// A step as the list of the older ones names it, with its number there.
fn listed(nth: i64) -> Value {
    let more = json!({"cursor": nth, "harness": null, "session": null, "source": null});
    with(step(&format!("s{nth}"), nth), more)
}

/// The steps with these numbers, and whether there are others before them.
fn list(from: i64, to: i64) -> Value {
    let steps: Vec<Value> = (from..to).map(listed).collect();
    older(&steps, from > 0)
}

/// Whoever looks at a chat with so many steps. The newest 200 are here.
fn long(count: i64) -> Phone {
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &list(count - 200, count));
    phone.answers(FEED, &page(&[], None, "c1"));
    phone
}

/// The same after so many pages.
fn after(pages: i64, count: i64) -> Phone {
    let mut phone = long(count);
    for nth in 0..pages {
        let to = count - 200 - nth * 500;
        phone.nears_the_end();
        phone.answers(HISTORY, &list((to - 500).max(0), to));
    }
    phone
}

fn older_of(phone: &Phone) -> Older {
    phone.facts().older
}

#[test]
fn each_word_of_the_screen_brings_one_page_until_the_first_step() {
    let mut phone = long(1_000);
    assert_eq!(older_of(&phone), Older::Exist);
    phone.waits(100 * SECOND);
    assert_eq!(phone.count(HISTORY), 1, "nobody has asked for more");
    for _ in 0..3 {
        phone.nears_the_end();
    }
    assert_eq!(phone.count(HISTORY), 2);
    assert_eq!(
        *phone.last(HISTORY),
        json!({"harness": "pi", "session": "s1", "before_cursor": 800, "limit": 500})
    );
    assert_eq!(phone.patience[&phone.number(HISTORY)], 20 * SECOND);
    assert_eq!(older_of(&phone), Older::Loading);
    phone.answers(HISTORY, &list(300, 800));
    assert_eq!(older_of(&phone), Older::Exist);
    assert_eq!((phone.count(HISTORY), phone.screen.rows.len()), (2, 700));
    phone.nears_the_end();
    assert_eq!(phone.last(HISTORY)["before_cursor"], 300);
    phone.answers(HISTORY, &list(0, 300));
    assert_eq!(older_of(&phone), Older::Nothing);
    let all: Vec<String> = (0..1_000).rev().map(|nth| format!("s{nth}")).collect();
    assert_eq!(phone.screen.ids(), all);
    let facts = phone.facts();
    assert_eq!(
        (facts.whole_down_to.as_ref(), facts.cache.steps),
        (None, 1_000)
    );
    phone.nears_the_end();
    assert_eq!(phone.count(HISTORY), 3, "there is nothing before the first");
}

#[test]
fn a_word_counts_only_for_older_steps_that_are_known_of_on_the_tab_in_front() {
    let mut phone = Phone::new();
    phone.nears_the_end();
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &list(800, 1_000));
    assert_eq!(phone.find(HISTORY), None, "nothing is read in advance");
    phone.happens(Event::NearTheEnd("ag_ben".into()));
    assert_eq!(phone.find(HISTORY), None);
    phone.happens(Event::Left);
    phone.nears_the_end();
    assert!(phone.open.is_empty());
    phone.opens("ag_fay", "pi", "s1");
    assert_eq!(phone.find(HISTORY), None);
    phone.session(None);
    phone.nears_the_end();
    assert_eq!(older_of(&phone), Older::Exist);
    phone.session(Some(2));
    assert_eq!(phone.find(HISTORY), None);
}

#[test]
fn two_steps_in_the_same_moment_keep_the_order_of_the_list() {
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    let same = |nth: i64| with(listed(nth), json!({"occurred_at_ms": 50}));
    phone.answers(HISTORY, &older(&[same(4), same(5), listed(60)], true));
    phone.nears_the_end();
    phone.answers(HISTORY, &older(&[listed(1), same(2), same(3)], false));
    assert_eq!(phone.screen.ids(), ["s60", "s5", "s4", "s3", "s2", "s1"]);
}

#[test]
fn a_page_that_fails_waits_for_the_next_word() {
    let mut phone = long(2_000);
    phone.nears_the_end();
    for wait in [1, 2, 4] {
        let number = phone.number(HISTORY);
        phone.open.remove(&number);
        phone.happens(Event::TooSlow(number));
        assert_eq!(older_of(&phone), Older::NotLoaded);
        assert_eq!(phone.facts().steps, StepsStand::Current);
        // The next word can come at once, and still waits for as long as after any other failure.
        phone.nears_the_end();
        assert_eq!(older_of(&phone), Older::Loading);
        assert_eq!(phone.find(HISTORY), None);
        phone.waits(wait * SECOND - 1);
        assert_eq!(phone.find(HISTORY), None);
        phone.waits(1);
        assert_eq!(phone.last(HISTORY)["before_cursor"], 1_800);
    }
    phone.fails(HISTORY, refused("store_unavailable"));
    let asked = phone.count(HISTORY);
    phone.waits(1_000 * SECOND);
    assert_eq!(phone.count(HISTORY), asked, "nobody has said a word");
    phone.nears_the_end();
    phone.answers(HISTORY, &list(1_300, 1_800));
    assert_eq!(older_of(&phone), Older::Exist);
    assert_eq!(phone.screen.rows.len(), 700);
}

#[test]
fn an_older_service_is_asked_once_in_a_session() {
    for (code, holds_for_all) in [("malformed", true), ("unknown_harness", false)] {
        let mut phone = long(1_000);
        phone.nears_the_end();
        phone.fails(HISTORY, refused(code));
        assert_eq!(older_of(&phone), Older::NotShown);
        assert_eq!(phone.screen.rows.len(), 200);
        let asked = phone.count(HISTORY);
        phone.nears_the_end();
        phone.happens(Event::Left);
        phone.opens("ag_fay", "pi", "s1");
        phone.nears_the_end();
        assert_eq!(
            (older_of(&phone), phone.count(HISTORY)),
            (Older::NotShown, asked)
        );
        // The chat of another program.
        phone.opens("ag_ben", "omp", "s2");
        phone.stands(FEED_WATCH);
        phone.answers(
            HISTORY,
            &older(&[with(listed(9), json!({"cursor": 9}))], true),
        );
        phone.happens(Event::NearTheEnd("ag_ben".into()));
        assert_eq!(phone.find(HISTORY).is_none(), holds_for_all, "{code}");
        // It may have been updated.
        phone.session(Some(2));
        phone.opens("ag_fay", "pi", "s1");
        phone.nears_the_end();
        assert_eq!(phone.last(HISTORY)["before_cursor"], 800);
    }
}

#[test]
fn a_program_whose_older_steps_arent_read_isnt_asked_for_at_each_opening() {
    let mut phone = Phone::new();
    phone.stands(FEED_WATCH);
    phone.fails(HISTORY, refused("unknown_harness"));
    phone.answers(FEED, &page(&[step("a", 1)], None, "c1"));
    phone.happens(Event::Left);
    phone.opens("ag_fay", "pi", "s1");
    phone.stands(FEED_WATCH);
    assert_eq!(
        (phone.count(HISTORY), older_of(&phone)),
        (1, Older::Unknown)
    );
    assert_eq!(phone.last(FEED)["after"], "c1");
    phone.session(Some(2));
    phone.stands(FEED_WATCH);
    assert_eq!(phone.count(HISTORY), 2);
}

#[test]
fn a_number_that_isnt_known_any_more_leads_to_the_newest_ones_once() {
    // Two pages are here. Then the store was made anew, and each step has another number.
    let mut phone = after(2, 2_000);
    let others = |from: i64, to: i64| {
        let steps = (from..to).map(|nth| with(listed(nth), json!({"cursor": nth + 7})));
        older(&steps.collect::<Vec<_>>(), from > 0)
    };
    phone.nears_the_end();
    phone.fails(HISTORY, refused("invalid_request"));
    let first = json!({"harness": "pi", "session": "s1"});
    assert_eq!(*phone.last(HISTORY), first);
    assert_eq!(phone.screen.rows.len(), 1_200);
    phone.answers(HISTORY, &others(1_800, 2_000));
    assert_eq!(
        (older_of(&phone), phone.find(HISTORY)),
        (Older::Exist, None)
    );
    // The way goes through what is here already.
    for from in [1_300, 800, 300] {
        phone.nears_the_end();
        assert_eq!(phone.last(HISTORY)["before_cursor"], from + 500 + 7);
        phone.answers(HISTORY, &others(from, from + 500));
    }
    assert_eq!(phone.screen.rows.len(), 1_700);
    assert_eq!(phone.facts().whole_down_to, None);

    // It's refused once more, so this chat can't be read further back.
    phone.nears_the_end();
    phone.fails(HISTORY, refused("invalid_request"));
    phone.answers(HISTORY, &others(1_800, 2_000));
    phone.nears_the_end();
    phone.fails(HISTORY, refused("invalid_request"));
    assert_eq!(
        (older_of(&phone), phone.find(HISTORY)),
        (Older::NotShown, None)
    );
    assert_eq!(phone.screen.rows.len(), 1_700);
}

#[test]
fn a_page_from_another_place_isnt_taken() {
    // The number is that of a newer step now, so the page would leave a hole or come from somewhere else.
    let mut phone = long(1_000);
    phone.nears_the_end();
    phone.answers(HISTORY, &list(400, 900));
    assert_eq!(phone.screen.rows.len(), 200);
    assert_eq!(phone.last(HISTORY).get("before_cursor"), None);
    phone.answers(HISTORY, &list(800, 1_000));
    phone.nears_the_end();
    assert_eq!(phone.last(HISTORY)["before_cursor"], 800);
}

#[test]
fn a_page_runs_beside_the_feed_and_the_word_of_the_feed_counts() {
    let mut phone = long(1_000);
    phone.nears_the_end();
    let changed = |nth: i64| with(step(&format!("s{nth}"), nth), json!({"verdict": "bust"}));
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    // One that the page has, too, and a new one.
    phone.answers(FEED, &page(&[changed(700), step("new", 5_000)], None, "c2"));
    assert_eq!(phone.screen.ids()[0], "new");
    assert_eq!(phone.screen.ids()[201], "s700");
    assert_eq!(phone.facts().whole_down_to, Some(StepKey("s800".into())));
    phone.answers(HISTORY, &list(300, 800));
    assert_eq!(phone.screen.rows.len(), 701);
    assert_eq!(phone.facts().whole_down_to, None);
    assert_eq!(phone.facts().cache.busts, 1);
}

#[test]
fn old_steps_dont_lead_to_a_reading_of_what_fills_the_context() {
    let mut phone = Phone::new();
    phone.answers(RUNNER, &runner("runs"));
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &list(800, 1_000));
    phone.answers(FEED, &page(&[], None, "c1"));
    phone.answers(SECTION, &breakdown(400, "v1"));
    phone.waits(5 * SECOND);
    phone.answers(SECTION, &breakdown(400, "v1"));
    let before = phone.count(SECTION);
    phone.nears_the_end();
    phone.answers(HISTORY, &list(300, 800));
    phone.waits(5 * SECOND);
    assert_eq!(phone.find(SECTION), None);
    assert!(phone.count(SECTION) >= before);
}

#[test]
fn a_new_step_drops_none_and_leaving_keeps_the_newest_thousand() {
    let mut phone = after(3, 3_000);
    assert_eq!(phone.screen.rows.len(), 1_700);
    phone.makes(step("new", 9_000), "c2");
    let ids = phone.screen.ids();
    assert_eq!((ids.len(), ids[0], ids[1_700]), (1_701, "new", "s1300"));
    // A lost session isn't the person who leaves.
    phone.session(Some(2));
    assert_eq!(phone.screen.rows.len(), 1_701);
    phone.happens(Event::Left);
    phone.opens("ag_fay", "pi", "s1");
    let ids = phone.screen.ids();
    assert_eq!((ids.len(), ids[0], ids[999]), (1_000, "new", "s2001"));
    assert_eq!(phone.facts().cache.steps, 1_000);
    assert_eq!(
        (older_of(&phone), phone.facts().whole_down_to.as_ref()),
        (Older::Exist, None)
    );
    // The way begins at the oldest one that is here.
    phone.nears_the_end();
    assert_eq!(phone.last(HISTORY)["before_cursor"], 2_001);
    phone.answers(HISTORY, &list(1_501, 2_001));
    let ids = phone.screen.ids();
    assert_eq!((ids.len(), ids[1_499]), (1_500, "s1501"));
    assert_eq!(phone.facts().whole_down_to, None);
}

#[test]
fn a_tab_that_was_left_without_a_number_reads_the_newest_ones_again() {
    let mut phone = long(1_000);
    let fresh: Vec<Value> = (1_000..2_200)
        .map(|at| step(&format!("s{at}"), at))
        .collect();
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    phone.answers(FEED, &page(&fresh, None, "c2"));
    assert_eq!(phone.screen.rows.len(), 1_400);
    // The feed names no numbers, and all that had one have gone.
    phone.happens(Event::Left);
    phone.opens("ag_fay", "pi", "s1");
    phone.stands(FEED_WATCH);
    assert_eq!(phone.last(HISTORY).get("before_cursor"), None);
    phone.answers(HISTORY, &list(2_000, 2_200));
    phone.answers(FEED, &page(&[], None, "c2"));
    assert_eq!(
        (
            phone.screen.rows.len(),
            phone.facts().whole_down_to.as_ref()
        ),
        (1_000, None)
    );
    for from in [1_500, 1_000, 500] {
        phone.nears_the_end();
        phone.answers(HISTORY, &list(from, from + 500));
    }
    assert_eq!(
        (
            phone.screen.rows.len(),
            phone.facts().whole_down_to.as_ref()
        ),
        (1_700, None)
    );
}

#[test]
fn a_feed_that_begins_anew_keeps_thousands_that_join_and_no_others() {
    let expires = |phone: &mut Phone| {
        phone.notice(FEED_WATCH, &json!({"through": "c9"}));
        phone.fails(FEED, refused("cursor_expired"));
    };
    // The newest ones reach down to what is here.
    let mut phone = after(6, 5_000);
    let held = phone.screen.rows.len();
    assert_eq!(held, 3_200);
    phone.nears_the_end();
    let asked = phone.number(HISTORY);
    expires(&mut phone);
    assert!(
        !phone.open.contains_key(&asked),
        "its place may be none any more"
    );
    phone.answers(HISTORY, &list(4_900, 5_100));
    phone.answers(FEED, &page(&[], None, "c9"));
    assert_eq!(phone.screen.rows.len(), held + 100);
    assert_eq!(older_of(&phone), Older::Exist);
    // One that was told late during the break could be missing below.
    let line = Some(StepKey("s4900".into()));
    assert_eq!(phone.facts().whole_down_to, line);
    // The way goes on at its end, and the line stays.
    phone.nears_the_end();
    assert_eq!(phone.last(HISTORY)["before_cursor"], 1_800);
    phone.answers(HISTORY, &list(1_300, 1_800));
    assert_eq!(phone.facts().whole_down_to, line);

    // They don't, so there is a hole. Below it nothing stays, and the way begins anew.
    let mut phone = after(6, 5_000);
    expires(&mut phone);
    // The end that the person is near then is gone with the steps.
    phone.nears_the_end();
    assert_eq!(older_of(&phone), Older::Loading);
    phone.answers(HISTORY, &list(5_800, 6_000));
    phone.answers(FEED, &page(&[], None, "c9"));
    assert_eq!((phone.screen.rows.len(), phone.find(HISTORY)), (200, None));
    assert_eq!(
        (older_of(&phone), phone.facts().whole_down_to.as_ref()),
        (Older::Exist, None)
    );
    phone.nears_the_end();
    assert_eq!(phone.last(HISTORY)["before_cursor"], 5_800);
}

#[test]
fn a_feed_that_doesnt_know_its_place_makes_all_numbers_void() {
    let mut phone = after(2, 2_000);
    phone.notice(FEED_WATCH, &json!({"through": "d1"}));
    phone.fails(FEED, refused("invalid_request"));
    phone.answers(HISTORY, &list(1_800, 2_000));
    phone.answers(FEED, &page(&[], None, "d1"));
    assert_eq!(phone.screen.rows.len(), 1_200);
    assert_eq!(phone.facts().whole_down_to, Some(StepKey("s1800".into())));
    // The line moves down with each page.
    phone.nears_the_end();
    assert_eq!(phone.last(HISTORY)["before_cursor"], 1_800);
    phone.answers(HISTORY, &list(1_300, 1_800));
    assert_eq!(phone.facts().whole_down_to, Some(StepKey("s1300".into())));
    phone.nears_the_end();
    phone.answers(HISTORY, &list(800, 1_300));
    assert_eq!(phone.facts().whole_down_to, None);
}

#[test]
fn a_page_without_a_new_place_isnt_the_beginning_of_an_endless_way() {
    for steps in [json!([]), json!([step("without a number", 5)])] {
        let mut phone = long(1_000);
        phone.nears_the_end();
        let page = json!({"result": {"steps": steps, "earlier_steps": true}});
        phone.answers(HISTORY, &page);
        assert_eq!(older_of(&phone), Older::NotShown);
        phone.nears_the_end();
        assert_eq!(phone.find(HISTORY), None);
    }
    // One that can't be read has a number all the same.
    let mut phone = long(1_000);
    phone.nears_the_end();
    let broken = with(listed(5), json!({"verdict": null}));
    phone.answers(HISTORY, &older(&[broken, listed(6)], true));
    assert_eq!(
        (older_of(&phone), phone.facts().unreadable),
        (Older::Exist, 1)
    );
    phone.nears_the_end();
    assert_eq!(phone.last(HISTORY)["before_cursor"], 5);
    phone.fails(HISTORY, Failure::WayLost);
}
