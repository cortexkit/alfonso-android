//! Opening a document: from the tap to the screen, and everything that can come between.

use phone_documents::*;

use crate::support::{KIB, MIB, MINUTE, SECOND, package, png, sha, text};
use crate::world::{Fate, World, chat, computer, row};

const ART: &str = "art_00000001";
const FILE: &str = "/work/walk.py";

fn media(number: usize, sha256: &str) -> Source {
    Source::Media {
        chat: chat(number),
        sha256: sha256.into(),
    }
}

/// Answers everything well until so many bytes of the document are on the phone.
fn until_loaded(world: &mut World, view: ViewId, bytes: u64) {
    while world.documents.page(view).expect("it's open").loaded < bytes {
        assert!(world.one_ends());
    }
}

/// A computer that gives files in small pieces and one that gives them in large ones, each with the size of a file that
/// takes several, and with how much of it is there when the test begins.
fn both_kinds() -> [(World, usize, usize); 2] {
    let mut old = World::new(1);
    is_older(&mut old);
    let new = World::new(1);
    [(old, 300 * KIB, 96 * KIB), (new, 3 * MIB, MIB + 32 * KIB)]
}

/// Makes it an older computer, which gives a file only in small pieces.
fn is_older(world: &mut World) {
    let computer = world.computers.get_mut(&computer(0)).expect("there");
    computer.is_older = true;
}

#[test]
fn an_older_computer_gives_a_file_in_small_pieces_three_at_once() {
    let mut world = World::new(1);
    is_older(&mut world);
    let bytes = text(1, 200 * KIB);
    world.has(0, FILE, bytes.clone());
    let view = world.open_at(
        Source::File {
            computer: computer(0),
            path: FILE.into(),
        },
        Some(12),
    );
    // Nothing more is asked for before its size is known.
    assert_eq!(
        (world.asked.len(), &world.asked[0].call.operation),
        (1, &"operator.file_read")
    );
    assert_eq!(world.page(view).size, None);
    world.one_ends();
    assert_eq!(world.page(view).size, Some(200 * KIB as u64));
    world.one_ends();
    // It's asked for the whole rest and doesn't know the call. Nobody waits because of that.
    assert_eq!(world.asked[0].call.operation, "operator.file_read_range");
    world.one_ends();
    let offsets: Vec<_> = (0..3)
        .map(|at| world.params(at)["offset"].clone())
        .collect();
    assert_eq!(offsets, [32 * KIB, 64 * KIB, 96 * KIB]);
    world.all_ends();
    assert_eq!(world.shown(view), bytes);
    let page = world.page(view);
    let State::Ready {
        file: Stored::Folder(name),
        kind,
        line,
        growing,
    } = page.state
    else {
        panic!("it's ready")
    };
    assert_eq!(
        (&*name, kind, line, growing),
        (&*sha(&bytes), Kind::Text, Some(12), false)
    );
    assert_eq!(page.name.as_deref(), Some("walk.py"));
}

#[test]
fn a_file_comes_by_megabytes_after_its_first_piece() {
    let mut world = World::new(1);
    let bytes = text(1, 2 * MIB + 32 * KIB + 13);
    world.has(0, FILE, bytes.clone());
    let view = world.open_file(0, FILE);
    world.one_ends();
    world.one_ends();
    let mut pieces = Vec::new();
    while let Some(asked) = world.asked.first() {
        assert_eq!(asked.call.operation, "operator.file_read_range");
        let params = world.params(0);
        assert_eq!(params["sha256"], *sha(&bytes));
        pieces.push((params["offset"].clone(), params["length"].clone()));
        world.one_ends();
        world.one_ends();
    }
    let expected = [
        (32 * KIB, MIB),
        (32 * KIB + MIB, MIB),
        (32 * KIB + 2 * MIB, 13),
    ];
    assert_eq!(
        pieces,
        expected.map(|(at, length)| (at.into(), length.into()))
    );
    assert_eq!(world.shown(view), bytes);
}

