//! What Magic Context says: what fills the context, the summary, and why the history was rebuilt.

use phone_context::{
    Event, Failure, Fate, Fills, NoSteps, PanelFills, Part, RebuiltFor, StepsStand, SummaryStands,
};

use crate::support::*;

fn fills(phone: &Phone) -> &Fills {
    &phone.facts().fills
}

/// A phone that knows the runner, and nothing else.
fn asking() -> Phone {
    let mut phone = Phone::new();
    phone.answers(RUNNER, &runner("runs"));
    phone
}

fn session() -> Value {
    json!({"runner": "runs", "harness": "pi", "session": "s1"})
}

#[test]
fn the_runner_is_asked_for_once_for_the_tab_and_the_panel() {
    let mut phone = Phone::new();
    phone.opens_panel();
    assert_eq!(phone.count(RUNNER), 1);
    assert_eq!(
        *phone.last(RUNNER),
        json!({"harness": "pi", "session": "s1"})
    );
    phone.answers(RUNNER, &runner("runs"));
    let params = json!({"section": "token_breakdown", "session": session()});
    assert_eq!(
        *phone.last(SECTION),
        json!({"section": "summarizer", "session": session()})
    );
    assert!(phone.asked.contains(&(SECTION, params)));
    assert_eq!(*phone.last(CONTEXT_WATCH), json!({"sessions": [session()]}));
    phone.happens(Event::Left);
    phone.opens("ag_fay", "pi", "s1");
    assert_eq!(phone.count(RUNNER), 1);
    // The sessions of the program `broca` are run by itself, so nobody has to be asked.
    phone.opens("ag_ben", "broca", "s2");
    assert_eq!(phone.count(RUNNER), 1);
    assert_eq!(phone.last(SECTION)["session"]["runner"], "broca");
}

#[test]
fn a_runner_that_isnt_accepted_is_asked_for_once_more() {
    let mut phone = asking();
    phone.fails(SECTION, refused("session_runner_mismatch"));
    assert_eq!(phone.find(CONTEXT_WATCH), None);
    phone.answers(RUNNER, &runner("other"));
    assert_eq!(phone.last(SECTION)["session"]["runner"], "other");
    phone.fails(SECTION, refused("session_runner_mismatch"));
    assert_eq!(
        (phone.count(RUNNER), fills(&phone)),
        (2, &Fills::CannotBreakDown)
    );
}

/// The runner changes twice in a row. What was given up for the first change is asked for again after the second.
#[test]
fn a_runner_that_changes_again_is_found_all_the_same() {
    let mut phone = asking();
    phone.fails_summary(refused("session_runner_mismatch"));
    phone.answers(RUNNER, &runner("second"));
    phone.fails_summary(refused("session_runner_mismatch"));
    phone.answers(SECTION, &breakdown(400, "v1"));
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&[], false));
    phone.answers(FEED, &page(&[step("a", 1)], None, "c1"));
    phone.waits(5 * SECOND);
    phone.fails(SECTION, refused("session_runner_mismatch"));
    phone.answers(RUNNER, &runner("third"));
    phone.answers_summary(json!({"state": "running"}));
    let summary = phone.facts().summary.clone().expect("it's asked for again");
    assert_eq!(summary.stands, SummaryStands::Running);
}

#[test]
fn a_runner_that_nobody_knows_is_asked_for_again() {
    let mut phone = Phone::new();
    let elsewhere = json!({"result": {"runner": "runs", "heldOn": "attic"}});
    phone.answers(RUNNER, &elsewhere);
    assert_eq!(*fills(&phone), Fills::NotRead);
    phone.waits(SECOND);
    phone.answers(RUNNER, &json!({"result": {"runner": null}}));
    phone.waits(2 * SECOND);
    phone.answers(RUNNER, &runner("runs"));
    assert_eq!(*fills(&phone), Fills::Reading);
}

