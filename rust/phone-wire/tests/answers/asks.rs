use phone_wire::{SilenceMode, SilencePolicy, read_ask, read_asks};
use serde_json::{Value, json as value};

use super::{bytes, json, raw, sample};

fn listed() -> Value {
    json(sample!(
        "desktop-operator-v1/ask-list-pending-for-user.json"
    ))["reply"]
        .clone()
}

#[test]
fn a_recorded_list_gives_every_question_in_its_order() {
    let read = read_asks(&bytes(&listed())).unwrap();
    assert_eq!(read.unreadable, []);
    let ids: Vec<_> = read.rows.iter().map(|ask| ask.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "ask-desk-choice",
            "ask-desk-clarify",
            "ask-desk-dismiss",
            "ask-desk-typed"
        ]
    );
    let first = &read.rows[0];
    assert_eq!(first.question, "Deploy the release now?");
    assert_eq!(first.asked_at_ms, 1000);
    assert_eq!(first.asker_session_id.as_deref(), Some("ses_head"));
    assert_eq!(first.agent_id(), None, "this list names no Fonso");
    assert_eq!(first.blocking, Some(false));
    assert!(!first.kept_for_later);

    let other = json(sample!("fed-app-reads-v1/ask.list_pending_for_user.json"));
    let read = read_asks(&bytes(&other["reply"])).unwrap();
    assert_eq!((read.rows.len(), read.unreadable.len()), (4, 0));
    assert_eq!(read.rows[0].agent_id(), Some("<agent-id>"));
}

#[test]
fn a_workers_question_counts_for_the_fonso_it_works_for() {
    let sample = json(sample!("ask-head-agent-v1/records.json"));
    let read = read_asks(&bytes(&sample["list_pending_for_user"])).unwrap();
    let [worker, head] = &read.rows[..] else {
        panic!("two questions")
    };
    assert_eq!(worker.head_agent_id.as_deref(), Some("agent_head_vector"));
    assert_eq!(worker.asker_session_id.as_deref(), Some("ses_broca_child"));
    assert_eq!(head.head_agent_id, None);
    assert_eq!(head.agent_id(), Some("agent_head_vector"));

    let mut row = sample["list_pending_for_user"][0].clone();
    row["askerAgentID"] = value!("agent_worker");
    let worker = read_ask(&raw(&row)).unwrap();
    assert_eq!(worker.agent_id(), Some("agent_head_vector"));
}

#[test]
fn an_empty_list_is_a_list() {
    let supervised = json(sample!("ask-head-agent-v1/supervisor.json"));
    let read = read_asks(&bytes(&supervised["list_pending_for_user"])).unwrap();
    assert_eq!((read.rows.len(), read.unreadable.len()), (0, 0));
    for other in [
        "{}",
        r#"{"result":null}"#,
        r#"{"result":{"rows":[]}}"#,
        "7",
        "",
    ] {
        assert!(read_asks(other.as_bytes()).is_err(), "{other}");
    }
}

#[test]
fn a_question_says_what_silence_does() {
    let read = read_asks(&bytes(&listed())).unwrap();
    let waits = SilencePolicy {
        mode: SilenceMode::Block,
        wait_until_ms: None,
    };
    assert!(
        read.rows
            .iter()
            .all(|ask| ask.silence.as_ref() == Some(&waits))
    );

    let form = json(sample!("ask-form-v1.1/records.json"));
    let read = read_asks(&bytes(&form["list_pending_for_user"])).unwrap();
    let ask = &read.rows[0];
    assert_eq!(ask.question, "Plan the release");
    assert_eq!(
        ask.silence,
        Some(SilencePolicy {
            mode: SilenceMode::VetoWindow,
            wait_until_ms: Some(601_000),
        })
    );
}