/// What a computer doesn't know, it doesn't know as long as its session lasts. Then it can be a newer one.
#[test]
fn a_computer_is_asked_once_in_a_session_for_large_pieces() {
    let mut world = World::new(1);
    is_older(&mut world);
    let large = |world: &World| {
        let mut asked = world.asked.iter();
        asked.any(|asked| asked.call.operation == "operator.file_read_range")
    };
    let opens = |world: &mut World, path: &str| {
        world.has(0, path, text(path.len(), 200 * KIB));
        let view = world.open_file(0, path);
        let mut times = 0;
        while world.one_ends() {
            times += usize::from(large(world));
        }
        assert_eq!(world.shown(view).len(), 200 * KIB);
        times
    };
    assert_eq!(opens(&mut world, "/w/a.rs"), 1);
    assert_eq!(opens(&mut world, "/w/bb.rs"), 0);
    world.computers.get_mut(&computer(0)).unwrap().is_older = false;
    world.up(0);
    assert!(opens(&mut world, "/w/ccc.rs") > 0);
}

/// It changes once while it's read, and once more while the computer is away. That's no file that keeps changing.
#[test]
fn a_change_during_a_long_break_isnt_counted_with_those_before() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 2 * MIB));
    let view = world.open_file(0, FILE);
    world.one_ends();
    world.one_ends();
    world.has(0, FILE, text(2, 2 * MIB));
    for _ in 0..3 {
        world.one_ends();
    }
    assert_eq!(world.page(view).loaded, 32 * KIB as u64);
    world.down(0);
    world.wait(MINUTE);
    assert_eq!(world.trouble(view), Trouble::NotReachable);
    let new = text(3, 2 * MIB);
    world.has(0, FILE, new.clone());
    world.up(0);
    world.all_ends();
    assert_eq!(world.shown(view), new);
}

/// The third piece has come and the second one hasn't when the computer goes away. It comes back as a newer one, which is
/// asked for one piece at a time, and the third one must not stand in the way of the second.
#[test]
fn a_computer_can_be_a_newer_one_after_a_break() {
    let mut world = World::new(1);
    is_older(&mut world);
    let bytes = text(1, 170 * KIB);
    world.has(0, FILE, bytes.clone());
    let view = world.open_file(0, FILE);
    world.one_ends();
    world.one_ends();
    world.one_ends();
    assert_eq!(world.asked.len(), 3);
    world.answer(1, Fate::Good);
    world.down(0);
    world
        .computers
        .get_mut(&computer(0))
        .expect("there")
        .is_older = false;
    world.up(0);
    world.all_ends();
    assert_eq!(world.shown(view), bytes);
}

/// A large piece that got lost comes again half as large, as one of an artifact does.
#[test]
fn a_lost_large_piece_of_a_file_comes_again_smaller() {
    let mut world = World::new(1);
    let bytes = text(1, 3 * MIB);
    world.has(0, FILE, bytes.clone());
    let view = world.open_file(0, FILE);
    world.one_ends();
    world.one_ends();
    world.answer(0, Fate::Lost);
    world.wait(2 * SECOND);
    let params = world.params(0);
    assert_eq!(
        (&params["offset"], &params["length"]),
        (&(32 * KIB).into(), &(MIB / 2).into())
    );
    world.all_ends();
    assert_eq!(world.shown(view), bytes);
}

#[test]
fn a_file_that_has_changed_between_two_large_pieces_begins_again() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 2 * MIB));
    let view = world.open_file(0, FILE);
    world.one_ends();
    world.one_ends();
    let new = text(2, 100 * KIB);
    world.has(0, FILE, new.clone());
    world.one_ends();
    let asked = &world.asked[0].call;
    assert_eq!(asked.operation, "operator.file_read");
    assert_eq!(world.params(0)["offset"], 0);
    world.all_ends();
    assert_eq!(world.shown(view), new);
}

#[test]
fn pieces_can_come_in_any_order() {
    let mut world = World::new(1);
    is_older(&mut world);
    let bytes = text(1, 170 * KIB);
    world.has(0, FILE, bytes.clone());
    let view = world.open_file(0, FILE);
    world.one_ends();
    world.one_ends();
    world.one_ends();
    // What is ahead waits in memory and takes the place of another question.
    world.answer(2, Fate::Good);
    world.answer(1, Fate::Good);
    assert_eq!(
        (world.asked.len(), world.documents.held()),
        (1, 64 * KIB as u64)
    );
    assert_eq!(world.page(view).loaded, 32 * KIB as u64);
    world.all_ends();
    assert_eq!(world.shown(view), bytes);
}

