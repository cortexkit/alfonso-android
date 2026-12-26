//! How the file goes up.

use chat_outbox::{Outcome, Standing};
use phone_voice::{Event, PieceForm, Why};
use serde_json::json;

use crate::bench::{Bench, MINUTE, SECOND, engine, id, laptop, mila, studio, words};

const PIECE: &str = "media.upload_append";

/// The places and lengths of the pieces of a recording of a minute, when each needs this long.
fn pieces(bench: &mut Bench, took: i64) -> Vec<(u64, u64)> {
    let mut pieces = Vec::new();
    while bench.is_out(PIECE) {
        let call = bench.call(PIECE);
        let piece = call.piece.expect("a piece");
        pieces.push((piece.offset, piece.length));
        bench.waits(took);
        let received = json!({ "received": piece.offset + piece.length });
        bench.does(Event::Ended(
            call.number,
            Outcome::Answered(received.to_string()),
        ));
    }
    pieces
}

#[test]
fn the_pieces_grow_with_a_quick_network_up_to_two_mebibytes() {
    let mut bench = Bench::ready();
    bench.says("r1", 5 * MINUTE);
    let begun = bench.answers("media.upload_begin", json!({ "upload_id": "u1" }));
    let bytes = 5 * 60 * 32_000 + 44;
    let sha256 = "ab".repeat(32);
    let wanted = json!({ "mime": "audio/wav", "bytes": bytes, "sha256": sha256 });
    assert_eq!(begun, wanted);
    let pieces = pieces(&mut bench, 100);
    let lengths: Vec<_> = pieces.iter().map(|(_, length)| length / 1024).collect();
    assert_eq!(lengths[..6], [128, 256, 512, 1024, 2048, 2048]);
    let whole: u64 = pieces.iter().map(|(_, length)| length).sum();
    assert_eq!(whole, bytes);
}

#[test]
fn a_session_can_carry_less_or_only_text() {
    let mut bench = Bench::ready();
    let (computer, max_bytes) = (studio(), Some(50_000));
    bench.does(Event::Carries {
        computer,
        max_bytes,
    });
    bench.says("r1", 10 * SECOND);
    bench.answers("media.upload_begin", json!({ "upload_id": "u1" }));
    let call = bench.call(PIECE);
    let piece = call.piece.expect("a piece");
    assert_eq!((piece.length, piece.form), (50_000, PieceForm::Raw));
    let (computer, max_bytes) = (studio(), None);
    bench.does(Event::Carries {
        computer,
        max_bytes,
    });
    let answer = Outcome::Answered(json!({ "received": 50_000 }).to_string());
    bench.does(Event::Ended(call.number, answer));
    let piece = bench.call(PIECE).piece.expect("a piece");
    let form = PieceForm::Base64("data");
    assert_eq!(
        (piece.offset, piece.length, piece.form),
        (50_000, 47_613, form)
    );
}

#[test]
fn after_a_lost_piece_the_computer_says_how_much_is_there() {
    let mut bench = Bench::ready();
    bench.says("r1", MINUTE);
    bench.answers("media.upload_begin", json!({ "upload_id": "u1" }));
    bench.loses(PIECE);
    assert!(
        !bench.is_out("media.upload_status"),
        "there's a pause first"
    );
    bench.waits(5 * SECOND);
    let open = json!({ "state": "open", "received": 100_000 });
    bench.answers("media.upload_status", open);
    let piece = bench.call(PIECE).piece.expect("a piece");
    assert_eq!(piece.offset, 100_000);
    assert_eq!(bench.how_often("media.upload_begin"), 1);
}

#[test]
fn an_upload_that_the_computer_has_forgotten_begins_anew_and_not_for_ever() {
    let mut bench = Bench::ready();
    bench.says("r1", MINUTE);
    bench.answers("route.select", engine("d1", false));
    let detail = || json!({ "class": "permanent" });
    for time in 1..=3 {
        assert!(bench.is_working());
        let name = format!("u{time}");
        bench.answers("media.upload_begin", json!({ "upload_id": name }));
        bench.refuses(PIECE, "upload_gone", detail());
        // A refused piece can have come already, so that is looked at first.
        bench.refuses("media.upload_status", "upload_gone", detail());
        if time < 3 {
            bench.waits(5 * SECOND);
        }
    }
    bench.has_failed(Why::Refused);
    assert_eq!(bench.failure().code.as_deref(), Some("upload_gone"));
    assert_eq!(bench.how_often("media.upload_begin"), 3);
}

#[test]
fn other_bytes_than_the_recording_has_are_never_turned_into_text() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.answers("route.select", engine("d1", false));
    for _ in 0..3 {
        bench.waits(5 * SECOND);
        bench.answers("media.upload_begin", json!({ "upload_id": "u" }));
        bench.answers(PIECE, json!({ "received": 32_044 }));
        bench.answers(
            "media.upload_commit",
            json!({ "state": "committed", "mime": "audio/wav", "bytes": 32_044, "sha256": "cd".repeat(32) }),
        );
    }
    bench.has_failed(Why::Damaged);
    assert_eq!(bench.how_often("media.submit"), 0);
}

#[test]
fn a_lost_commit_is_looked_at() {
    let mut bench = Bench::ready();
    bench.says("r1", SECOND);
    bench.answers("route.select", engine("d1", false));
    bench.answers("media.upload_begin", json!({ "upload_id": "u1" }));
    bench.answers(PIECE, json!({ "received": 32_044 }));
    bench.loses("media.upload_commit");
    bench.waits(5 * SECOND);
    let committed = json!({ "state": "committed", "received": 32_044 });
    bench.answers("media.upload_status", committed);
    assert!(bench.is_out("media.submit"));
}

#[test]
fn a_fonso_that_moves_gets_it_on_its_new_computer() {
    let mut bench = Bench::ready();
    bench.does(Event::Computer(laptop(), Standing::Here));
    bench.says("r1", MINUTE);
    bench.answers("media.upload_begin", json!({ "upload_id": "u1" }));
    bench.refuses(PIECE, "agent_move_released", json!({}));
    let (fonso, computer) = (mila(), laptop());
    bench.does(Event::Lives { fonso, computer });
    bench.answers("context.for_agent", words("v1", "remote_allowed", true));
    let call = bench.call("media.upload_begin");
    assert_eq!(call.computer, laptop());
    // What the last computer chooses now is worth nothing.
    let late = bench.call("route.select");
    assert_eq!(late.computer, studio());
    let answer = Outcome::Answered(engine("d1", false).to_string());
    bench.does(Event::Ended(late.number, answer));
    assert_eq!(bench.call("route.select").computer, laptop());
}

#[test]
fn a_computer_that_is_away_has_half_a_minute() {
    let mut bench = Bench::ready();
    bench.does(Event::Computer(studio(), Standing::Away));
    bench.says("r1", SECOND);
    bench.waits(30 * SECOND - 1);
    assert!(bench.is_working());
    bench.waits(1);
    bench.has_failed(Why::NotAnswering);
    // Nothing is tried by itself, because the person may have typed the words meanwhile.
    bench.does(Event::Computer(studio(), Standing::Here));
    bench.waits(MINUTE);
    assert!(bench.calls.is_empty());
    bench.does(Event::Use(id("r1")));
    assert!(bench.is_out("media.upload_begin"));
}
