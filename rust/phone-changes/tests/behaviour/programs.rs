//! The plan, the harness and the sleep of a Fonso: what goes out, and what a look after a lost answer means.

use phone_changes::{
    ApplyPlan, ClearDnd, Done, EarlierMove, End, Event, Model, Refused, SetDnd, StartMove,
    StopMove, Tap, When, Whom, Why,
};
use serde_json::{Value, json};

use crate::support::{LOOKED, LOST, MAYBE, MINUTE, Phone, answer, ran, refused};

fn apply(when: When) -> Tap {
    Tap::ApplyPlan(ApplyPlan {
        fonso: "agent_1".into(),
        generation: 7,
        when,
    })
}

fn start(before: Option<(&str, bool)>) -> Tap {
    Tap::StartMove(StartMove {
        fonso: "agent_1".into(),
        harness: "pi".into(),
        model: Model {
            provider: "anthropic".into(),
            model: "claude".into(),
            variant: Some("high".into()),
        },
        notice_shown: false,
        before: before.map(|(switch, is_stuck)| EarlierMove {
            switch: switch.into(),
            is_stuck,
        }),
    })
}

fn stop() -> Tap {
    Tap::StopMove(StopMove {
        fonso: "agent_1".into(),
        switch: "s1".into(),
    })
}

fn asleep(until: Option<i64>) -> Tap {
    let whom = Whom::Asleep("agent_1".into());
    Tap::SetDnd(SetDnd { whom, until })
}

fn awake() -> Tap {
    let whom = Whom::Asleep("agent_1".into());
    Tap::ClearDnd(ClearDnd { whom })
}

/// The answer to a tap was lost, and this is what the look finds. `None` if it goes out once more.
fn seen(tap: Tap, found: &Value) -> Option<End> {
    let mut phone = Phone::connected();
    phone.tap(tap);
    let (change, first, _) = phone.sent();
    phone.ends(change, LOST);
    let (look, ..) = phone.looks();
    phone.event(Event::Looked(look, Some(answer(&found.to_string()))));
    let end = phone.reply();
    if end.is_none() {
        assert_eq!(phone.sent().1, first);
    }
    end
}

fn requested(tap: Tap) -> Value {
    let mut phone = Phone::connected();
    phone.tap(tap);
    let (_, call, _) = phone.sent();
    json!([
        call.operation,
        serde_json::from_str::<Value>(&call.params).expect("it's JSON")
    ])
}

fn is_done(end: &Option<End>) -> bool {
    *end == Some(End::Done(Done::Plain))
}

fn moves(switch: &str) -> Option<End> {
    let switch = switch.into();
    Some(End::Done(Done::Moves { switch }))
}

#[test]
fn a_plan_is_named_by_the_number_that_was_on_the_screen() {
    let call = |when| json!(["runner_head.flush", {"agent_id": "agent_1", "when": when, "pending_generation": 7}]);
    assert_eq!(requested(apply(When::Now)), call("now"));
    assert_eq!(requested(apply(When::NextReduction)), call("next_view"));
}

#[test]
fn another_plan_has_taken_its_place_and_nothing_goes_again() {
    let mut phone = Phone::connected();
    phone.tap(apply(When::Now));
    let (change, ..) = phone.sent();
    phone.ends(change, refused("pending_changed"));
    let end = End::Refused(Refused::with_code("pending_changed"));
    assert_eq!(phone.replied(), end);
    assert_eq!(phone.wait(MINUTE), []);
}

#[test]
fn an_answer_about_another_fonso_or_with_a_new_word_is_a_doubt() {
    for body in [
        r#"{"agent_id":"agent_2","outcome":"accepted"}"#,
        r#"{"agent_id":"agent_1","outcome":"a new word"}"#,
        r#"{"agent_id":"agent_1"}"#,
    ] {
        let mut phone = Phone::connected();
        phone.tap(apply(When::Now));
        let (change, ..) = phone.sent();
        phone.ends(change, ran(body));
        phone.looks();
    }
}

