//! One job for one recording.

use chat_outbox::{Outcome, Standing};
use phone_voice::{Event, Why};
use serde_json::{Value, json};

use crate::bench::{Bench, MINUTE, SECOND, engine, id, laptop, mila, studio, words};

const JOB: &str = "media.submit";

fn expired() -> Value {
    json!({ "class": "permanent", "routing_code": "unknown_decision" })
}

#[test]
fn it_is_written_down_before_it_is_asked_for() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    let asked = bench.call(JOB);
    // The app ends just now. Nobody knows whether the call has left.
    bench.ends_and_starts(MINUTE);
    bench.does(Event::Computer(studio(), Standing::Here));
    let again = bench.call(JOB);
    assert_eq!(asked.params, again.params);
    assert_eq!(bench.how_often("route.select"), 1);
}

#[test]
fn after_a_lost_answer_exactly_the_same_goes_out_again() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    let first = bench.loses(JOB);
    assert_eq!(first["client_job_id"], "phone-voice-r1");
    bench.waits(5 * SECOND);
    let second = bench.loses(JOB);
    assert_eq!(first, second);
    bench.waits(30 * SECOND);
    while bench.is_out(JOB) {
        assert_eq!(first, bench.loses(JOB));
        bench.waits(30 * SECOND);
    }
    bench.has_failed(Why::NotAnswering);
    bench.does(Event::Use(id("r1")));
    assert_eq!(first, bench.answers(JOB, json!({ "job_id": "j1" })));
    bench.is_done("Hello");
    assert_eq!(bench.words.len(), 1);
}

#[test]
fn a_job_without_an_answer_stays_at_its_computer_when_the_fonso_moves() {
    let mut bench = Bench::ready();
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    bench.loses(JOB);
    let (fonso, computer) = (mila(), laptop());
    bench.does(Event::Lives { fonso, computer });
    bench.waits(5 * SECOND);
    assert_eq!(bench.call(JOB).computer, studio());
}

#[test]
fn a_job_that_surely_never_arrived_goes_along_with_the_fonso() {
    let mut bench = Bench::ready();
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    bench.has_no_connection(JOB);
    let (fonso, computer) = (mila(), laptop());
    bench.does(Event::Lives { fonso, computer });
    assert_eq!(bench.call("context.for_agent").computer, laptop());
    bench.waits(5 * SECOND);
    assert!(!bench.is_out(JOB));
}

#[test]
fn a_decision_that_has_expired_is_made_anew_once_under_the_same_id() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    let first = bench.refuses(JOB, "routing_refused", expired());
    bench.answers("route.select", engine("d2", false));
    let second = bench.refuses(JOB, "routing_refused", expired());
    assert_eq!(first["client_job_id"], second["client_job_id"]);
    assert_eq!(first["decision_id"], "d1");
    assert_eq!(second["decision_id"], "d2");
    assert_eq!(first["input"], second["input"], "it isn't uploaded again");
    bench.has_failed(Why::Refused);
    assert_eq!(bench.failure().code.as_deref(), Some("unknown_decision"));
}

#[test]
fn the_id_stays_after_every_refusal() {
    for (code, class) in [
        ("spend_limit_reached", "transient"),
        ("engine_unavailable", "transient"),
        ("engine_unavailable", "permanent"),
        ("input_too_large", "permanent"),
        ("something_new", "permanent"),
    ] {
        let mut bench = Bench::ready();
        bench.says("r1", SECOND);
        bench.comes_to_the_job();
        let first = bench.refuses(JOB, code, json!({ "class": class }));
        bench.failure();
        bench.does(Event::Use(id("r1")));
        if class == "permanent" {
            bench.answers("route.select", engine("d2", false));
            let committed = json!({ "state": "committed", "received": 32_044 });
            bench.answers("media.upload_status", committed);
        }
        let second = bench.answers(JOB, json!({ "job_id": "j1" }));
        assert_eq!(first["client_job_id"], second["client_job_id"], "{code}");
        // What can be otherwise in a while is asked again as it was, for example after an approval.
        assert_eq!(first == second, class == "transient", "{code}");
    }
}

