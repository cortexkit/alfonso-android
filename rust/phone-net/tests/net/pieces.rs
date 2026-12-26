//! Calls with a piece of a file, and questions that have their place among the changes.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use phone_core::{
    Call, Carries, ChangeEnd, FilePiece, NotRun, PieceForm, Report, Said, Sequence, UnknownCause,
};
use phone_net::fakes::{Asked, Offer, Reply, Seen};
use serde_json::{Value, json};

use crate::scene::*;

const SECOND: Duration = Duration::from_secs(1);

const UPLOADS: [Offer; 3] = [
    Offer::Changes("prefrontal", "ask.answer"),
    Offer::Takes("occipital", "upload.chunk", 1_000),
    Offer::Reads("occipital", "upload.status"),
];

fn chunk() -> Call {
    Call {
        service: "occipital",
        operation: "upload.chunk",
        params: r#"{"upload_id":"up1","offset":2}"#.into(),
    }
}

fn status() -> Call {
    Call {
        service: "occipital",
        operation: "upload.status",
        params: r#"{"upload_id":"up1"}"#.into(),
    }
}

/// A connected computer that takes files, and a place for one on the phone.
fn takes_files(scene: &mut Scene) -> (At, PathBuf) {
    let at = scene.connected();
    at.computer.offers(&UPLOADS);
    assert_eq!(scene.next(), Report::OperationsChanged(at.link));
    assert_eq!(
        scene.next(),
        Report::Carries(at.link, Carries::FilesForChats(1_000))
    );
    let path = scene.phone.folder().path().join("photo.jpg");
    (at, path)
}

fn piece(path: &Path, offset: u64, length: u64) -> Option<FilePiece> {
    let path = path.to_path_buf();
    Some(FilePiece {
        path,
        offset,
        length,
        form: PieceForm::Raw,
    })
}

fn ran(body: &str) -> ChangeEnd {
    ChangeEnd::Ran(Said::Body(body.as_bytes().to_vec()))
}