#[test]
fn a_new_step_leads_to_a_reading_every_five_seconds_at_most() {
    let mut phone = Phone::with(&[step("a", 1)]);
    phone.makes(step("b", 1), "c2");
    phone.waits(5 * SECOND);
    assert_eq!(phone.last(SECTION)["if_version"], "v1");
    let same = json!({"result": {"state": "unchanged", "version": "v1"}});
    phone.answers(SECTION, &same);
    assert_eq!(phone.total(), Some(400));
    let count = |phone: &Phone| {
        let is_it = |(name, params): &&(&str, Value)| {
            *name == SECTION && params["section"] == "token_breakdown"
        };
        phone.asked.iter().filter(is_it).count()
    };
    let before = count(&phone);
    phone.waits(100 * SECOND);
    assert_eq!(count(&phone), before, "nothing is new");
    for nth in 3..13 {
        let through = format!("c{nth}");
        phone.makes(step(&through, nth), &through);
        phone.waits(SECOND);
        if phone.find(SECTION).is_some() {
            phone.answers(SECTION, &breakdown(400 + nth as u64, &through));
        }
    }
    phone.waits(100 * SECOND);
    // At once, and after five and ten seconds. The last one has seen the last step.
    assert_eq!((count(&phone) - before, phone.total()), (3, Some(412)));
}

#[test]
fn a_failure_keeps_what_is_here_and_is_tried_again() {
    let mut phone = Phone::with(&[step("a", 1)]);
    phone.makes(step("b", 1), "c2");
    phone.waits(5 * SECOND);
    for wait in [5, 10, 20, 40, 60, 60] {
        phone.fails(SECTION, refused("store_unavailable"));
        assert_eq!(
            (phone.total(), phone.facts().fills_failed),
            (Some(400), true)
        );
        phone.waits(wait * SECOND - 1);
        assert_eq!(phone.find(SECTION), None);
        phone.waits(1);
    }
    phone.answers(SECTION, &json!({"result": {"state": "ready"}}));
    assert!(phone.facts().fills_failed, "that was no answer");
    phone.waits(60 * SECOND);
    phone.answers(SECTION, &breakdown(410, "v2"));
    assert_eq!(
        (phone.total(), phone.facts().fills_failed),
        (Some(410), false)
    );
}

#[test]
fn what_magic_context_cant_do_for_a_chat_waits_until_the_tab_comes_back() {
    for code in ["app_op_unavailable", "invalid_params", "session_not_found"] {
        let mut phone = asking();
        phone.fails(SECTION, refused(code));
        assert_eq!(*fills(&phone), Fills::CannotBreakDown);
        phone.waits(300 * SECOND);
        assert_eq!(phone.find(SECTION), None);
        phone.happens(Event::Left);
        phone.opens("ag_fay", "pi", "s1");
        phone.answers(SECTION, &breakdown(400, "v1"));
        assert_eq!(phone.total(), Some(400));
    }
}

#[test]
fn what_a_computer_doesnt_offer_waits_for_its_next_session() {
    let mut phone = asking();
    phone.fails(SECTION, refused("fed_unknown_module"));
    assert_eq!(*fills(&phone), Fills::CannotBreakDown);
    let before = phone.count(SECTION);
    phone.waits(300 * SECOND);
    phone.opens("ag_ben", "broca", "s2");
    assert_eq!(
        (phone.count(SECTION), fills(&phone)),
        (before, &Fills::CannotBreakDown)
    );
    phone.session(Some(2));
    assert_eq!(
        (phone.count(SECTION), fills(&phone)),
        (before + 2, &Fills::Reading)
    );
}

#[test]
fn a_chat_that_isnt_managed_has_the_last_number_of_the_provider() {
    // A request that has failed reports nothing, and its prompt is the sum of nothing. That doesn't empty the context.
    let nothing = json!({"input": null, "cache_read": null, "cache_write": null, "output": null, "prompt": 0});
    let failed = with(step("failed", 3), nothing);
    let mut phone = asking();
    phone.answers(SECTION, &not_managed());
    assert_eq!(*fills(&phone), Fills::NotManaged { provider: None });
    phone.stands(FEED_WATCH);
    phone.answers(
        HISTORY,
        &older(&[step("a", 1), step("b", 2), failed], false),
    );
    phone.answers(FEED, &page(&[], None, "c1"));
    let provider = |phone: &Phone| match fills(phone) {
        Fills::NotManaged { provider } => provider.map(|one| (one.count, one.is_estimate)),
        other => panic!("{other:?}"),
    };
    assert_eq!(provider(&phone), Some((100, false)));
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    let guessed = with(step("c", 4), json!({"prompt": 130, "estimated": ["input"]}));
    phone.answers(FEED, &page(&[guessed], None, "c2"));
    assert_eq!(provider(&phone), Some((130, true)));
}

