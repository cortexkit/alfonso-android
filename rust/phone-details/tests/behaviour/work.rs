//! What one piece of work says about itself.

use std::slice::from_ref;

use phone_details::{
    Doing, How, ModelName, Score, Tab, Transcript, WholeRequest, WorkKind, WorkTime,
};

use crate::support::*;

/// How a work stands that is in neither of the two lists on top.
fn below(one: Value) -> Doing {
    let id = one["id"].as_str().expect("an id").to_owned();
    Phone::with(&newest(&[one], None, &[], &[])).doing(&id)
}

fn on_top(one: Value) -> (Doing, WorkTime) {
    let phone = Phone::with(&newest(from_ref(&one), None, from_ref(&one), &[]));
    let row = phone.details.work().running[0].clone();
    (row.doing, row.time)
}

/// The state of a row is as old as the page it came with.
#[test]
fn what_runs_is_said_by_the_list_of_running_work_and_never_by_a_row() {
    let (new, old) = (done("new", 900), runs("old", 100));
    let mut phone = Phone::with(&newest(&[new], Some("c"), &[], &[]));
    phone.reads_older(Tab::Work, &later(&[old], None));
    let page = phone.details.work();
    assert_eq!((page.running.len(), page.runs), (0, Some(0)));
    assert_eq!(phone.doing("old"), Doing::Unknown);
    assert_eq!(phone.row("old").time, WorkTime::Unknown);
}

#[test]
fn a_consult_runs_when_the_list_has_it_whatever_its_own_word_is() {
    let consult = with(
        runs("1", 5),
        json!({"kind": "consult", "status": "classify", "runState": null}),
    );
    assert_eq!(on_top(consult.clone()).0, Doing::Running);
    assert_eq!(below(consult), Doing::Other("classify".into()));
}

#[test]
fn what_waits_or_is_paused_never_looks_as_if_it_ran() {
    let state = |state: Value| on_top(with(runs("1", 5), json!({"runState": state})));
    let since = WorkTime::InState(9);
    assert_eq!(
        state(json!({"state": "waiting", "waitingOn": "answer", "sinceMs": 9})),
        (Doing::WaitsForAnswer, since)
    );
    assert_eq!(
        state(json!({"state": "waiting", "waitingOn": "research", "sinceMs": 9})),
        (Doing::WaitsForResearch, since)
    );
    for on in [json!({}), json!({"waitingOn": "something new"})] {
        let waits = with(json!({"state": "waiting", "sinceMs": 9}), on);
        assert_eq!(state(waits), (Doing::Waiting, since));
    }
    let paused = Doing::Paused { reason: None };
    assert_eq!(
        state(json!({"state": "paused", "sinceMs": 9})),
        (paused, since)
    );
    let hibernates = json!({"state": "hibernates", "sinceMs": 9});
    assert_eq!(
        state(hibernates),
        (Doing::Other("hibernates".into()), WorkTime::Unknown)
    );
    for odd in [json!(7), json!({}), json!({"state": 7}), json!("running")] {
        assert_eq!(state(odd), (Doing::Unknown, WorkTime::Unknown));
    }
    // Only a computer that says nothing at all about it leaves it at the list.
    let silent = with(runs("1", 5), json!({"runState": null}));
    assert_eq!(on_top(silent).0, Doing::Running);
}

#[test]
fn a_spent_limit_says_when_it_begins_anew_and_not_the_text_for_programs() {
    let limit = json!({"limit": {"resets_at_ms": 77}});
    let run = json!({"state": "paused", "waitingOn": "spend_limit", "sinceMs": 9});
    let one = with(
        runs("1", 5),
        json!({"runState": run, "spendLimit": limit, "pausedReason": "paused at a limit"}),
    );
    let resets_at = Some(77);
    assert_eq!(on_top(one.clone()).0, Doing::WaitsForMoney { resets_at });
    let unsaid = with(one, json!({"spendLimit": null}));
    assert_eq!(on_top(unsaid).0, Doing::WaitsForMoney { resets_at: None });
}