#[test]
fn another_id_comes_only_after_an_end_without_a_text() {
    let ends = [
        json!({ "status": "failed", "failure": { "code": "engine_failed", "class": "transient" } }),
        json!({ "status": "cancelled" }),
        json!({ "status": "done" }),
    ];
    for end in ends {
        let mut bench = Bench::ready();
        bench.says("r1", SECOND);
        bench.comes_to_run();
        bench.waits(SECOND);
        bench.answers("media.status", end);
        if bench.is_out("media.result") {
            bench.answers("media.result", json!({ "text": "", "no_speech": true }));
            bench.has_failed(Why::NothingSaid);
        }
        bench.failure();
        bench.does(Event::Use(id("r1")));
        bench.answers("route.select", engine("d2", false));
        let committed = json!({ "state": "committed", "received": 32_044 });
        bench.answers("media.upload_status", committed);
        let asked = bench.answers(JOB, json!({ "job_id": "j2" }));
        assert_eq!(asked["client_job_id"], "phone-voice-r1-2");
    }
}

#[test]
fn a_job_that_takes_long_is_the_same_one_after_try_again() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_run();
    while bench.is_working() {
        bench.waits(SECOND);
        if bench.is_out("media.status") {
            bench.answers("media.status", json!({ "status": "running" }));
        }
    }
    bench.has_failed(Why::TakesLong);
    let looks = bench.how_often("media.status");
    assert!((295..=301).contains(&looks), "once a second: {looks}");
    bench.does(Event::Use(id("r1")));
    bench.is_done("Hello");
    assert_eq!(bench.how_often(JOB), 1);
    assert_eq!(bench.words.len(), 1);
}

#[test]
fn a_lost_result_is_asked_for_again() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_run();
    bench.waits(SECOND);
    bench.answers("media.status", json!({ "status": "done" }));
    bench.loses("media.result");
    bench.waits(5 * SECOND);
    bench.refuses(
        "media.result",
        "job_not_done",
        json!({ "class": "transient" }),
    );
    bench.is_done("Hello");
    assert_eq!((bench.words.len(), bench.how_often(JOB)), (1, 1));
}

#[test]
fn a_job_that_the_computer_does_not_know_any_more_has_ended() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_run();
    bench.waits(SECOND);
    bench.refuses(
        "media.status",
        "unknown_job",
        json!({ "class": "permanent" }),
    );
    bench.has_failed(Why::Refused);
    bench.does(Event::Use(id("r1")));
    assert!(bench.is_out("route.select"));
}

#[test]
fn an_unpaired_computer_takes_its_job_along_only_when_the_person_says_so() {
    let mut bench = Bench::ready();
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    bench.loses(JOB);
    let (fonso, computer) = (mila(), laptop());
    bench.does(Event::Lives { fonso, computer });
    bench.does(Event::Computer(studio(), Standing::NotPaired));
    bench.has_failed(Why::NotPaired);
    bench.waits(MINUTE);
    assert!(!bench.is_out(JOB) && !bench.is_out("media.upload_begin"));

    bench.does(Event::Use(id("r1")));
    bench.answers("context.for_agent", words("v1", "remote_allowed", true));
    bench.comes_to_the_job();
    let call = bench.call(JOB);
    assert_eq!(call.computer, laptop());
    let asked: Value = serde_json::from_str(&call.params).unwrap();
    assert_eq!(asked["client_job_id"], "phone-voice-r1-2");
}

#[test]
fn an_answer_that_comes_after_the_failure_still_names_the_job() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    let call = bench.call(JOB);
    bench.does(Event::Computer(studio(), Standing::Away));
    bench.waits(30 * SECOND);
    bench.has_failed(Why::NotAnswering);
    let answer = Outcome::Answered(json!({ "job_id": "j1" }).to_string());
    bench.does(Event::Ended(call.number, answer));
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.does(Event::Use(id("r1")));
    bench.is_done("Hello");
    assert_eq!((bench.words.len(), bench.how_often(JOB)), (1, 1));
}