#[test]
fn the_panel_gets_one_reading_and_nothing_else() {
    let mut phone = Phone::alone();
    phone.session(Some(1));
    phone.opens_panel();
    assert_eq!(phone.panel, Some(PanelFills::Reading));
    phone.answers(RUNNER, &runner("runs"));
    let first = breakdown(1_200, "v1");
    phone.answers(SECTION, &first);
    let Some(PanelFills::Bar(bar)) = &phone.panel else {
        panic!("{:?}", phone.panel);
    };
    assert!(bar.is_past_the_window && bar.used.expect("a share").part == 1.2);
    // The bar is as long as all that is in it, and the part that wasn't counted has no place.
    let stretches = bar
        .stretches
        .iter()
        .map(|one| (one.part.clone(), one.share));
    let expected = [(Some(Part::SystemPrompt), 0.25), (None, 0.75)];
    assert_eq!(stretches.collect::<Vec<_>>(), expected);
    phone.waits(500 * SECOND);
    assert_eq!((phone.asked.len(), phone.contexts.wake_at()), (2, None));
    // The next one asks again, and a failure isn't tried again.
    phone.happens(Event::PanelClosed);
    phone.opens_panel();
    assert_eq!(phone.last(SECTION)["if_version"], "v1");
    phone.fails(SECTION, Failure::WayLost);
    assert!(matches!(phone.panel, Some(PanelFills::Bar(_))));
    phone.waits(500 * SECOND);
    assert_eq!((phone.asked.len(), phone.contexts.wake_at()), (3, None));
    // One that closes before its answer is there gives it up.
    phone.happens(Event::PanelClosed);
    phone.opens_panel();
    phone.happens(Event::PanelClosed);
    assert!(phone.open.is_empty());
}

#[test]
fn a_panel_whose_session_was_lost_gets_its_reading_in_the_next_one() {
    let mut phone = Phone::alone();
    phone.opens_panel();
    assert!(phone.open.is_empty());
    phone.session(Some(1));
    phone.answers(RUNNER, &runner("runs"));
    phone.session(Some(2));
    phone.answers(SECTION, &breakdown(400, "v1"));
    assert!(matches!(phone.panel, Some(PanelFills::Bar(_))));
}

/// The panel would say "Reading" for as long as it's open, and nobody would read.
#[test]
fn a_panel_whose_reading_has_failed_gets_another_one_in_the_next_session() {
    let mut phone = Phone::alone();
    phone.session(Some(1));
    phone.opens_panel();
    phone.answers(RUNNER, &runner("runs"));
    phone.fails(SECTION, Failure::WayLost);
    assert_eq!(phone.panel, Some(PanelFills::NotRead));
    phone.session(Some(2));
    phone.answers(SECTION, &breakdown(400, "v1"));
    assert!(matches!(phone.panel, Some(PanelFills::Bar(_))));
    // What is known stays, and it's no reason for another reading.
    phone.session(Some(3));
    assert!(phone.open.is_empty());
}

#[test]
fn a_summary_is_read_with_each_notice_and_without_a_watch_every_five_seconds() {
    let mut phone = asking();
    let run = |done: u64| json!({"state": "running", "wrapup": {"done_messages": done, "total_messages": 120, "runs_done": 2}});
    phone.answers_summary(run(34));
    let summary = phone.facts().summary.clone().expect("one is under way");
    let progress = summary.progress.expect("numbers");
    assert_eq!(
        (progress.done, progress.all, summary.run),
        (34, 120, Some(3))
    );
    let count = |phone: &Phone| {
        let is_it =
            |(name, params): &&(&str, Value)| *name == SECTION && params["section"] == "summarizer";
        phone.asked.iter().filter(is_it).count()
    };
    phone.waits(5 * SECOND);
    phone.answers_summary(run(40));
    phone.stands(CONTEXT_WATCH);
    phone.answers_summary(run(41));
    let before = count(&phone);
    phone.waits(60 * SECOND);
    assert_eq!(count(&phone), before);
    let about = |session: &str| json!({"kind": "changes", "sessions": [with(session_of(session), json!({}))]});
    phone.notice(CONTEXT_WATCH, &about("another"));
    assert_eq!(count(&phone), before);
    phone.notice(CONTEXT_WATCH, &about("s1"));
    // What comes while it's being read is read afterwards.
    phone.notice(CONTEXT_WATCH, &json!({"result": about("s1")}));
    assert_eq!(count(&phone), before + 1);
    phone.answers_summary(json!({"state": "paused", "until_ms": 99}));
    let summary = phone.facts().summary.clone().expect("it's paused");
    assert_eq!(
        (summary.stands, summary.next_try),
        (SummaryStands::PausedAfterFailure, Some(99))
    );
    phone.answers_summary(json!({"state": "idle", "unsummarized_messages": 3}));
    assert_eq!(phone.facts().summary, None);
    // The watch ends, and is opened again a little later. Until then it's read from time to time.
    phone.watch_ends(CONTEXT_WATCH, Err(Failure::WayLost));
    phone.waits(2 * SECOND);
    assert!(phone.find(CONTEXT_WATCH).is_some());
}