#[test]
fn an_artifact_says_its_size_first_and_comes_by_megabytes() {
    let mut world = World::new(1);
    let bytes = text(1, 2 * MIB + 37);
    world.has_artifact(0, ART, "The long report", bytes.clone());
    let view = world.open_artifact(0, ART);
    assert_eq!(world.asked[0].call.operation, "artifact.stat");
    world.one_ends();
    let mut lengths = Vec::new();
    while let Some(asked) = world.asked.first() {
        assert_eq!(
            (asked.call.operation, asked.rank),
            ("artifact.read_range", Rank::Opened)
        );
        lengths.push(world.params(0)["length"].as_u64().expect("a number"));
        world.one_ends();
        world.one_ends();
    }
    assert_eq!(lengths, [MIB as u64, MIB as u64, 37]);
    assert_eq!(world.shown(view), bytes);
    assert_eq!(world.page(view).name.as_deref(), Some("The long report"));
}

#[test]
fn an_empty_document_is_one() {
    let mut world = World::new(1);
    world.has(0, FILE, "");
    world.has_artifact(0, ART, "empty.txt", "");
    let views = [world.open_file(0, FILE), world.open_artifact(0, ART)];
    world.all_ends();
    for view in views {
        assert_eq!(world.shown(view), b"");
    }
}

#[test]
fn what_is_closed_isnt_loaded_any_more() {
    for (mut world, size, some) in both_kinds() {
        world.has(0, FILE, text(1, size));
        let view = world.open_file(0, FILE);
        until_loaded(&mut world, view, some as u64);
        assert!(!world.asked.is_empty() && !world.disk.is_empty());
        world.close(view);
        assert!(world.asked.is_empty());
        assert!(world.disk.is_empty(), "something half is left");
        let pieces = world.work.pieces;
        world.wait(10 * MINUTE);
        world.all_ends();
        assert_eq!(world.work.pieces, pieces);
    }
}

#[test]
fn a_document_that_was_whole_when_the_page_closed_is_kept() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 10));
    let view = world.open_file(0, FILE);
    world.answer(0, Fate::Good);
    // The last write is under way.
    world.close(view);
    world.all_ends();
    assert_eq!(world.disk.len(), 1);
    let view = world.open_file(0, FILE);
    world.all_ends();
    assert_eq!(world.work.written, 10);
    assert_eq!(world.shown(view).len(), 10);
}

#[test]
fn the_same_file_isnt_loaded_twice() {
    let mut world = World::new(1);
    let bytes = text(1, 100 * KIB);
    world.has(0, FILE, bytes.clone());
    let view = world.open_file(0, FILE);
    world.all_ends();
    world.close(view);
    let written = world.work.written;
    let view = world.open_file(0, FILE);
    assert_eq!(world.params(0)["ifUnchangedSha256"], sha(&bytes));
    world.one_ends();
    assert_eq!(
        (world.shown(view), world.work.written),
        (&bytes[..], written)
    );
    world.close(view);
    // Another version is.
    world.has(0, FILE, text(2, 100 * KIB));
    let view = world.open_file(0, FILE);
    world.all_ends();
    assert_eq!(world.shown(view), text(2, 100 * KIB));
    world.close(view);
    assert_eq!(world.disk.len(), 1, "the old version is still there");
}

#[test]
fn a_finished_artifact_needs_no_computer_the_second_time() {
    let mut world = World::new(2);
    world.has_artifact(0, ART, "report.md", "# Report\n");
    let view = world.open_artifact(0, ART);
    world.all_ends();
    world.close(view);
    world.down(0);
    world.down(1);
    world.start_anew();
    // The Fonso has moved to the other computer since, and the artifact has kept its id.
    let view = world.open_artifact(1, ART);
    assert_eq!(world.shown(view), b"# Report\n");
    assert_eq!(world.page(view).name.as_deref(), Some("report.md"));
}

#[test]
fn a_file_that_changes_while_its_read_is_read_again_once() {
    let mut world = World::new(1);
    is_older(&mut world);
    world.has(0, FILE, text(1, 300 * KIB));
    let view = world.open_file(0, FILE);
    until_loaded(&mut world, view, 64 * KIB as u64);
    let new = text(2, 300 * KIB);
    world.has(0, FILE, new.clone());
    // Each piece names the whole, so the first one of the new version is enough.
    let asked = world.work.pieces;
    while world.disk.len() == 1 && world.page(view).loaded > 0 {
        world.one_ends();
    }
    assert!(world.work.pieces <= asked + 4);
    world.all_ends();
    assert_eq!(world.shown(view), new);

    world
        .computers
        .get_mut(&computer(0))
        .expect("there")
        .changes_while_read = true;
    world.close(view);
    world.has(0, FILE, text(3, 300 * KIB));
    let view = world.open_file(0, FILE);
    world.all_ends();
    assert_eq!(world.trouble(view), Trouble::KeepsChanging);
    world
        .computers
        .get_mut(&computer(0))
        .expect("there")
        .changes_while_read = false;
    world.event(Event::Again(view));
    world.all_ends();
    assert!(world.shown(view).len() > 300 * KIB);
}