/// A piece can wait behind something else for half a minute. Read any earlier, it would lie in memory all that time.
#[test]
fn a_piece_is_read_when_it_leaves() {
    let mut scene = Scene::still();
    let (at, path) = takes_files(&mut scene);
    at.computer.answers("ask.answer", |_| Reply::Later);
    let answer = Reply::Body(br#"{"result":{"committed":7}}"#.to_vec());
    at.computer.answers("upload.chunk", move |_| answer.clone());

    let first = Call {
        service: "prefrontal",
        operation: "ask.answer",
        params: "{}".into(),
    };
    let first = scene.uploads(&at.key, first, None, 30_000);
    let second = scene.uploads(&at.key, chunk(), piece(&path, 2, 5), 30_000);
    scene.asked(&at.computer, 1);
    scene.nothing();
    // Only now there is something to read.
    fs::write(&path, b"0123456789").unwrap();
    at.computer.reply(0, Reply::Body(b"done".to_vec()));
    assert_eq!(scene.next(), Report::ChangeEnded(first, ran("done")));
    assert_eq!(scene.next(), Report::ChangeLeaves(second));
    let end = ran(r#"{"result":{"committed":7}}"#);
    assert_eq!(scene.next(), Report::ChangeEnded(second, end));

    let log = at.computer.log();
    let is_chunk =
        |line: &&Seen| matches!(line, Seen::Call(asked) if asked.operation == "upload.chunk");
    let Some(Seen::Call(asked)) = log.iter().find(is_chunk) else {
        panic!("{log:?}");
    };
    assert_eq!(asked.bytes.as_deref(), Some(&b"23456"[..]));
    let body: Value = serde_json::from_slice(&asked.body).unwrap();
    let params = json!({"upload_id": "up1", "offset": 2});
    assert_eq!(body, json!({"method": "upload.chunk", "params": params}));
}

#[test]
fn a_file_that_is_gone_or_shorter_sends_nothing() {
    let mut scene = Scene::still();
    let (at, path) = takes_files(&mut scene);
    let not_readable = ChangeEnd::DidNotRun(NotRun::NotReadable);
    let gone = scene.uploads(&at.key, chunk(), piece(&path, 0, 1), 30_000);
    let told = scene.next();
    assert_eq!(told, Report::ChangeEnded(gone, not_readable.clone()));
    fs::write(&path, b"0123").unwrap();
    let short = scene.uploads(&at.key, chunk(), piece(&path, 2, 3), 30_000);
    assert_eq!(scene.next(), Report::ChangeEnded(short, not_readable));
    assert!(calls_in(&at.computer.log()).is_empty());

    // The computer takes no more than it says, and the library knows it.
    fs::write(&path, vec![7; 2_000]).unwrap();
    let large = scene.uploads(&at.key, chunk(), piece(&path, 0, 1_001), 30_000);
    assert_eq!(scene.next(), Report::ChangeLeaves(large));
    let end = ChangeEnd::DidNotRun(NotRun::TooLarge);
    assert_eq!(scene.next(), Report::ChangeEnded(large, end));
    assert!(calls_in(&at.computer.log()).is_empty());
}

/// After a break the phone asks how much is there. That changes nothing, and still it has to wait for the piece before it.
#[test]
fn a_question_among_the_changes_is_asked_as_a_question() {
    let mut scene = Scene::still();
    let (at, _) = takes_files(&mut scene);
    let unavailable = "fed_target_unavailable";
    let refused = |code: &str| {
        ChangeEnd::Ran(Said::Refused {
            code: code.into(),
            message: Some("no".into()),
            detail: None,
        })
    };
    for (reply, end) in [
        (Reply::Body(b"7".to_vec()), ran("7")),
        (
            Reply::Refused("upload_unknown", Value::Null),
            refused("upload_unknown"),
        ),
        (
            Reply::Refused(unavailable, Value::Null),
            ChangeEnd::DidNotRun(NotRun::NotReady),
        ),
    ] {
        at.computer.answers("upload.status", move |asked: &Asked| {
            assert!(!asked.changes);
            reply.clone()
        });
        let asks = scene.uploads(&at.key, status(), None, 30_000);
        assert_eq!(scene.next(), Report::ChangeEnded(asks, end));
    }
    // For a change, the next session would ask what has become of it. A question isn't recorded, so it's unknown.
    at.computer.answers("upload.status", |_| Reply::Lost);
    let asks = scene.uploads(&at.key, status(), None, 5_000);
    let told = [scene.next(), scene.next()];
    let end = Report::ChangeEnded(asks, ChangeEnd::Unknown(UnknownCause::ConnectionEnded));
    assert!(told.contains(&end), "{told:?}");
    scene.pass(10 * SECOND);
    assert_eq!(calls_in(&at.computer.log()).len(), 4);
}

/// A computer that was updated may take less.
#[test]
fn how_much_a_session_carries_is_told_again_when_it_changes() {
    let mut scene = Scene::still();
    let (at, _) = takes_files(&mut scene);
    at.computer.offers_the_same_again();
    scene.nothing();
    let mut less = UPLOADS;
    less[1] = Offer::Takes("occipital", "upload.chunk", 500);
    at.computer.offers(&less);
    assert_eq!(
        scene.next(),
        Report::Carries(at.link, Carries::FilesForChats(500))
    );

    at.computer.breaks();
    assert_eq!(scene.next(), Report::SessionDown(at.link));
    scene.pass(3 * SECOND);
    assert!(matches!(scene.next(), Report::SessionUp(link, _) if link == at.link));
    assert_eq!(
        scene.next(),
        Report::Carries(at.link, Carries::FilesForChats(500))
    );
}

/// Photos for a question go in their own way, and a computer that says nothing about their bytes gets them as a text.
#[test]
fn a_piece_of_a_photo_goes_as_the_computer_takes_it() {
    let mut scene = Scene::still();
    let at = scene.connected();
    let path = scene.phone.folder().path().join("photo.jpg");
    fs::write(&path, b"0123456789").unwrap();
    let append = || Call {
        service: "prefrontal",
        operation: "attachment.append",
        params: r#"{"attachment_id":"a","offset":2}"#.into(),
    };
    let form = PieceForm::Base64("bytes_b64");
    for (offer, carries, form) in [
        (
            Offer::Takes("prefrontal", "attachment.append", 900),
            Some(900),
            PieceForm::Raw,
        ),
        (
            Offer::Changes("prefrontal", "attachment.append"),
            None,
            form,
        ),
    ] {
        at.computer
            .offers(&[Offer::Reads("prefrontal", "ask.get"), offer]);
        let mut told = vec![scene.next()];
        if told[0] == Report::OperationsChanged(at.link) {
            told[0] = scene.next();
        }
        assert_eq!(
            told,
            [Report::Carries(
                at.link,
                Carries::PhotosForQuestions(carries)
            )]
        );
        let of_the_photo = piece(&path, 2, 5).map(|piece| FilePiece { form, ..piece });
        at.computer
            .answers("attachment.append", |_| Reply::Body(b"1".to_vec()));
        let change = scene.uploads(&at.key, append(), of_the_photo, 30_000);
        assert_eq!(scene.next(), Report::ChangeLeaves(change));
        assert_eq!(scene.next(), Report::ChangeEnded(change, ran("1")));
    }
    let log = at.computer.log();
    let appends: Vec<&Asked> = (log.iter())
        .filter_map(|line| match line {
            Seen::Call(asked) if asked.operation == "attachment.append" => Some(asked),
            _ => None,
        })
        .collect();
    let body = |asked: &Asked| serde_json::from_slice::<Value>(&asked.body).unwrap();
    let raw = json!({"method": "attachment.append", "params": {"attachment_id": "a", "offset": 2}});
    assert_eq!(
        (body(appends[0]), appends[0].bytes.as_deref()),
        (raw.clone(), Some(&b"23456"[..]))
    );
    let mut as_text = raw;
    as_text["params"]["bytes_b64"] = "MjM0NTY=".into();
    assert_eq!(
        (body(appends[1]), appends[1].bytes.as_deref()),
        (as_text, None)
    );
}

/// The library orders only what changes something. So the driver itself sees to it that a question comes neither before the piece
/// in front of it nor after the one behind it.
#[test]
fn a_question_keeps_its_place_between_two_pieces() {
    let mut scene = Scene::still();
    let (at, path) = takes_files(&mut scene);
    fs::write(&path, b"0123456789").unwrap();
    at.computer.answers("upload.chunk", |_| Reply::Later);
    at.computer.answers("upload.status", |_| Reply::Later);
    let first = scene.uploads(&at.key, chunk(), piece(&path, 0, 5), 30_000);
    let question = scene.uploads(&at.key, status(), None, 30_000);
    let last = scene.uploads(&at.key, chunk(), piece(&path, 5, 5), 30_000);
    assert_eq!(scene.next(), Report::ChangeLeaves(first));
    for (number, change) in [first, question, last].into_iter().enumerate() {
        scene.asked(&at.computer, number + 1);
        scene.nothing();
        assert_eq!(calls_in(&at.computer.log()).len(), number + 1);
        at.computer.reply(number, Reply::Body(b"done".to_vec()));
        assert_eq!(scene.next(), Report::ChangeEnded(change, ran("done")));
        if change == question {
            assert_eq!(scene.next(), Report::ChangeLeaves(last));
        }
    }
}

/// A large photo on a slow network, and the person taps "Stop".
#[test]
fn a_stop_and_a_message_dont_wait_for_a_piece() {
    let mut scene = Scene::still();
    let (at, path) = takes_files(&mut scene);
    fs::write(&path, b"0123456789").unwrap();
    at.computer.answers("upload.chunk", |_| Reply::Later);
    let slow = scene.uploads(&at.key, chunk(), piece(&path, 0, 5), 30_000);
    assert_eq!(scene.next(), Report::ChangeLeaves(slow));
    scene.asked(&at.computer, 1);
    let answer = Reply::Body(b"done".to_vec());
    at.computer.answers("ask.answer", move |_| answer.clone());
    for sequence in [Sequence::Now, Sequence::chat("ses_1")] {
        let call = Call {
            service: "prefrontal",
            operation: "ask.answer",
            params: "{}".into(),
        };
        let quick = scene.change_in(sequence, &at.key, call, 30_000);
        assert_eq!(scene.next(), Report::ChangeEnded(quick, ran("done")));
    }
    at.computer.reply(0, Reply::Body(b"done".to_vec()));
    assert_eq!(scene.next(), Report::ChangeEnded(slow, ran("done")));
}