#[test]
fn paused_work_has_its_own_list_its_reason_and_the_time_since_then() {
    let more = json!({"status": "paused", "pausedAtMs": 50, "pausedReason": " Wait for the fix ", "pausedTotalMs": 12345});
    let one = with(runs("1", 5), more);
    // A computer that names it twice means the pause.
    let phone = Phone::with(&newest(
        from_ref(&one),
        None,
        from_ref(&one),
        from_ref(&one),
    ));
    assert_eq!(phone.ids(), ["", "1", ""]);
    let row = phone.row("1");
    let reason = Some("Wait for the fix".to_owned().into());
    assert_eq!(
        row.doing,
        Doing::Paused {
            reason: reason.clone()
        }
    );
    assert_eq!(row.time, WorkTime::InState(50));
    // Not in the list, and it still doesn't run.
    let unlisted = with(one, json!({"runState": null}));
    assert_eq!(below(unlisted), Doing::Paused { reason });
}

#[test]
fn a_word_that_nobody_knows_is_never_an_end() {
    let open = |word: Value| {
        below(with(
            done("1", 5),
            json!({"status": word, "endedAtMs": null}),
        ))
    };
    for (word, how) in [
        ("done", How::Done),
        ("answered", How::Done),
        ("failed", How::Failed),
        ("cancelled", How::Stopped),
        ("superseded", How::Other("superseded".into())),
    ] {
        assert_eq!(open(word.into()), Doing::Ended(how));
    }
    for word in ["pending", "open", "awaiting_owner", "parked"] {
        assert_eq!(open(word.into()), Doing::Waiting);
    }
    assert_eq!(open("dreams".into()), Doing::Other("dreams".into()));
    assert_eq!(open(7.into()), Doing::Unknown);

    // With an end, it has ended, and only how is unknown.
    let ended = |word: Value| below(with(done("1", 5), json!({"status": word})));
    assert_eq!(
        ended("dreams".into()),
        Doing::Ended(How::Other("dreams".into()))
    );
    // One of the two is wrong.
    for word in [
        json!("running"),
        json!("paused"),
        json!("pending"),
        json!(7),
    ] {
        let doing = ended(word);
        assert!(
            !matches!(doing, Doing::Ended(_) | Doing::Running),
            "{doing:?}"
        );
    }
    let run = json!({"state": "waiting", "waitingOn": "answer"});
    let done_and_waits = with(done("1", 5), json!({"endedAtMs": null, "runState": run}));
    assert_eq!(below(done_and_waits), Doing::WaitsForAnswer);
}

#[test]
fn time_that_was_paused_doesnt_count_and_without_a_beginning_there_is_none() {
    let time = |more: Value| {
        Phone::with(&newest(&[with(done("1", 100), more)], None, &[], &[]))
            .row("1")
            .time
    };
    let took = |time| WorkTime::Took {
        time,
        began: 100,
        ended: 100 + MINUTE,
    };
    assert_eq!(time(json!({})), took(MINUTE));
    assert_eq!(time(json!({"pausedTotalMs": 1_000})), took(MINUTE - 1_000));
    assert_eq!(time(json!({"startedAtMs": null})), WorkTime::Unknown);
    assert_eq!(time(json!({"endedAtMs": null})), WorkTime::Unknown);
    // Neither can be: an end before the beginning, and a pause that was longer than the work.
    assert_eq!(time(json!({"endedAtMs": 99})), WorkTime::Unknown);
    assert_eq!(
        time(json!({"pausedTotalMs": 2 * MINUTE})),
        WorkTime::Unknown
    );

    let since = |paused_for| WorkTime::Since {
        since: 5,
        paused_for,
    };
    assert_eq!(on_top(runs("1", 5)).1, since(0));
    assert_eq!(
        on_top(with(runs("1", 5), json!({"pausedTotalMs": 40}))).1,
        since(40)
    );
    assert_eq!(
        on_top(with(runs("1", 5), json!({"startedAtMs": null}))).1,
        WorkTime::Unknown
    );
}