/// No model goes before what the summary waits for; other words belong beside the usual waiting notice.
#[test]
fn a_summary_that_no_model_may_make_says_what_the_person_can_do() {
    let mut phone = asking();
    let row = |code: &str| {
        json!({
            "state": "waiting", "on": "capacity", "until_ms": 99,
            "cause": {"code": code, "message": "Allow it in the settings."},
        })
    };
    phone.answers_summary(row("no_model"));
    let summary = phone.facts().summary.clone().expect("it waits");
    assert_eq!(summary.stands, SummaryStands::NoModel);
    assert_eq!(
        summary.message.as_deref(),
        Some("Allow it in the settings.")
    );

    phone.waits(5 * SECOND);
    phone.answers_summary(row("from_a_later_version"));
    let summary = phone.facts().summary.clone().expect("it waits");
    assert_eq!(summary.stands, SummaryStands::WaitsForModel);
    assert_eq!(
        summary.message.as_deref(),
        Some("Allow it in the settings.")
    );
    assert_eq!(summary.next_try, Some(99));
}

#[test]
fn a_summary_pause_uses_a_readable_reason_even_when_the_code_is_new() {
    let cases = [
        ("The earlier approval no longer applies.".to_owned(), true),
        ("x".repeat(500), true),
        ("x".repeat(501), false),
        (" ".to_owned(), false),
        ("\u{200D}".to_owned(), false),
        ("hidden\u{200B}".to_owned(), false),
    ];
    for (message, readable) in cases {
        let mut phone = asking();
        phone.answers_summary(json!({
            "state": "paused", "until_ms": 99,
            "cause": {"code": "spending_changed", "message": message},
        }));
        let summary = phone
            .facts()
            .summary
            .as_ref()
            .expect("the summary is paused");
        assert_eq!(summary.next_try, Some(99));
        assert_eq!(
            summary.message.as_deref(),
            readable.then_some(message.as_str())
        );
        assert_eq!(
            summary.stands,
            if readable {
                SummaryStands::Paused
            } else {
                SummaryStands::PausedAfterFailure
            }
        );
    }
}

fn session_of(name: &str) -> Value {
    with(session(), json!({"session": name}))
}

#[test]
fn a_computer_without_steps_still_shows_the_rest() {
    let mut phone = asking();
    phone.stands(FEED_WATCH);
    phone.fails(HISTORY, refused("fed_unknown_module"));
    phone.fails(FEED, refused("fed_unknown_module"));
    let steps = phone.facts().steps;
    assert_eq!(steps, StepsStand::Unavailable(NoSteps::NotOffered));
    phone.answers(SECTION, &breakdown(400, "v1"));
    // Nobody tells of changes, so it's read from time to time.
    phone.waits(5 * SECOND);
    phone.answers(SECTION, &breakdown(410, "v2"));
    phone.stands(CONTEXT_WATCH);
    phone.waits(5 * SECOND);
    phone.answers(SECTION, &breakdown(420, "v3"));
    phone.waits(100 * SECOND);
    assert_eq!(phone.find(SECTION), None);
    phone.notice(CONTEXT_WATCH, &json!({"sessions": [session()]}));
    phone.answers(SECTION, &breakdown(430, "v4"));
    assert_eq!(phone.total(), Some(430));
}

fn decisions(views: &[u64], missing: &[u64]) -> Value {
    let one = |view: &u64| {
        json!({"view_version": view, "cause": "over_limit", "status": "refused", "dropped_count": 0, "dropped_tokens": 0,
            "changes": {"model": null, "tool_set": true}})
    };
    let decisions: Vec<Value> = views.iter().map(one).collect();
    json!({"result": {"state": "ready", "decisions": decisions, "missing": missing}})
}

