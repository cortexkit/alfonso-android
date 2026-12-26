//! What a step and the whole run say about themselves.

use phone_run::{Detail, RunKind, Stands, State, StepKind, Why, WorkTime};

use crate::support::*;

/// The card of one step.
fn card(step: Value) -> phone_run::Card {
    let id = step["id"].as_str().expect("an id").to_owned();
    Phone::shows(&graph("v1", "running", &[step])).0.card(&id)
}

fn stands(state: &str, more: Value) -> (State, WorkTime) {
    let card = card(with(step("a", state, &[]), more));
    (card.state, card.time)
}

fn whole(state: &str, nodes: &[Value]) -> phone_run::Whole {
    Phone::shows(&graph("v1", state, nodes))
        .0
        .shown()
        .whole
        .clone()
}

/// The list of the test `everyStateHasItsStepStateAndWord` of the app for the iPhone. Words that mean an end elsewhere mean nothing here.
#[test]
fn each_word_is_its_own_state_and_no_other_word_is_an_end() {
    let states = [
        ("pending", State::NotStarted),
        ("running", State::Running),
        ("paused", State::Paused),
        ("delivered", State::WaitsForReview),
        ("done", State::Done),
        ("failed", State::Failed),
        ("cancelled", State::Cancelled),
        ("skipped", State::Skipped),
        ("thinking", State::Unknown),
        ("completed", State::Unknown),
        ("Done", State::Unknown),
        ("", State::Unknown),
    ];
    for (word, state) in states {
        assert_eq!(stands(word, json!({})).0, state, "{word}");
        assert_eq!(whole(word, &[]).state, state, "{word}");
    }
}

#[test]
fn a_running_step_says_what_its_worker_does_now() {
    let run = |state: &str, on: Value| {
        let run = with(
            json!({"state": state, "sinceMs": 7_000}),
            json!({"waitingOn": on}),
        );
        stands("running", json!({"startedAtMs": 1_000, "runState": run}))
    };
    let since = WorkTime::Since {
        since: 1_000,
        paused_for: 0,
    };
    let in_state = WorkTime::InState(7_000);
    assert_eq!(run("running", Value::Null), (State::Running, since));
    assert_eq!(run("waiting", Value::Null), (State::Waiting, in_state));
    assert_eq!(
        run("waiting", json!("research")),
        (State::Waiting, in_state)
    );
    assert_eq!(
        run("waiting", json!("the moon")),
        (State::Waiting, in_state)
    );
    assert_eq!(
        run("waiting", json!("answer")),
        (State::WaitsForAnswer, in_state)
    );
    assert_eq!(run("paused", Value::Null), (State::Paused, in_state));
    // Nobody has said that it runs.
    assert_eq!(
        run("dreaming", Value::Null),
        (State::Unknown, WorkTime::Unknown)
    );
    let broken = stands(
        "running",
        json!({"startedAtMs": 1_000, "runState": "running"}),
    );
    assert_eq!(broken, (State::Unknown, WorkTime::Unknown));
    // For a step that is over, or was never begun, its worker has nothing to say.
    for (word, state) in [("done", State::Done), ("pending", State::NotStarted)] {
        let run = json!({"runState": {"state": "running", "sinceMs": 7_000}});
        assert_eq!(stands(word, run), (state, WorkTime::Unknown));
    }
}

#[test]
fn a_time_is_only_said_when_it_is_known() {
    let times = |began: Value, ended: Value| json!({"startedAtMs": began, "endedAtMs": ended});
    let none = Value::Null;
    assert_eq!(
        stands("done", times(json!(0), json!(125_000))).1,
        WorkTime::Took {
            time: 125_000,
            began: 0,
            ended: 125_000
        }
    );
    for (began, ended) in [
        (json!(9_820_000), none.clone()),
        (none.clone(), json!(125_000)),
        (json!(20_000), json!(10_000)),
        (json!(i64::MIN), json!(i64::MAX)),
        (json!("soon"), json!(125_000)),
    ] {
        assert_eq!(
            stands("done", times(began, ended)),
            (State::Done, WorkTime::Unknown)
        );
    }
    assert_eq!(
        stands("running", times(none.clone(), none)).1,
        WorkTime::Unknown
    );
    let less_the_pause = with(
        times(json!(1_000), json!(61_000)),
        json!({"pausedTotalMs": 10_000}),
    );
    assert_eq!(
        stands("failed", less_the_pause).1,
        WorkTime::Took {
            time: 50_000,
            began: 1_000,
            ended: 61_000
        }
    );
}

