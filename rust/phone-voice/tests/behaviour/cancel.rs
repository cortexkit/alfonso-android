//! "Cancel" at every point, and what is still sent for it.

use chat_outbox::{Outcome, Standing};
use phone_voice::{Event, Gone};
use serde_json::{Value, json};

use crate::bench::{Bench, MINUTE, SECOND, engine, id, studio};

fn cancels(bench: &mut Bench) {
    bench.does(Event::Discard(id("r1")));
    assert_eq!(bench.deleted, [(id("r1"), Gone::Discarded)]);
    assert_eq!(bench.strip(), None);
}

/// Answers every call as if nothing had happened, and says what has gone out since.
fn goes_on(bench: &mut Bench) -> Vec<&'static str> {
    let before = bench.said.len();
    for _ in 0..20 {
        while !bench.calls.is_empty() {
            let call = bench.calls.remove(0);
            let answer = match call.operation {
                "route.select" => engine("d1", false),
                "media.upload_begin" => json!({ "upload_id": "u1" }),
                "media.submit" => json!({ "job_id": "j1" }),
                "media.status" => json!({ "status": "done" }),
                "media.result" => json!({ "text": "Hello" }),
                _ => json!({ "received": 131_072 }),
            };
            bench.does(Event::Ended(
                call.number,
                Outcome::Answered(answer.to_string()),
            ));
        }
        bench.waits(5 * SECOND);
    }
    bench.said.split_off(before)
}

#[test]
fn nothing_goes_out_after_it_while_the_file_is_on_its_way() {
    let mut bench = Bench::ready();
    bench.says("r1", MINUTE);
    bench.answers("media.upload_begin", json!({ "upload_id": "u1" }));
    assert!(bench.is_out("media.upload_append") && bench.is_out("route.select"));
    cancels(&mut bench);
    assert!(goes_on(&mut bench).is_empty());
    assert!(bench.words.is_empty() && bench.recordings.is_empty());

    // The same when the answer that names the upload was still out.
    let mut bench = Bench::ready();
    bench.says("r1", MINUTE);
    cancels(&mut bench);
    assert!(goes_on(&mut bench).is_empty());
}

#[test]
fn a_running_job_is_ended_once() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_run();
    cancels(&mut bench);
    let asked = bench.answers("media.cancel", json!({}));
    assert_eq!(asked, json!({ "job_id": "j1" }));
    assert!(goes_on(&mut bench).is_empty());
    assert!(bench.words.is_empty() && bench.recordings.is_empty());
}

#[test]
fn an_answer_that_comes_later_still_says_which_job_to_end() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    cancels(&mut bench);
    assert_eq!(goes_on(&mut bench), ["media.cancel"]);
    assert!(bench.words.is_empty() && bench.recordings.is_empty());
}

#[test]
fn a_job_whose_answer_is_lost_is_not_asked_for_again_only_to_be_ended() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    cancels(&mut bench);
    bench.loses("media.submit");
    assert!(goes_on(&mut bench).is_empty());
    assert!(bench.recordings.is_empty());

    // The same when it was lost before.
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_the_job();
    bench.loses("media.submit");
    cancels(&mut bench);
    assert!(goes_on(&mut bench).is_empty());
}

#[test]
fn a_cancel_that_is_owed_outlives_the_app() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_run();
    bench.does(Event::Computer(studio(), Standing::Away));
    cancels(&mut bench);
    assert!(!bench.is_out("media.cancel"));
    bench.ends_and_starts(MINUTE);
    bench.does(Event::Computer(studio(), Standing::Here));
    let asked: Value = bench.has_no_connection("media.cancel");
    assert_eq!(asked, json!({ "job_id": "j1" }));
    bench.waits(5 * SECOND);
    bench.loses("media.cancel");
    assert!(bench.recordings.is_empty());
}

#[test]
fn a_tap_that_comes_after_the_words_leaves_them_alone() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_run();
    bench.is_done("Hello");
    bench.does(Event::Discard(id("r1")));
    assert!(bench.deleted.is_empty());
}