#[test]
fn each_view_is_asked_about_once_and_only_for_steps_that_lost_their_cache() {
    let steps = [
        rebuilt("a", 1, 11),
        rebuilt("b", 2, 12),
        rebuilt("same view", 3, 12),
        with(step("kept", 4), json!({"view_version": 13})),
        with(
            rebuilt("other cause", 5, 14),
            json!({"cause": "cache_expired"}),
        ),
        rebuilt("too large", 6, 1 << 53),
        with(rebuilt("warned", 7, 15), json!({"verdict": "warning"})),
    ];
    let mut phone = Phone::with(&steps);
    // The newest first.
    assert_eq!(
        *phone.last(WHY),
        json!({"session": session(), "views": [15, 12, 11]})
    );
    phone.fails(WHY, refused("store_unavailable"));
    phone.waits(SECOND);
    phone.answers(WHY, &decisions(&[12, 15], &[11]));
    let why = |phone: &Phone, id: &str| {
        let row = phone.screen.rows.iter().find(|row| &*row.key.0 == id);
        row.expect("a row").rebuilt.clone()
    };
    let reason = why(&phone, "b").expect("a reason");
    assert_eq!(
        (&reason.why, reason.fate),
        (&RebuiltFor::Full, Some(Fate::Refused))
    );
    assert!(reason.tools_changed && reason.model.is_none() && reason.dropped.is_none());
    assert_eq!(why(&phone, "same view"), Some(reason));
    assert_eq!((why(&phone, "a"), why(&phone, "kept")), (None, None));
    // The same steps again, and a new one with a view that is known.
    let before = phone.count(WHY);
    phone.notice(FEED_WATCH, &json!({"through": "c2"}));
    phone.answers(
        FEED,
        &page(&[steps[0].clone(), rebuilt("c", 8, 12)], None, "c2"),
    );
    assert_eq!(phone.count(WHY), before);
    assert!(why(&phone, "c").is_some());
}

#[test]
fn at_most_a_hundred_views_are_in_one_question() {
    let steps: Vec<Value> = (0..150)
        .map(|n| rebuilt(&format!("s{n}"), n, n as u64))
        .collect();
    let mut phone = Phone::with(&steps);
    let views = |phone: &Phone| -> Vec<u64> {
        let views = phone.last(WHY)["views"].as_array().expect("a list");
        views
            .iter()
            .map(|view| view.as_u64().expect("a number"))
            .collect()
    };
    let first = views(&phone);
    assert_eq!((first.len(), first[0], first[99]), (100, 149, 50));
    phone.answers(WHY, &decisions(&first, &[]));
    let second = views(&phone);
    assert_eq!((second.len(), second[0], second[49]), (50, 49, 0));
    phone.answers(WHY, &decisions(&[], &second));
    assert_eq!(phone.find(WHY), None);
    // An older Magic Context doesn't understand the question.
    let mut phone = Phone::with(&steps);
    phone.fails(WHY, refused("invalid_params"));
    phone.waits(100 * SECOND);
    assert_eq!(phone.find(WHY), None);
}

/// How often it was asked what fills the context.
fn asked_what_fills(phone: &Phone) -> usize {
    let is_it = |(name, params): &&(&str, Value)| {
        *name == SECTION && params["section"] == "token_breakdown"
    };
    phone.asked.iter().filter(is_it).count()
}

fn waits_for_a_message() -> Failure {
    refused_with(
        "store_unavailable",
        &json!({"reason": "waits_for_next_message"}),
    )
}

#[test]
fn recorded_causes_do_not_change_a_context_read_refusal() {
    let sample: Value = serde_json::from_slice(include_bytes!(
        "fixtures/mc-causes-v1/chat_ready_with_next_message.json"
    ))
    .unwrap();
    let response = &sample["response"]["error"];
    let code = response["code"].as_str().unwrap();
    let detail = response["detail"].clone();
    let mut before = detail.clone();
    assert!(before.as_object_mut().unwrap().remove("causes").is_some());
    for detail in [&before, &detail] {
        let mut phone = asking();
        phone.fails(SECTION, refused_with(code, detail));
        phone.waits(500 * SECOND);
        assert_eq!(*fills(&phone), Fills::StartsWithNextMessage);
        assert!(!phone.facts().fills_failed);
        assert_eq!(asked_what_fills(&phone), 1);
    }
}