#[test]
fn a_paused_step_counts_from_its_pause_and_says_why() {
    let paused = json!({"startedAtMs": 1_000, "pausedAtMs": 9_000, "pausedTotalMs": 700, "pausedReason": " Wait for me ",
        "detail": "2 runs"});
    let card = card(with(step("a", "paused", &[]), paused));
    assert_eq!(
        (card.state, card.time),
        (State::Paused, WorkTime::InState(9_000))
    );
    assert_eq!(
        card.paused_reason.expect("a reason").as_str(),
        "Wait for me"
    );
    assert_eq!(card.detail, None);
    assert_eq!(
        stands("paused", json!({"startedAtMs": 1_000})).1,
        WorkTime::Unknown
    );
}

/// As in the tests `WorkGraphReplacementTests` of the app for the iPhone: neither codes nor texts for programs are shown.
#[test]
fn an_attempt_that_was_replaced_says_why_without_the_computers_code() {
    let detail = |replaced: Value| {
        let more = json!({"detail": "retried: some internal code", "replaced": replaced});
        card(with(step("a", "failed", &[]), more)).detail
    };
    let deadline = "cancelled_at_deadline_while_generating";
    for (code, cause, why) in [
        ("interrupted_run", None, Why::RunnerRestarted),
        ("terminal_without_result", None, Why::NoResult),
        (
            "terminal_without_result",
            Some("future_cause"),
            Why::NoResult,
        ),
        (
            "terminal_without_result",
            Some(deadline),
            Why::HitItsTimeLimit,
        ),
        ("active_run", Some(deadline), Why::RanOutOfTime),
        ("missing_run", None, Why::NoRecord),
        ("unqueryable_run", None, Why::RunnerNotReached),
        ("future_reason", None, Why::Other),
    ] {
        let replaced = json!({"code": format!("cancel_grace_{code}_superseded"), "cause": cause});
        assert_eq!(detail(replaced), Some(Detail::Replaced(why)), "{code}");
    }
    assert_eq!(
        detail(json!({"code": 7})),
        Some(Detail::Replaced(Why::Other))
    );
    let words = detail(Value::Null);
    assert_eq!(
        words,
        Some(Detail::Words(
            "retried: some internal code".to_owned().into()
        ))
    );
}

#[test]
fn a_card_names_its_model_and_opens_its_chat() {
    let session = json!({"runner": "agent-runner", "harness": "opencode", "session": "ses_1"});
    let named =
        json!({"model": "anthropic/claude-opus-5-5", "variant": "high", "session": session});
    let named = card(with(step("a", "done", &[]), named));
    let model = named.model.expect("a model");
    assert_eq!(
        (model.short(), named.effort.as_deref()),
        ("Opus 5.5", Some("high"))
    );
    let opens = named.opens.expect("a chat");
    let opens = (&*opens.runner, &*opens.harness, &*opens.session);
    assert_eq!(opens, ("agent-runner", "opencode", "ses_1"));
    let plain = card(step("a", "done", &[]));
    assert_eq!((plain.model, plain.effort, plain.opens), (None, None, None));
    let half = json!({"session": {"runner": "agent-runner"}});
    assert_eq!(card(with(step("a", "done", &[]), half)).opens, None);
}

/// The app for the iPhone has the same test, `theRootSummaryCountsDoneStepsAndTheRunsTime`, but for the run that was cut off.
#[test]
fn the_line_about_the_whole_run_has_the_computers_word_for_it() {
    let times = |step: Value, began: i64, ended: Option<i64>| {
        with(step, json!({"startedAtMs": began, "endedAtMs": ended}))
    };
    let nodes = [
        times(step("a", "done", &[]), 1_000_000, Some(1_000_001)),
        times(step("b", "done", &[]), 1_000_002, Some(1_000_003)),
        times(step("c", "done", &[]), 1_000_002, Some(4_000_000)),
        times(step("d", "running", &[]), 1_000_005, None),
        step("e", "paused", &[]),
    ];
    let running = whole("running", &nodes);
    assert_eq!((running.done, running.paused, running.steps), (3, 1, 5));
    let since = WorkTime::Since {
        since: 1_000_000,
        paused_for: 0,
    };
    assert_eq!(running.time, since);
    for state in ["done", "failed", "cancelled"] {
        assert_eq!(
            whole(state, &nodes).time,
            WorkTime::Took {
                time: 3_000_000,
                began: 1_000_000,
                ended: 4_000_000
            },
            "{state}"
        );
    }
    for state in ["pending", "paused", "delivered", "skipped", "thinking"] {
        assert_eq!(whole(state, &nodes).time, WorkTime::Unknown, "{state}");
    }
    // Every step is done, and the computer doesn't say that the run is.
    assert_eq!(whole("running", &nodes[..3]).state, State::Running);
}