#[test]
fn finished_work_keeps_both_recorded_moments() {
    let file = include_str!("../../fixtures/agent-details-v1/timeline-first.json");
    let answer: Value = serde_json::from_str(file).expect("recorded history");
    let row = Phone::with(&answer["reply"]).row("sk_research");
    assert_eq!(
        row.time,
        WorkTime::Took {
            time: 100,
            began: 250,
            ended: 350,
        }
    );
}

#[test]
fn a_model_is_said_in_words_and_its_effort_beside_it() {
    let row = |id: &str| {
        Phone::with(&newest(
            &[with(done("1", 5), json!({"model": id}))],
            None,
            &[],
            &[],
        ))
        .row("1")
    };
    for (id, provider, name, short) in [
        (
            "anthropic/claude-opus-5-5",
            Some("Anthropic"),
            "Claude Opus 5.5",
            "Opus 5.5",
        ),
        (
            "openai/gpt-6.1-sol",
            Some("OpenAI"),
            "GPT-6.1 Sol",
            "GPT-6.1 Sol",
        ),
        (
            "fixture/accounts/fireworks/models/deepseek-v3",
            Some("Fixture"),
            "Deepseek V3",
            "Deepseek V3",
        ),
        ("opus", None, "Opus", "Opus"),
        ("-/-", Some("-"), "-/-", "-/-"),
    ] {
        let model = row(id).model.expect("a model");
        assert_eq!(model.short(), short);
        assert_eq!(
            model,
            ModelName {
                provider: provider.map(Into::into),
                name: name.into()
            }
        );
    }
    // Whatever stands in the id, the effort is only what the computer calls so.
    let one = |more| {
        Phone::with(&newest(&[with(done("1", 5), more)], None, &[], &[]))
            .details
            .card(&mason("1"))
            .expect("a card")
    };
    assert_eq!(one(json!({"model": "a/b/high"})).effort, None);
    assert_eq!(
        one(json!({"model": "a/b", "variant": "high"}))
            .effort
            .as_deref(),
        Some("high")
    );
}

#[test]
fn a_score_keeps_its_half_and_an_odd_one_is_none() {
    let score = |score: Value| {
        Phone::with(&newest(
            &[with(done("1", 5), json!({"score": score}))],
            None,
            &[],
            &[],
        ))
        .row("1")
        .score
    };
    assert_eq!(score(json!(4.5)), Some(Score { tenths: 45 }));
    assert_eq!(score(json!(92)), Some(Score { tenths: 920 }));
    for odd in [json!(-1), json!("5"), json!(1e300)] {
        assert_eq!(score(odd), None);
    }
}

#[test]
fn worker_controls_address_only_the_last_execution_of_open_work() {
    let runs = json!({"executions": [
        {"executionId": "bg_first"}, {"executionId": "bg_last"},
        {"session": "no-execution-id"}
    ], "parent": {"kind": "spec_campaign", "id": "campaign"}});
    let open = with(done("1", 5), json!({"status": "paused", "endedAtMs": null}));
    let key = key(WorkKind::Mason, "1");
    let card = |one| {
        Phone::with(&newest(&[with(one, runs.clone())], None, &[], &[]))
            .details
            .card(&key)
            .expect("a card")
    };
    let open_card = card(open.clone());
    assert_eq!(open_card.execution.as_deref(), Some("bg_last"));
    assert!(open_card.campaign_step);
    assert_eq!(
        card(with(open, json!({"status": "cancelled"}))).execution,
        None
    );
    assert_eq!(card(done("1", 5)).execution, None);
}