/// The computer refuses with the same word a secret, and a file that is written just then.
#[test]
fn a_denied_file_is_a_secret_or_a_busy_one() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 300 * KIB));
    let denied = |world: &mut World| {
        let asked = world.asked.remove(0);
        world.event(Event::Answered(
            asked.ask,
            Some(Answer::Refused("path_denied".into())),
        ));
    };
    let view = world.open_file(0, FILE);
    denied(&mut world);
    assert_eq!(world.trouble(view), Trouble::Denied);
    world.close(view);

    // It has given some of it before.
    let view = world.open_file(0, FILE);
    world.one_ends();
    world.one_ends();
    denied(&mut world);
    assert!(world.asked.is_empty(), "it's asked again at once");
    world.wait(3 * SECOND);
    world.all_ends();
    assert_eq!(world.shown(view), text(1, 300 * KIB));
    world.close(view);

    // It has said that it's there.
    world.has(0, "/work/busy.log", "words");
    world.rows(0, vec![row("m1", "[x](/work/busy.log)", vec![])]);
    world.all_ends();
    let view = world.open_file(0, "/work/busy.log");
    denied(&mut world);
    world.wait(3 * SECOND);
    denied(&mut world);
    assert_eq!(world.trouble(view), Trouble::KeepsChanging);
}

#[test]
fn a_damaged_artifact_isnt_shown() {
    let mut world = World::new(1);
    world.has_artifact(0, ART, "report.txt", text(1, 1000));
    let view = world.open_artifact(0, ART);
    for _ in 0..2 {
        world.one_ends();
        let asked = world.asked.remove(0);
        assert_eq!(asked.call.operation, "artifact.read_range");
        world.event(Event::Answered(
            asked.ask,
            Some(Answer::Body(text(2, 1000))),
        ));
    }
    assert_eq!(world.trouble(view), Trouble::Damaged);
    assert!(world.disk.is_empty() && world.asked.is_empty());
}

#[test]
fn something_that_still_grows_is_shown_and_not_kept() {
    let mut world = World::new(1);
    world.has_artifact(0, ART, "log.txt", "one\ntwo\nth");
    let artifacts = &mut world
        .computers
        .get_mut(&computer(0))
        .expect("there")
        .artifacts;
    artifacts.get_mut(ART).expect("there").is_sealed = false;
    let view = world.open_artifact(0, ART);
    world.all_ends();
    assert_eq!(world.shown(view), b"one\ntwo\nth");
    assert!(matches!(
        world.page(view).state,
        State::Ready { growing: true, .. }
    ));
    world.close(view);
    assert!(world.disk.is_empty());
}

#[test]
fn a_lost_answer_costs_a_moment_and_no_byte_that_has_come() {
    let mut world = World::new(1);
    world.has_artifact(0, ART, "report.txt", text(1, 3 * MIB));
    let view = world.open_artifact(0, ART);
    until_loaded(&mut world, view, MIB as u64);
    world.answer(0, Fate::Lost);
    assert!(world.asked.is_empty());
    world.wait(2 * SECOND);
    // A smaller piece has the better chance to come in time.
    let params = world.params(0);
    assert_eq!(
        (params["offset"].as_u64(), params["length"].as_u64()),
        (Some(MIB as u64), Some(512 * KIB as u64))
    );
    world.all_ends();
    assert_eq!(world.shown(view), text(1, 3 * MIB));
    assert_eq!(world.work.written, 3 * MIB);
    // It never becomes too small.
    world.close(view);
    world.has_artifact(0, "art_00000002", "report.txt", text(2, 3 * MIB));
    world.open_artifact(0, "art_00000002");
    world.one_ends();
    for _ in 0..8 {
        world.answer(0, Fate::Lost);
        world.wait(2 * SECOND);
    }
    assert_eq!(world.params(0)["length"], 64 * KIB);
}