#[test]
fn a_run_that_was_cut_off_says_how_many_steps_there_are_and_not_when_it_was_over() {
    let ended = with(
        step("a", "done", &[]),
        json!({"startedAtMs": 1, "endedAtMs": 5}),
    );
    let cut = |state: &str, more: Value| {
        let graph = with(graph("v1", state, std::slice::from_ref(&ended)), more);
        Phone::shows(&graph).0.shown().whole.clone()
    };
    let all = cut("done", json!({"truncated": true, "total": 1_240}));
    assert_eq!(
        (all.is_cut, all.of_all, all.time),
        (true, Some(1_240), WorkTime::Unknown)
    );
    let running = cut("running", json!({"truncated": true}));
    assert_eq!((running.is_cut, running.of_all), (true, None));
    assert_ne!(running.time, WorkTime::Unknown);
    let whole = cut("done", json!({"truncated": false, "total": 1_240}));
    assert_eq!(
        (whole.is_cut, whole.of_all, whole.time),
        (
            false,
            None,
            WorkTime::Took {
                time: 4,
                began: 1,
                ended: 5
            }
        )
    );
}

/// The app for the iPhone has the same test, `unknownKindsStatesAndFieldsAreTolerated`.
#[test]
fn what_nobody_knows_yet_is_kept_or_ignored() {
    let node = with(
        step("a", "thinking", &[]),
        json!({"kind": "oracle", "colour": "blue", "weights": [1, 2]}),
    );
    let more = json!({"kind": "inquiry", "state": "future", "future": {"a": 1}});
    let (phone, _) = Phone::shows(&with(graph("v1", "", &[node]), more));
    let shown = phone.shown();
    assert_eq!(
        (&shown.kind, shown.whole.state),
        (&RunKind::Other("inquiry".into()), State::Unknown)
    );
    assert_eq!(
        shown.picture.cards[0].kind,
        StepKind::Other("oracle".into())
    );
    assert_eq!(shown.picture.cards[0].state, State::Unknown);
}

/// A picture without one of its steps, or without the line to it, would look finished.
#[test]
fn without_a_member_that_it_needs_an_answer_isnt_shown() {
    let good = graph("v1", "running", &[step("a", "done", &[])]);
    let mut broken: Vec<Value> = ["id", "kind", "title", "state", "version", "nodes"]
        .map(|name| with(good.clone(), json!({name: null})))
        .into();
    for name in ["id", "kind", "label", "state", "parents"] {
        broken.push(graph(
            "v1",
            "running",
            &[with(step("a", "done", &[]), json!({name: null}))],
        ));
        broken.push(graph(
            "v1",
            "running",
            &[with(step("a", "done", &[]), json!({name: 7}))],
        ));
    }
    broken.push(graph("v1", "running", &[json!("a")]));
    broken.push(json!([good]));
    for answer in broken {
        let (mut phone, call) = Phone::without_a_watch();
        assert_eq!(phone.is_answered(call, &answer), []);
        assert_eq!(
            (phone.stands(), phone.page().shown),
            (Stands::NotRefreshed, None),
            "{answer}"
        );
    }
    // Any other member costs only itself.
    let odd = json!({"startedAtMs": "soon", "group": 7, "detail": [], "model": {}, "session": "s", "pausedAtMs": "x"});
    let card = card(with(step("a", "done", &[]), odd));
    assert_eq!(
        (card.state, card.time, card.detail),
        (State::Done, WorkTime::Unknown, None)
    );
}

#[test]
fn of_two_steps_with_one_id_the_later_one_counts() {
    let nodes = [
        step("a", "running", &[]),
        step("b", "done", &[]),
        step("a", "done", &[]),
    ];
    let (phone, _) = Phone::shows(&graph("v1", "running", &nodes));
    let shown = phone.shown();
    let cards: Vec<_> = shown
        .picture
        .cards
        .iter()
        .map(|card| (&*card.id, card.state))
        .collect();
    assert_eq!(cards, [("b", State::Done), ("a", State::Done)]);
}
