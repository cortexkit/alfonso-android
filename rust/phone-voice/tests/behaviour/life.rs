//! The life of a recording, from the button on.

use phone_voice::{Event, Field, Gone, NotBegun, Stopped, Strip, Why};
use serde_json::json;

use crate::bench::{Bench, HOUR, MINUTE, SECOND, chat, engine, id};

#[test]
fn from_the_button_to_the_words() {
    let mut bench = Bench::ready();
    bench.says("r1", 3 * SECOND);
    assert_eq!(bench.stopped, [id("r1")]);
    assert_eq!(bench.strip(), Some(Strip::Working(id("r1"))));
    bench.comes_to_run();
    bench.is_done("  Please open the example project. ");
    let text = "Please open the example project.".to_owned();
    assert_eq!(bench.words, [(chat(), id("r1"), text)]);
    assert_eq!(bench.strip(), None);
    assert_eq!(
        bench.files.len(),
        1,
        "the file stays as long as the words weren't sent"
    );

    bench.does(Event::Sent(chat()));
    assert_eq!(bench.deleted, [(id("r1"), Gone::Sent)]);
    assert!(bench.recordings.is_empty());
}

#[test]
fn a_tap_that_takes_long_is_no_recording() {
    let mut bench = Bench::ready();
    bench.says("r1", 499);
    assert_eq!(bench.deleted, [(id("r1"), Gone::TooShort)]);
    assert_eq!((bench.strip(), bench.recordings.len()), (None, 0));
    assert!(bench.calls.is_empty());

    // The microphone needed so long to begin that nothing is in the file.
    bench.begins("r2");
    bench.waits(900);
    bench.does(Event::LetGo(id("r2")));
    assert_eq!(bench.deleted.last(), Some(&(id("r2"), Gone::TooShort)));
    assert_eq!(bench.strip(), None);
}

#[test]
fn a_finger_that_was_pulled_away_throws_it_away() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", 5 * SECOND);
    bench.does(Event::Discard(id("r1")));
    assert_eq!(bench.stopped, [id("r1")]);
    assert_eq!(bench.deleted, [(id("r1"), Gone::Discarded)]);
    assert!(bench.calls.is_empty());
}

#[test]
fn after_ten_minutes_the_recorder_says_how_it_has_ended() {
    for (end, is_text) in [
        (Event::LetGo(id("r1")), true),
        (Event::CutOff(id("r1")), false),
    ] {
        let mut bench = Bench::ready();
        bench.begins("r1");
        bench.speaks("r1", 10 * MINUTE);
        assert!(matches!(bench.strip(), Some(Strip::Recording { .. })));
        bench.does(end);
        assert_eq!(bench.stopped, [id("r1")]);
        assert_eq!(bench.is_working(), is_text);
        let strip = bench.strip();
        bench.speaks("r1", 2_000);
        assert_eq!(bench.stopped.len(), 1, "the clock says nothing more");
        let is_offered = |strip| matches!(strip, Some(Strip::Stopped { .. }));
        assert_eq!(is_offered(strip), !is_text);
    }
}

/// Nobody knows where the finger is, so its words don't become text unasked.
#[test]
fn when_only_the_clock_ends_it_the_recording_is_offered() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", 10 * MINUTE + 1_999);
    assert!(matches!(bench.strip(), Some(Strip::Recording { .. })));
    bench.speaks("r1", 1);
    assert_eq!(bench.stopped, [id("r1")]);
    let expected = Strip::Stopped {
        id: id("r1"),
        why: Stopped::CutOff,
    };
    assert_eq!(bench.strip(), Some(expected));
    // The recorder's word comes too late, and the person decides.
    bench.does(Event::LetGo(id("r1")));
    assert!(!bench.is_working());
    bench.does(Event::Use(id("r1")));
    assert!(bench.is_working());
}

#[test]
fn what_was_cut_off_stays_and_is_offered_and_nothing_goes_out_before_the_person_has_decided() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", 3 * MINUTE);
    bench.does(Event::CutOff(id("r1")));
    assert_eq!(bench.has_stopped(), Stopped::CutOff);
    bench.waits(HOUR);
    assert!(bench.calls.is_empty() && bench.deleted.is_empty());

    bench.does(Event::Use(id("r1")));
    assert!(bench.is_working() && bench.is_out("media.upload_begin"));
}

#[test]
fn a_new_recording_begins_with_nothing_of_the_one_before() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", 4 * SECOND);
    bench.does(Event::Discard(id("r1")));
    bench.begins("r2");
    let since = bench.now;
    let id = id("r2");
    assert_eq!(bench.strip(), Some(Strip::Recording { id, since }));
}

#[test]
fn only_the_events_for_it_end_a_recording() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", SECOND);
    let strip = bench.strip();
    // The page is drawn anew, a message is sent, words are deleted, and the connection comes and goes.
    bench.opens();
    bench.does(Event::Sent(chat()));
    let (field, recordings) = (chat(), Vec::new());
    bench.does(Event::Holds { field, recordings });
    bench.does(Event::Computer(
        crate::bench::studio(),
        chat_outbox::Standing::Away,
    ));
    assert_eq!(bench.strip(), strip);
    assert!(bench.stopped.is_empty());
}