/// A chat with one step from before it was moved. Magic Context was asked before the steps were there.
fn moved_chat() -> Phone {
    let mut phone = asking();
    phone.fails(SECTION, waits_for_a_message());
    phone.answers_summary(json!({"state": "idle"}));
    phone.stands(FEED_WATCH);
    phone.answers(HISTORY, &older(&[rebuilt("a", 1, 11)], false));
    phone.answers(FEED, &page(&[], None, "c1"));
    phone.fails(WHY, waits_for_a_message());
    phone.stands(CONTEXT_WATCH);
    phone.answers_summary(json!({"state": "idle"}));
    phone.notice(
        CONTEXT_WATCH,
        &json!({"result": {"kind": "resync", "sessions": [session()]}}),
    );
    phone.answers_summary(json!({"state": "idle"}));
    phone
}

#[test]
fn a_chat_that_waits_for_its_next_message_isnt_asked_about_again() {
    let mut phone = moved_chat();
    phone.waits(3_600 * SECOND);
    assert_eq!(*fills(&phone), Fills::StartsWithNextMessage);
    assert!(!phone.facts().fills_failed);
    assert_eq!((asked_what_fills(&phone), phone.count(WHY)), (1, 1));
}

/// What it's called, and what happens.
type Way = (&'static str, fn(&mut Phone));

#[test]
fn it_is_asked_about_again_with_a_step_a_notice_a_pull_and_a_new_look() {
    let ways: [Way; 4] = [
        ("a step", |phone| phone.makes(step("b", 2), "c2")),
        ("a notice", |phone| {
            phone.notice(
                CONTEXT_WATCH,
                &json!({"kind": "changes", "sessions": [session()]}),
            );
        }),
        ("a pull", |phone| {
            phone.happens(Event::Pulled("ag_fay".into()));
        }),
        ("a new look", |phone| {
            phone.happens(Event::Left);
            phone.opens("ag_fay", "pi", "s1");
        }),
    ];
    for (way, happens) in ways {
        let mut phone = moved_chat();
        phone.waits(60 * SECOND);
        happens(&mut phone);
        assert_eq!(asked_what_fills(&phone), 2, "{way}");
        assert_eq!(*fills(&phone), Fills::StartsWithNextMessage, "{way}");
        // Still nothing. It rests once more.
        phone.fails(SECTION, waits_for_a_message());
        phone.waits(3_600 * SECOND);
        assert_eq!(asked_what_fills(&phone), 2, "{way}");
        phone.happens(Event::Pulled("ag_fay".into()));
        phone.answers(SECTION, &breakdown(400, "v1"));
        assert_eq!(phone.total(), Some(400), "{way}");
    }
}

/// The answer is from before the message, and nobody would tell of it once more.
#[test]
fn a_message_that_comes_while_the_question_is_out_isnt_missed() {
    let mut phone = asking();
    phone.stands(CONTEXT_WATCH);
    phone.notice(
        CONTEXT_WATCH,
        &json!({"kind": "changes", "sessions": [session()]}),
    );
    phone.fails(SECTION, waits_for_a_message());
    phone.waits(5 * SECOND);
    phone.answers(SECTION, &breakdown(400, "v1"));
    assert_eq!(phone.total(), Some(400));
}

/// A chat that is being loaded says the same code, and its answer can be there in a moment.
#[test]
fn without_that_reason_it_is_tried_again() {
    let details = [
        Value::Null,
        json!({}),
        json!({"reason": "loading"}),
        json!([]),
    ];
    for detail in details {
        let mut phone = asking();
        phone.fails(SECTION, refused_with("store_unavailable", &detail));
        assert_eq!(*fills(&phone), Fills::NotRead, "{detail}");
        phone.waits(5 * SECOND);
        phone.answers(SECTION, &breakdown(400, "v1"));
        assert_eq!(phone.total(), Some(400));
    }
}

#[test]
fn the_panel_says_it_too() {
    let mut phone = Phone::alone();
    phone.session(Some(1));
    phone.opens_panel();
    phone.answers(RUNNER, &runner("runs"));
    phone.fails(SECTION, waits_for_a_message());
    assert_eq!(phone.panel, Some(PanelFills::StartsWithNextMessage));
    assert_eq!(phone.contexts.wake_at(), None);
}