#[test]
fn what_a_look_at_the_plan_means() {
    let waits = |generation: u64, mode: &str| json!({"agent_id": "agent_1", "pending": true, "generation": generation, "apply_mode": mode});
    let nothing = |applied: Value| json!({"agent_id": "agent_1", "pending": false, "applied_generation": applied});
    let now = |found: &Value| seen(apply(When::Now), found);
    let later = |found: &Value| seen(apply(When::NextReduction), found);

    // Taken over: that number or a later one.
    assert!(is_done(&now(&nothing(json!(7)))));
    assert!(is_done(&later(&nothing(json!(8)))));
    // Nothing waits, and nobody says what has become of it.
    assert_eq!(now(&nothing(json!(6))), Some(LOOKED));
    assert_eq!(now(&nothing(Value::Null)), Some(LOOKED));
    assert_eq!(now(&nothing(json!("what"))), Some(LOOKED));

    // It waits as it was asked for. The computer may have given it another number.
    assert!(is_done(&now(&waits(7, "now"))));
    assert!(is_done(&now(&waits(8, "now"))));
    assert!(is_done(&later(&waits(7, "next_view"))));
    assert!(is_done(&later(&waits(7, "next_run"))));
    // It waits as before, and never goes a second time by itself.
    assert_eq!(now(&waits(7, "free_points")), Some(LOOKED));
    assert_eq!(now(&waits(7, "next_view")), Some(LOOKED));
    assert_eq!(later(&waits(8, "free_points")), Some(LOOKED));
    assert_eq!(later(&waits(7, "now")), Some(LOOKED));
}

#[test]
fn a_look_that_shows_an_older_plan_or_another_fonso_says_nothing() {
    for found in [
        json!({"agent_id": "agent_1", "pending": true, "generation": 6, "apply_mode": "now"}),
        json!({"agent_id": "agent_1", "pending": true, "apply_mode": "now"}),
        json!({"agent_id": "agent_2", "pending": false, "applied_generation": 9}),
        json!([]),
    ] {
        let mut phone = Phone::connected();
        phone.tap(apply(When::Now));
        let (change, ..) = phone.sent();
        phone.ends(change, LOST);
        while phone.reply().is_none() {
            let (look, ..) = phone.looks();
            phone.event(Event::Looked(look, Some(answer(&found.to_string()))));
            if phone.reply().is_none() {
                let wake = phone.changes.wake_at().expect("it waits for something");
                phone.wait(wake - phone.now);
            }
        }
        assert_eq!(phone.replied(), MAYBE, "{found}");
    }
}

#[test]
fn a_move_says_only_what_the_page_has_said() {
    let call = |more: Value| {
        let mut params = json!({"agentId": "agent_1", "harness": "pi",
            "model": {"provider": "anthropic", "model": "claude", "variant": "high"}});
        for (name, value) in more.as_object().expect("an object") {
            params[name] = value.clone();
        }
        json!(["agent.switch_harness", params])
    };
    assert_eq!(requested(start(Some(("s0", false)))), call(json!({})));
    let Tap::StartMove(mut tap) = start(None) else {
        unreachable!("it was just made");
    };
    tap.notice_shown = true;
    assert_eq!(
        requested(Tap::StartMove(tap)),
        call(json!({"noticeShown": true}))
    );
    let expected = json!(["agent.switch_harness_cancel", {"switchId": "s1"}]);
    assert_eq!(requested(stop()), expected);
}

fn record(switch: &str, state: &str, more: Value) -> Value {
    let mut record = json!({"switchId": switch, "agentId": "agent_1", "state": state, "cancellable": false,
        "to": {"harness": "pi", "model": {"provider": "anthropic", "model": "claude"}}});
    for (name, value) in more.as_object().expect("an object") {
        record[name] = value.clone();
    }
    json!({ "switch": record })
}

#[test]
fn what_a_look_after_a_start_means() {
    let none = json!({});
    // It has begun, and may even be over already.
    for state in ["running", "stuck", "done", "aborted", "a new word"] {
        let found = record("s1", state, none.clone());
        assert_eq!(seen(start(None), &found), moves("s1"), "{state}");
        assert_eq!(seen(start(Some(("s0", false))), &found), moves("s1"));
        // This one was there before.
        assert_eq!(seen(start(Some(("s1", false))), &found), Some(LOOKED));
    }
    // The computer can say the other word of the same program.
    let Tap::StartMove(mut to_opencode) = start(None) else {
        unreachable!("it's a start");
    };
    to_opencode.harness = "opencode".into();
    let model = json!({"provider": "anthropic", "model": "claude"});
    let there = json!({"to": {"harness": "opencode2", "model": model}});
    let found = record("s1", "running", there);
    assert_eq!(seen(Tap::StartMove(to_opencode), &found), moves("s1"));
    // "Try again": the same move goes on under its id, or a new one begins.
    let again = || start(Some(("s1", true)));
    let stuck = record("s1", "stuck", none.clone());
    assert_eq!(seen(again(), &stuck), Some(LOOKED));
    let running = record("s1", "running", none.clone());
    assert_eq!(seen(again(), &running), moves("s1"));
    let new = record("s2", "running", none);
    assert_eq!(seen(again(), &new), moves("s2"));
    // Nothing has begun yet, or something else has. The first request can still arrive, so there's never a second.
    assert_eq!(seen(start(None), &json!({"switch": null})), Some(LOOKED));
    let to =
        json!({"to": {"harness": "broca", "model": {"provider": "anthropic", "model": "claude"}}});
    assert_eq!(
        seen(start(None), &record("s2", "running", to)),
        Some(LOOKED)
    );
}