#[test]
fn there_is_one_microphone_and_one_strip_for_each_field() {
    let mut bench = Bench::ready();
    bench.begins("r1");
    bench.speaks("r1", SECOND);
    let room = Field::new("room:7");
    bench.begins_in("r2", room.clone());
    assert_eq!(bench.not_begun, [NotBegun::Records(id("r1"))]);

    // While one is turned into text, another field can record.
    bench.does(Event::LetGo(id("r1")));
    bench.begins_in("r2", room.clone());
    assert!(matches!(
        bench.voice.strip(&room),
        Some(Strip::Recording { .. })
    ));
    bench.does(Event::Discard(id("r2")));

    // A new one never takes the place of what was said in the same field.
    bench.begins("r3");
    let stands = NotBegun::StripStands(id("r1"));
    assert_eq!(bench.not_begun.last(), Some(&stands));
    bench.refuses("route.select", "store_error", json!({}));
    bench.has_failed(Why::Refused);
    bench.begins("r3");
    assert_eq!(bench.not_begun.last(), Some(&stands));
    assert!(bench.files.contains_key(&id("r1")));
    bench.does(Event::Discard(id("r1")));
    bench.begins("r3");
    assert!(matches!(bench.strip(), Some(Strip::Recording { .. })));
}

#[test]
fn a_recording_beside_words_that_stand_in_the_field_already() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_run();
    bench.is_done("One");
    bench.says("r2", SECOND);
    bench.comes_to_run();
    bench.is_done("two");
    assert_eq!(bench.words.len(), 2);
    let (field, recordings) = (chat(), vec![id("r2")]);
    bench.does(Event::Holds { field, recordings });
    assert_eq!(bench.deleted, [(id("r1"), Gone::Deleted)]);
    bench.does(Event::Sent(chat()));
    assert_eq!(bench.deleted[1], (id("r2"), Gone::Sent));
}

#[test]
fn leaving_the_chat_changes_nothing_and_the_words_go_into_its_draft() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.comes_to_run();
    // Another chat is on the screen by now, and somebody speaks there.
    bench.does(Event::Opened {
        fonso: chat_outbox::FonsoId::new("ben"),
        computer: crate::bench::studio(),
    });
    bench.begins_in("r2", Field::new("fonso:ben"));
    assert!(bench.is_working());
    bench.is_done("Hello");
    assert_eq!(bench.words, [(chat(), id("r1"), "Hello".to_owned())]);
    assert_eq!(bench.how_often("media.cancel"), 0);
}

#[test]
fn a_recording_that_was_let_go_goes_on_by_itself_after_a_start() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.answers("route.select", engine("d1", false));
    bench.answers("media.upload_begin", json!({ "upload_id": "u1" }));
    bench.ends_and_starts(59 * MINUTE);
    assert!(bench.is_working());
    bench.does(Event::Computer(
        crate::bench::studio(),
        chat_outbox::Standing::Here,
    ));
    // It's the same upload.
    let asked = bench.answers(
        "media.upload_status",
        json!({ "state": "open", "received": 32_044 }),
    );
    assert_eq!(asked, json!({ "upload_id": "u1" }));
    bench.commits();
    bench.answers("route.select", engine("d2", false));
    bench.answers("media.submit", json!({ "job_id": "j1" }));
    bench.is_done("Hello");
    assert_eq!(bench.words.len(), 1);
    assert_eq!(bench.how_often("media.upload_begin"), 1);
}

#[test]
fn an_older_one_is_offered_and_so_is_one_that_was_still_being_recorded() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.ends_and_starts(HOUR);
    assert_eq!(bench.has_stopped(), Stopped::AppEnded);
    bench.does(Event::Discard(id("r1")));

    bench.begins("r2");
    bench.speaks("r2", 2 * SECOND);
    bench.ends_and_starts(SECOND);
    assert_eq!(bench.has_stopped(), Stopped::AppEnded);
    bench.does(Event::Discard(id("r2")));

    // Too little was in the file of this one.
    bench.begins("r3");
    bench.speaks("r3", 300);
    bench.ends_and_starts(SECOND);
    assert_eq!(bench.strip(), None);
    assert_eq!(bench.deleted.last(), Some(&(id("r3"), Gone::TooShort)));
}

#[test]
fn a_failure_is_still_there_after_a_start() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    let detail = json!({ "class": "transient", "reason": "catalog_unchecked" });
    bench.refuses("route.select", "engine_unavailable", detail);
    bench.ends_and_starts(SECOND);
    bench.has_failed(Why::ModelListUnchecked);
    assert!(bench.calls.is_empty());
}

#[test]
fn words_that_were_written_down_come_into_the_field_once() {
    let mut bench = Bench::ready();
    bench.loses_the_place = true;
    bench.says("r1", SECOND);
    bench.comes_to_run();
    bench.is_done("Hello");
    assert!(bench.is_working(), "nobody has said that they stand there");

    // The draft names the recording already, although its own line doesn't say it yet.
    bench.ends_and_starts(SECOND);
    assert_eq!((bench.words.len(), bench.strip()), (1, None));

    // The words were deleted while nobody was told.
    bench.words.clear();
    bench.ends_and_starts(SECOND);
    assert_eq!(bench.deleted, [(id("r1"), Gone::Deleted)]);
}

#[test]
fn words_that_did_not_come_into_the_field_go_there_after_a_start() {
    let mut bench = Bench::ready();
    bench.loses_the_place = true;
    bench.says("r1", SECOND);
    bench.comes_to_run();
    bench.is_done("Hello");
    bench.words.clear();
    bench.loses_the_place = false;
    // However old they are: they are there, and nothing has to be asked for.
    bench.ends_and_starts(2 * HOUR);
    assert_eq!(bench.words.len(), 1);
    assert_eq!(bench.strip(), None);
}