#[test]
fn a_transcript_is_offered_only_where_the_computer_promises_one() {
    let session = |id: &str| json!({"runner": "broca", "harness": "h", "session": id});
    let card = |one: Value| {
        let key = key(
            if one["kind"] == "sidekick" {
                WorkKind::Sidekick
            } else {
                WorkKind::Mason
            },
            "1",
        );
        Phone::with(&newest(&[one], None, &[], &[]))
            .details
            .card(&key)
            .expect("a card")
    };
    let opened = |id: &str| {
        Some(Transcript {
            runner: "broca".into(),
            harness: "h".into(),
            session: id.into(),
        })
    };
    let both = json!([session("a"), with(session("b"), json!({"released": false}))]);

    // Its own session, and an earlier one that may be gone.
    let registered = card(with(
        done("1", 5),
        json!({"session": session("b"), "executions": both}),
    ));
    assert!(registered.row.can_open);
    assert_eq!(registered.row.transcript, opened("b"));
    assert_eq!(registered.transcript, opened("b"));
    let ways: Vec<_> = registered
        .sessions
        .into_iter()
        .map(|one| one.transcript)
        .collect();
    assert_eq!(ways, [None, opened("b")]);

    let unregistered = card(with(done("1", 5), json!({"executions": both})));
    assert!(!unregistered.row.can_open);
    assert_eq!(
        (unregistered.sessions.len(), unregistered.transcript),
        (2, None)
    );

    // The sessions of a Sidekick say it themselves.
    let several = json!([
        with(session("a"), json!({"label": "Map it"})),
        with(session("b"), json!({"session": null})),
        with(session("c"), json!({"released": true}))
    ]);
    let sidekick = card(with(
        done("1", 5),
        json!({"kind": "sidekick", "executions": several}),
    ));
    assert!(sidekick.row.can_open);
    assert_eq!(sidekick.row.transcript, None);
    let ways: Vec<_> = sidekick
        .sessions
        .iter()
        .map(|one| one.transcript.clone())
        .collect();
    assert_eq!(ways, [opened("a"), None, None]);
    assert_eq!(sidekick.sessions[0].name, Some("Map it".to_owned().into()));

    let gone = json!({"session": session("b"), "executions": [with(session("b"), json!({"released": true}))]});
    let gone = card(with(done("1", 5), gone));
    assert!(!gone.row.can_open);
    assert_eq!(gone.row.transcript, None);
    assert_eq!(gone.transcript, None);
}

#[test]
fn a_card_has_the_whole_request_unless_it_only_says_the_title_again() {
    let request = |more: Value| {
        let phone = Phone::with(&newest(&[with(done("1", 5), more)], None, &[], &[]));
        phone.details.card(&mason("1")).expect("a card").request
    };
    assert_eq!(
        request(json!({"prompt": " Do it.\nNow. "})),
        WholeRequest::Words("Do it.\nNow.".to_owned().into())
    );
    assert_eq!(request(json!({"prompt": "about 1"})), WholeRequest::Nothing);
    // The first answer was asked for without the texts, so nobody knows whether there is one.
    assert_eq!(request(json!({"prompt": null})), WholeRequest::NotRead);
}

#[test]
fn a_card_says_the_same_as_its_row_and_who_has_started_the_work() {
    let campaign = with(
        runs("c", 1),
        json!({"kind": "spec_campaign", "title": "Release"}),
    );
    let slice = started_by(runs("s", 5), &campaign);
    let both = [slice, campaign];
    let phone = Phone::with(&newest(&both, None, &both, &[]));
    let row = phone.row("s");
    assert_eq!((row.below, &row.of), (1, &None));
    let card = phone.details.card(&row.key).expect("a card");
    assert_eq!(card.row.of, Some("Release".to_owned().into()));
    assert_eq!((card.row.doing, card.row.time), (row.doing, row.time));
    assert_eq!(phone.details.card(&mason("nobody")), None);
}

#[test]
fn work_without_a_title_is_still_a_row() {
    let phone = Phone::with(&newest(
        &[with(done("1", 5), json!({"title": " "}))],
        None,
        &[],
        &[],
    ));
    assert_eq!(phone.row("1").title, None);
}