#[test]
fn a_computer_that_is_gone_is_waited_for_and_then_it_goes_on() {
    for (mut world, size, some) in both_kinds() {
        world.has(0, FILE, text(1, size));
        let view = world.open_file(0, FILE);
        until_loaded(&mut world, view, some as u64);
        world.down(0);
        world.wait(19 * SECOND);
        assert_eq!(world.page(view).state, State::Loading);
        world.wait(SECOND);
        assert_eq!(world.trouble(view), Trouble::NotReachable);
        let page = world.page(view);
        assert!(
            page.loaded >= some as u64,
            "how far it is isn't said any more"
        );
        world.wait(10 * MINUTE);
        let written = page.loaded as usize;
        world.up(0);
        assert_eq!(world.page(view).state, State::Loading);
        world.all_ends();
        assert_eq!(world.shown(view), text(1, size));
        assert!(world.work.written - written <= size - written);
    }
}

#[test]
fn a_new_session_is_the_next_try() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 10));
    let view = world.open_file(0, FILE);
    world.up(0);
    assert_eq!(world.asked.len(), 1);
    world.all_ends();
    assert_eq!(world.shown(view), text(1, 10));
}

#[test]
fn an_answer_whose_end_nobody_reports_is_lost() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 10));
    let view = world.open_file(0, FILE);
    world.asked.clear();
    // Android has stopped the app, and the answer may still be in the queue. Only the tick at its end says it isn't.
    let at = world.documents.wake_at().expect("it waits");
    assert_eq!(at, 40 * SECOND);
    world.now = at;
    world.documents.handle(Event::Tick, crate::world::at(at));
    assert_eq!(world.documents.asking(), []);
    world.wait(3 * SECOND);
    world.all_ends();
    assert_eq!(world.shown(view), text(1, 10));
}

#[test]
fn each_refusal_has_its_meaning() {
    for (code, trouble) in [
        ("file_missing", Trouble::Gone),
        ("not_a_regular_file", Trouble::Gone),
        ("path_denied", Trouble::Denied),
        ("file_too_large", Trouble::TooLarge),
        ("caller_not_phone", Trouble::NotOffered),
        ("fed_not_exposed", Trouble::NotOffered),
        ("something_new", Trouble::Refused("something_new".into())),
    ] {
        let mut world = World::new(1);
        let view = world.open_file(0, FILE);
        let asked = world.asked.remove(0);
        world.event(Event::Answered(
            asked.ask,
            Some(Answer::Refused(code.into())),
        ));
        assert_eq!(world.trouble(view), trouble, "{code}");
        assert!(world.asked.is_empty() && world.disk.is_empty());
        world.wait(MINUTE);
        assert!(world.asked.is_empty(), "{code} is asked again by itself");
    }
    // One that passes isn't told as one.
    let mut world = World::new(1);
    world.has(0, FILE, "words");
    let view = world.open_file(0, FILE);
    world.answer(0, Fate::NotNow);
    assert_eq!(world.page(view).state, State::Loading);
    world.wait(2 * SECOND);
    world.all_ends();
    assert_eq!(world.shown(view), b"words");
}

#[test]
fn a_file_that_vanishes_while_its_read_is_gone() {
    for (mut world, size, some) in both_kinds() {
        world.has(0, FILE, text(1, size));
        let view = world.open_file(0, FILE);
        until_loaded(&mut world, view, some as u64);
        let files = &mut world.computers.get_mut(&computer(0)).expect("there").files;
        files.get_mut(FILE).expect("there").now = None;
        world.all_ends();
        assert_eq!(world.trouble(view), Trouble::Gone);
        assert!(world.disk.is_empty());
    }
}