#[test]
fn a_kept_question_is_marked() {
    let kept = json(sample!("ask-keep-for-later-v1/pending-kept.json"));
    let read = read_asks(&bytes(&kept["reply"])).unwrap();
    assert!(read.rows[0].kept_for_later);
    assert_eq!(
        read.rows[0].silence, None,
        "this one says nothing about silence"
    );

    // The recording has a word in place of the moment. Without a readable one it's kept all the same.
    assert_eq!(read.rows[0].kept_since_ms, None);
    let mut dated = kept["reply"]["result"][0].clone();
    dated["kept_for_later"]["at_ms"] = value!(1_800_000_000_000_i64);
    let dated = read_ask(&raw(&dated)).unwrap();
    assert!(dated.kept_for_later);
    assert_eq!(dated.kept_since_ms, Some(1_800_000_000_000));

    // A mark that is no mark must not hide a question.
    let mut row = kept["reply"]["result"][0].clone();
    for mark in [Value::Null, value!("yes"), value!(true)] {
        row["kept_for_later"] = mark;
        assert!(!read_ask(&raw(&row)).unwrap().kept_for_later);
    }
}

#[test]
fn only_a_missing_revision_is_the_first() {
    let mut row = listed()["result"][0].clone();
    assert!(row.get("revision").is_none());
    assert_eq!(read_ask(&raw(&row)).unwrap().revision, 1);
    for broken in [Value::Null, value!(0), value!(-1), value!("1")] {
        row["revision"] = broken;
        let unreadable = read_ask(&raw(&row)).unwrap_err();
        assert_eq!(unreadable.id.as_deref(), Some("ask-desk-choice"));
    }
    row["revision"] = value!(19);
    assert_eq!(read_ask(&raw(&row)).unwrap().revision, 19);
    let form = json(sample!("ask-form-v1.1/records.json"));
    assert_eq!(
        read_ask(&raw(&form["two_round_open_get"]))
            .unwrap()
            .revision,
        2
    );
}

#[test]
fn a_row_keeps_its_bytes() {
    let row = r#"{ "requestID":"a",  "question":"\u0041?", "askedAt":1, "later":1.50 }"#;
    let read = read_asks(format!(r#"{{"result":[ {row} ]}}"#).as_bytes()).unwrap();
    assert_eq!(read.rows[0].question, "A?");
    assert_eq!(read.rows[0].raw.get(), row);
}

#[test]
fn a_broken_question_is_returned_beside_the_two_others() {
    let two = json(sample!("ask-head-agent-v1/records.json"))["list_pending_for_user"].clone();
    let mut broken = two[0].clone();
    broken["askedAt"] = value!("yesterday");
    broken["requestID"] = value!("ask-broken");
    let read = read_asks(&bytes(&value!([two[0], broken, two[1]]))).unwrap();
    assert_eq!(read.rows.len(), 2);
    let [unreadable] = &read.unreadable[..] else {
        panic!("one broken row")
    };
    assert_eq!(unreadable.id.as_deref(), Some("ask-broken"));
    assert_eq!(unreadable.agent_id.as_deref(), Some("agent_head_vector"));
    assert!(!unreadable.reason.contains("yesterday"));
    assert!(unreadable.raw.get().contains("yesterday"));
}

#[test]
fn a_broken_row_is_never_given_to_another_fonso() {
    let row = value!({
        "requestID": 7, "question": "?", "askedAt": 1,
        "headAgentId": ["agent_a"], "askerAgentID": "agent_b",
    });
    let unreadable = read_ask(&raw(&row)).unwrap_err();
    assert_eq!((unreadable.id, unreadable.agent_id), (None, None));
}

#[test]
fn an_unknown_word_for_silence_is_kept() {
    let mut row = listed()["result"][0].clone();
    row["silencePolicy"] = value!({"mode": "ask_again", "waitUntil": 5});
    let silence = read_ask(&raw(&row)).unwrap().silence.unwrap();
    assert_eq!(silence.mode, SilenceMode::Other("ask_again".into()));
    assert_eq!(silence.wait_until_ms, Some(5));
}

#[test]
fn a_question_says_how_easily_it_can_be_undone() {
    let mut row = listed()["result"][0].clone();
    row["reversibility"] = value!(0.25);
    row["materialDamage"] = value!(true);
    let read = read_ask(&raw(&row)).unwrap();
    assert_eq!(
        (read.reversibility, read.material_damage),
        (Some(0.25), Some(true))
    );
    row["materialDamage"] = Value::Null;
    row["reversibility"] = value!(1);
    let read = read_ask(&raw(&row)).unwrap();
    assert_eq!(
        (read.reversibility, read.material_damage),
        (Some(1.0), None)
    );
    row["reversibility"] = value!("hard");
    assert!(
        read_ask(&raw(&row)).is_err(),
        "without its warning it would look harmless"
    );
}