#[test]
fn what_a_look_after_a_stop_means() {
    let too_late = Some(End::Refused(Refused::with_code("switch_not_cancellable")));
    let can = json!({"cancellable": true});
    let on_its_way = json!({"stopped": {"code": "cancelled"}});
    assert!(is_done(&seen(stop(), &record("s1", "aborted", json!({})))));
    assert!(is_done(&seen(stop(), &record("s1", "running", on_its_way))));
    assert_eq!(seen(stop(), &record("s1", "done", json!({}))), too_late);
    assert_eq!(seen(stop(), &record("s1", "running", json!({}))), too_late);
    assert_eq!(
        seen(stop(), &record("s1", "running", can)),
        None,
        "once more"
    );
    // There's another one by now, or the computer has forgotten it.
    assert_eq!(
        seen(stop(), &record("s2", "running", json!({}))),
        Some(LOOKED)
    );
    assert_eq!(seen(stop(), &json!({"switch": null})), Some(LOOKED));
}

#[test]
fn a_fonso_that_moves_to_another_computer_starts_and_applies_nothing() {
    for tap in [apply(When::Now), start(None), stop()] {
        for (code, why) in [
            ("agent_moving", Why::Moving),
            ("agent_unknown", Why::Code("agent_unknown".into())),
            (
                "agent_move_released",
                Why::Code("agent_move_released".into()),
            ),
        ] {
            let mut phone = Phone::connected();
            phone.tap(tap.clone());
            let (change, ..) = phone.sent();
            phone.ends(change, refused(code));
            assert_eq!(phone.replied(), End::Refused(why.into()), "{tap:?}");
            assert_eq!(phone.wait(MINUTE), []);
        }
    }
}

#[test]
fn sleep_is_do_not_disturb_with_another_scope() {
    let scope = json!({"kind": "agent_move", "agent_id": "agent_1"});
    let call = |operation: &str, params: Value| json!([operation, params]);
    let timed = json!({"scope": scope, "until_ms": 9});
    assert_eq!(requested(asleep(Some(9))), call("dnd.set", timed));
    assert_eq!(
        requested(asleep(None)),
        call("dnd.set", json!({"scope": scope}))
    );
    assert_eq!(
        requested(awake()),
        call("dnd.clear", json!({"scope": scope}))
    );
}

#[test]
fn what_the_list_says_after_a_doubt_about_sleep() {
    let list = |layers: Value| json!({"agents": [{"agentId": "agent_1", "activity": "idle", "dnd_layers": layers}]});
    let held = |claims: Value| list(json!([{"layer": "move_hold", "held_by": claims}]));
    let person = held(json!([{"claim": "person"}]));
    let timed = held(json!([{"claim": "restart"}, {"claim": "person", "until_ms": 9}]));
    let restart = held(json!([{"claim": "restart", "until_ms": 9}]));
    let moves = held(json!([{"claim": "move"}]));
    let quiet = list(json!([{"layer": "user_agent"}]));

    assert!(is_done(&seen(asleep(None), &person)));
    assert!(is_done(&seen(asleep(Some(9)), &timed)));
    for found in [&timed, &restart, &moves, &quiet] {
        assert_eq!(seen(asleep(None), found), None, "once more: {found}");
    }
    // Waking it ends what the computer has set for a restart, too, but never a move.
    for found in [&moves, &quiet, &list(json!([]))] {
        assert!(is_done(&seen(awake(), found)), "{found}");
    }
    for found in [&person, &timed, &restart] {
        assert_eq!(seen(awake(), found), None, "once more: {found}");
    }
}