#[test]
fn an_artifact_is_looked_for_at_the_other_computers_once_each() {
    let mut world = World::new(4);
    world.has_artifact(3, ART, "report.txt", "words");
    world.down(2);
    let view = world.open_artifact(1, ART);
    let mut asked = Vec::new();
    while let Some(one) = world.asked.first() {
        asked.push(one.computer.clone());
        world.one_ends();
    }
    world.all_ends();
    assert_eq!(asked[..3], [computer(1), computer(0), computer(3)]);
    assert_eq!(world.shown(view), b"words");
    assert_eq!(world.page(view).computer, computer(3));
    world.close(view);

    // Nobody has the other one, but one computer couldn't say so.
    let view = world.open_artifact(1, "art_00000002");
    let stats = world.work.stats;
    world.all_ends();
    assert_eq!(world.work.stats, stats + 2);
    assert_eq!(world.trouble(view), Trouble::NotReachable);
    world.has_artifact(2, "art_00000002", "other.txt", "others");
    world.up(2);
    world.all_ends();
    assert_eq!(world.shown(view), b"others");
    let view = world.open_artifact(1, "art_00000003");
    world.all_ends();
    assert_eq!(world.trouble(view), Trouble::Gone);
}

#[test]
fn a_file_isnt_looked_for_elsewhere() {
    let mut world = World::new(2);
    world.has(1, FILE, "another file");
    let view = world.open_file(0, FILE);
    world.all_ends();
    assert_eq!((world.trouble(view), world.work.pieces), (Trouble::Gone, 1));
}

#[test]
fn an_artifact_that_is_only_a_link_opens_like_one() {
    let mut world = World::new(1);
    for (id, address) in [
        (ART, "https://example.com/run"),
        ("art_00000002", "vscode://open"),
    ] {
        world.has_artifact(0, id, "The run", "");
        let artifacts = &mut world
            .computers
            .get_mut(&computer(0))
            .expect("there")
            .artifacts;
        artifacts.get_mut(id).expect("there").leads = Some(address.to_owned());
    }
    let view = world.open_artifact(0, ART);
    world.all_ends();
    assert_eq!(
        world.page(view).state,
        State::Leads {
            address: "https://example.com/run".into(),
            misled: None
        }
    );
    let view = world.open_artifact(0, "art_00000002");
    world.all_ends();
    assert_eq!(world.trouble(view), Trouble::Gone);
}

#[test]
fn a_link_resolved_after_opening_remembers_what_the_person_tapped() {
    let mut world = World::new(1);
    world.has_artifact(0, ART, "The run", "");
    world
        .computers
        .get_mut(&computer(0))
        .unwrap()
        .artifacts
        .get_mut(ART)
        .unwrap()
        .leads = Some("https://example.org/run".into());
    let opening = Opening {
        source: Source::Artifact {
            computer: computer(0),
            id: ART.into(),
        },
        line: None,
        name: None,
        mime: None,
        within: Within::Elsewhere,
        artifact_is_page: None,
    };
    let view = world.open_as_said(opening, Some("example.com"));
    world.all_ends();
    let State::Leads {
        address,
        misled: Some(warning),
    } = &world.page(view).state
    else {
        panic!("the opened label must be checked")
    };
    assert_eq!(
        (&**address, &*warning.says, &*warning.leads),
        ("https://example.org/run", "example.com", "example.org")
    );
}

#[test]
fn a_large_one_comes_only_when_another_app_gets_it() {
    let mut world = World::new(1);
    let bytes = text(1, 9 * MIB);
    world.has(0, FILE, bytes.clone());
    world.has_artifact(0, ART, "big.log", bytes.clone());
    let sources = [
        (world.open_file(0, FILE), Kind::Other(Sign::Text), &bytes),
        (world.open_artifact(0, ART), Kind::Other(Sign::Text), &bytes),
    ];
    world.all_ends();
    assert!(
        world.work.written <= 2 * 64 * KIB,
        "{} bytes",
        world.work.written
    );
    for (view, kind, _) in &sources {
        let state = State::Large {
            kind: *kind,
            may_be_opened: true,
        };
        assert_eq!(world.page(*view).state, state);
        assert_eq!(world.documents.hand_over(*view), None);
    }
    for (view, _, bytes) in sources {
        world.event(Event::Load(view));
        world.all_ends();
        assert!(world.shown(view) == &bytes[..]);
        assert!(
            world
                .documents
                .hand_over(view)
                .expect("it's ready")
                .may_be_opened
        );
        world.close(view);
    }
}

/// Only its end says what an archive is. Before that, "Open with…" would be an offer to install something.
#[test]
fn a_large_archive_isnt_offered_to_be_opened_before_it_is_whole() {
    let mut world = World::new(1);
    world.has_artifact(0, ART, "holiday.zip", package(9 * MIB));
    world.has_artifact(0, "art_00000002", "letters.zip", {
        let letters = vec![9; 9 * MIB];
        crate::support::zip(&[("letters.txt", &letters)])
    });
    for (id, kind) in [
        (ART, Kind::AppPackage),
        ("art_00000002", Kind::Other(Sign::Archive)),
    ] {
        let view = world.open_artifact(0, id);
        world.all_ends();
        let large = State::Large {
            kind: Kind::Other(Sign::Archive),
            may_be_opened: false,
        };
        assert_eq!(world.page(view).state, large);
        world.event(Event::Load(view));
        world.all_ends();
        assert!(matches!(world.page(view).state, State::Ready { kind: is, .. } if is == kind));
        let other = world.documents.hand_over(view).expect("it's ready");
        assert_eq!(other.may_be_opened, kind != Kind::AppPackage);
    }
}

#[test]
fn a_picture_may_have_32_megabytes() {
    let mut world = World::new(1);
    let sum = world.has_media(0, png(6000, 4000, 9 * MIB));
    let view = world.open(media(0, &sum));
    world.all_ends();
    let picture = Kind::Picture {
        format: Format::Png,
        width: 6000,
        height: 4000,
    };
    assert!(matches!(world.page(view).state, State::Ready { kind, .. } if kind == picture));
    let sum = world.has_media(0, png(6000, 4000, 33 * MIB));
    let view = world.open(media(0, &sum));
    world.all_ends();
    let large = State::Large {
        kind: Kind::Other(Sign::Picture),
        may_be_opened: true,
    };
    assert_eq!(world.page(view).state, large);
}

#[test]
fn nothing_beyond_64_megabytes_is_loaded() {
    let mut world = World::new(1);
    world.has(0, FILE, vec![1; 64 * MIB + 1]);
    world.has_artifact(0, ART, "big", vec![1; 64 * MIB + 1]);
    world.rows(0, vec![row("m1", "[x](/work/walk.py)", vec![])]);
    world.all_ends();
    let view = world.open_file(0, FILE);
    // The check has said its size already.
    assert_eq!(
        (world.trouble(view), world.page(view).size),
        (Trouble::TooLarge, Some(64 * MIB as u64 + 1))
    );
    assert_eq!(world.work.pieces, 0);
    let view = world.open_artifact(0, ART);
    world.all_ends();
    assert_eq!(
        (world.trouble(view), world.page(view).size),
        (Trouble::TooLarge, Some(64 * MIB as u64 + 1))
    );
    assert_eq!(world.work.pieces, 0);
}

#[test]
fn a_full_storage_is_said() {
    for (mut world, size, some) in both_kinds() {
        world.has(0, FILE, text(1, size));
        let view = world.open_file(0, FILE);
        until_loaded(&mut world, view, some as u64);
        world.is_full = true;
        world.all_ends();
        assert_eq!(world.trouble(view), Trouble::NotStored);
        assert!(world.asked.is_empty() && world.disk.is_empty());
        world.is_full = false;
        world.event(Event::Again(view));
        world.all_ends();
        assert_eq!(world.shown(view), text(1, size));
    }
}

/// Android may empty the folder whenever it wants to.
#[test]
fn a_shown_document_whose_file_is_gone_is_loaded_again() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 10));
    let view = world.open_file(0, FILE);
    world.all_ends();
    for _ in 0..2 {
        let name = world.disk.keys().next().expect("a file").clone();
        world.disk.clear();
        world.lost.insert(name.clone());
        world.event(Event::FileGone(name.as_str().into()));
        world.all_ends();
        assert_eq!(world.shown(view), text(1, 10));
    }
    let name = world.disk.keys().next().expect("a file").clone();
    world.disk.clear();
    world.lost.insert(name.clone());
    world.event(Event::FileGone(name.as_str().into()));
    assert_eq!(world.trouble(view), Trouble::NotStored);
}

#[test]
fn a_page_keeps_showing_its_copy_when_the_source_is_gone() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 100));
    let view = world.open_file(0, FILE);
    world.all_ends();
    assert!(!world.page(view).source_is_gone);

    let files = &mut world.computers.get_mut(&computer(0)).unwrap().files;
    files.get_mut(FILE).unwrap().now = None;
    world.wait(MINUTE);
    world.all_ends();
    assert!(world.page(view).source_is_gone);
    assert!(!world.page(view).newer);
    assert_eq!(world.shown(view), text(1, 100));

    world.has(0, FILE, text(2, 100));
    world.wait(MINUTE);
    world.all_ends();
    assert!(!world.page(view).source_is_gone);
    assert!(world.page(view).newer);
    assert_eq!(world.shown(view), text(1, 100));
}

#[test]
fn document_failure_says_whether_another_attempt_can_help() {
    use Trouble::*;
    for (trouble, can_pass) in [
        (KeepsChanging, true),
        (Damaged, true),
        (NotStored, true),
        (NotReachable, true),
        (Refused("a_new_reason".to_owned()), true),
        (Gone, false),
        (Denied, false),
        (TooLarge, false),
        (NotOffered, false),
        (Unpaired, false),
    ] {
        assert_eq!(
            State::failed(trouble.clone()),
            State::Failed { trouble, can_pass }
        );
    }
}

#[test]
fn a_newer_version_is_said_and_shown_only_when_the_person_wants_it() {
    let mut world = World::new(1);
    world.has(0, FILE, text(1, 100));
    let view = world.open_file(0, FILE);
    world.all_ends();
    world.wait(MINUTE);
    // The question brings no bytes.
    assert_eq!(
        (world.asked.len(), world.params(0)["maxBytes"].as_u64()),
        (1, Some(0))
    );
    world.all_ends();
    assert!(!world.page(view).newer);

    world.has(0, FILE, text(2, 100));
    world.wait(MINUTE);
    world.all_ends();
    assert!(world.page(view).newer);
    assert_eq!(
        world.shown(view),
        text(1, 100),
        "the text changes under the person's eyes"
    );
    world.wait(10 * MINUTE);
    assert!(world.asked.is_empty(), "it's known already");

    world.event(Event::ShowNewer(view));
    world.all_ends();
    assert_eq!(world.shown(view), text(2, 100));
    assert!(!world.page(view).newer);
    // After a pause of the connection, it's the first question.
    world.has(0, FILE, text(3, 100));
    world.down(0);
    world.wait(10 * MINUTE);
    world.up(0);
    world.all_ends();
    assert!(world.page(view).newer);
    // The page of another link to the same file tells it, too.
    world.has(0, FILE, text(4, 100));
    let other = world.open_file(0, FILE);
    world.all_ends();
    assert!(world.page(view).newer && !world.page(other).newer);
    world.close(view);
    world.close(other);
    world.wait(10 * MINUTE);
    assert!(world.asked.is_empty());
}

#[test]
fn a_photo_that_the_phone_has_itself_is_never_loaded() {
    let mut world = World::new(1);
    let photo = png(400, 300, 1000);
    let sum = world.has_media(0, photo.clone());
    let own = Own {
        sha256: sum.as_str().into(),
        path: "/data/outbox/f1.png".into(),
        facts: Facts::read(&mut &photo[..]).expect("it can be read"),
    };
    let file = Stored::Own(own.path.clone());
    world.event(Event::Own(vec![own]));
    let view = world.open(media(0, &sum));
    let page = world.page(view);
    assert!(
        matches!(page.state, State::Ready { file: is, kind: Kind::Picture { width: 400, .. }, .. } if is == file)
    );
    assert!(world.asked.is_empty());
    assert_eq!(
        world.documents.hand_over(view).expect("it's ready").file,
        file
    );
    // The outbox has deleted it.
    world.event(Event::Own(vec![]));
    world.all_ends();
    assert_eq!(world.shown(view), photo);
}

#[test]
fn an_attachment_of_a_question_is_named_by_its_place() {
    let mut world = World::new(2);
    let source = Source::Attachment {
        computer: computer(0),
        question: "ask_00000001".into(),
        index: 2,
    };
    let view = world.open(source);
    let params = world.params(0);
    assert_eq!(
        (&params["requestID"], &params["index"]),
        (&"ask_00000001".into(), &2.into())
    );
    // Without an id of its own it's nowhere else.
    world.all_ends();
    assert_eq!((world.trouble(view), world.work.stats), (Trouble::Gone, 1));
}

#[test]
fn how_much_has_come_is_told_now_and_then() {
    let mut world = World::new(1);
    is_older(&mut world);
    world.has(0, FILE, text(1, 8 * MIB));
    let view = world.open_file(0, FILE);
    world.all_ends();
    assert_eq!(world.shown(view).len(), 8 * MIB);
    assert!(
        (20..=60).contains(&world.work.pages),
        "{} pages",
        world.work.pages
    );
}
