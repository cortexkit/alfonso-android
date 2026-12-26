//! PDFs and videos, which the app shows itself.

use phone_documents::*;

use crate::support::{KIB, MIB, MINUTE, SECOND, package, png, sha};
use crate::world::{Fate, World, chat, computer};

const ART: &str = "art_00000001";

/// So many bytes of a film, each piece different from the others.
fn film(bytes: usize) -> Vec<u8> {
    let mut film = b"\0\0\0\x20ftypisom\0\0\x02\0isomiso2avc1mp41".to_vec();
    film.extend((film.len()..bytes.max(film.len())).map(|at| (at / 1_000 % 251) as u8));
    film
}

fn has_video(world: &mut World, bytes: Vec<u8>, mime: &str) {
    world.has_artifact(0, ART, "clip.mp4", bytes);
    let artifacts = &mut world
        .computers
        .get_mut(&computer(0))
        .expect("there")
        .artifacts;
    artifacts.get_mut(ART).expect("there").mime = mime.to_owned();
}

fn there(world: &World, view: ViewId) -> Vec<(u64, u64)> {
    match world.page(view).state {
        State::Playing { there, .. } => there.iter().map(|part| (part.start, part.end)).collect(),
        other => panic!("it doesn't play: {other:?}"),
    }
}

fn is_ready_as(world: &World, view: ViewId, kind: Kind) -> bool {
    matches!(world.page(view).state, State::Ready { kind: is, .. } if is == kind)
}

const M: u64 = MIB as u64;

#[test]
fn a_pdf_comes_whole_by_itself() {
    let mut world = World::new(1);
    let mut pdf = b"%PDF-1.7\n".to_vec();
    pdf.resize(9 * MIB, 3);
    world.has(0, "/w/rules.pdf", pdf.clone());
    world.has_artifact(0, ART, "rules.pdf", pdf.clone());
    for view in [
        world.open_file(0, "/w/rules.pdf"),
        world.open_artifact(0, ART),
    ] {
        world.all_ends();
        assert!(
            is_ready_as(&world, view, Kind::Pdf),
            "{:?}",
            world.page(view).state
        );
        assert!(world.shown(view) == &pdf[..]);
        let other = world.documents.hand_over(view).expect("it's ready");
        assert_eq!((&*other.name, other.mime), ("rules.pdf", "application/pdf"));
    }
}

#[test]
fn a_video_by_its_path_or_of_the_person_comes_whole_first() {
    let mut world = World::new(1);
    let video = film(9 * MIB);
    let sum = world.has_media(0, video.clone());
    world.has(0, "/w/clip.mp4", video.clone());
    let media = Source::Media {
        chat: chat(0),
        sha256: sum.as_str().into(),
    };
    for view in [world.open_file(0, "/w/clip.mp4"), world.open(media)] {
        while !matches!(world.page(view).state, State::Ready { .. }) {
            assert_eq!(world.page(view).state, State::Loading);
            assert!(world.one_ends());
        }
        assert!(is_ready_as(&world, view, Kind::Video));
        assert!(world.shown(view) == &video[..]);
    }
}

#[test]
fn a_finished_video_plays_as_soon_as_its_size_is_known() {
    let mut world = World::new(1);
    let video = film(5 * MIB + 7);
    has_video(&mut world, video.clone(), "video/mp4");
    let view = world.open_artifact(0, ART);
    world.one_ends();
    assert_eq!(there(&world, view), []);
    assert_eq!(world.page(view).size, Some(5 * M + 7));
    let State::Playing {
        file: Stored::Folder(name),
        ..
    } = world.page(view).state
    else {
        panic!("it plays")
    };
    assert_eq!(
        world.disk[&*name].len(),
        5 * MIB + 7,
        "the file is as long as the video"
    );
    world.one_ends();
    world.one_ends();
    assert_eq!(
        (there(&world, view), world.page(view).loaded),
        (vec![(0, M)], M)
    );
    world.all_ends();
    assert!(is_ready_as(&world, view, Kind::Video));
    assert!(world.shown(view) == &video[..]);
    assert_eq!(
        (world.work.stats, world.work.pieces, world.work.written),
        (1, 6, 5 * MIB + 7)
    );
    // The second time it needs no computer.
    world.close(view);
    world.down(0);
    let view = world.open_artifact(0, ART);
    assert!(is_ready_as(&world, view, Kind::Video));
}

#[test]
fn a_video_whose_type_says_nothing_plays_after_its_first_bytes() {
    let mut world = World::new(1);
    let video = film(9 * MIB);
    has_video(&mut world, video.clone(), "application/octet-stream");
    let view = world.open_artifact(0, ART);
    world.one_ends();
    assert_eq!(world.page(view).state, State::Loading);
    world.one_ends();
    world.one_ends();
    assert_eq!(there(&world, view), [(0, 64 * KIB as u64)]);
    world.all_ends();
    assert!(world.shown(view) == &video[..]);
}

#[test]
fn what_the_player_needs_goes_first_and_the_rest_comes_behind_it() {
    let mut world = World::new(1);
    let video = film(10 * MIB);
    has_video(&mut world, video.clone(), "video/mp4");
    let view = world.open_artifact(0, ART);
    world.one_ends();
    // The list of a film's parts often stands at its end.
    world.event(Event::Needs(view, 10 * M - 5_000, 5_000));
    assert_eq!(world.asked.len(), 1);
    let next = |world: &mut World| {
        while world.asked.is_empty() {
            assert!(world.one_ends());
        }
        let params = world.params(0);
        world.one_ends();
        (
            params["offset"].as_u64().expect("a number"),
            params["length"].as_u64().expect("a number"),
        )
    };
    assert_eq!(next(&mut world), (0, M));
    // It begins at an even place, so that a little before it is there, too.
    assert_eq!(next(&mut world), (10 * M - 64 * 1024, 64 * 1024));
    world.event(Event::Needs(view, 5 * M + 100, 10));
    assert_eq!(next(&mut world), (5 * M, M));
    assert_eq!(next(&mut world), (6 * M, M));
    // Two places at once, for the picture and for the sound: each gets its turn.
    world.event(Event::Needs(view, 2 * M, 10));
    world.event(Event::Needs(view, 8 * M, 10));
    assert_eq!(next(&mut world).0, 8 * M);
    assert_eq!(next(&mut world).0, 2 * M);
    assert_eq!(next(&mut world).0, 9 * M);
    // What is there already changes nothing but where the rest comes from.
    world.event(Event::Needs(view, 0, 10));
    world.event(Event::Needs(view, 11 * M, 10));
    world.event(Event::Needs(view, u64::MAX, u64::MAX));
    world.all_ends();
    assert!(world.shown(view) == &video[..]);
    assert_eq!(world.work.written, 10 * MIB, "something came twice");
}

#[test]
fn a_video_that_isnt_right_ends() {
    let mut world = World::new(1);
    has_video(&mut world, film(2 * MIB), "video/mp4");
    let view = world.open_artifact(0, ART);
    world.one_ends();
    let asked = world.asked.remove(0);
    let mut wrong = film(MIB);
    wrong[500_000] ^= 1;
    // The world would notice it before the crate can, so it isn't asked until the end.
    for order in world.documents.handle(
        Event::Answered(asked.ask, Some(Answer::Body(wrong.clone()))),
        crate::world::at(0),
    ) {
        let Order::Write(write) = order else { continue };
        world.disk.values_mut().next().expect("the video")[..MIB].copy_from_slice(&write.bytes);
        world
            .documents
            .handle(Event::Stored(write.number, true), crate::world::at(0));
    }
    let ask = world.documents.asking()[0];
    let rest = film(2 * MIB)[MIB..].to_vec();
    let mut orders = world.documents.handle(
        Event::Answered(ask, Some(Answer::Body(rest))),
        crate::world::at(0),
    );
    let Order::Write(write) = orders.remove(0) else {
        panic!("it's written")
    };
    let orders = world
        .documents
        .handle(Event::Stored(write.number, true), crate::world::at(0));
    let Some(Order::Look(look, _)) = orders.iter().find(|order| matches!(order, Order::Look(..)))
    else {
        panic!("it's looked at: {orders:?}")
    };
    let seen = Seen::read(&mut &[wrong, film(2 * MIB)[MIB..].to_vec()].concat()[..])
        .expect("it can be read");
    let orders = world
        .documents
        .handle(Event::Looked(*look, Some(seen)), crate::world::at(0));
    assert!(
        orders
            .iter()
            .any(|order| matches!(order, Order::Delete(names) if names.len() == 1))
    );
    assert!(
        !orders
            .iter()
            .any(|order| matches!(order, Order::Keep { .. } | Order::Ask { .. }))
    );
    let state = world.documents.page(view).expect("it's open").state;
    assert_eq!(state, State::failed(Trouble::Damaged));
}

#[test]
fn what_is_there_of_a_video_can_be_watched_without_the_computer() {
    let mut world = World::new(1);
    let video = film(5 * MIB);
    has_video(&mut world, video.clone(), "video/mp4");
    let view = world.open_artifact(0, ART);
    while world.page(view).loaded < 2 * M {
        world.one_ends();
    }
    world.down(0);
    world.wait(20 * SECOND);
    assert_eq!(there(&world, view), [(0, 2 * M)]);
    assert!(matches!(
        world.page(view).state,
        State::Playing { is_stuck: true, .. }
    ));
    world.wait(10 * MINUTE);
    world.up(0);
    assert!(matches!(
        world.page(view).state,
        State::Playing {
            is_stuck: false,
            ..
        }
    ));
    world.all_ends();
    assert!(world.shown(view) == &video[..]);
    assert_eq!(world.work.written, 5 * MIB);
}

#[test]
fn a_lost_piece_of_a_video_comes_again_smaller() {
    let mut world = World::new(1);
    let video = film(3 * MIB);
    has_video(&mut world, video.clone(), "video/mp4");
    let view = world.open_artifact(0, ART);
    world.one_ends();
    world.answer(0, Fate::Lost);
    world.wait(2 * SECOND);
    assert_eq!(
        (
            world.params(0)["offset"].as_u64(),
            world.params(0)["length"].as_u64()
        ),
        (Some(0), Some(M / 2))
    );
    world.all_ends();
    assert!(world.shown(view) == &video[..]);
}

#[test]
fn a_video_that_is_still_being_written_isnt_loaded() {
    for (mime, pieces) in [("video/mp4", 0), ("application/octet-stream", 1)] {
        let mut world = World::new(1);
        has_video(&mut world, film(9 * MIB), mime);
        let sealed = |world: &mut World, is_sealed| {
            let artifacts = &mut world
                .computers
                .get_mut(&computer(0))
                .expect("there")
                .artifacts;
            artifacts.get_mut(ART).expect("there").is_sealed = is_sealed;
        };
        sealed(&mut world, false);
        let view = world.open_artifact(0, ART);
        world.all_ends();
        assert_eq!(world.page(view).state, State::BeingWritten);
        assert_eq!(world.work.pieces, pieces);
        assert!(world.disk.is_empty());
        world.wait(MINUTE);
        assert_eq!(world.work.stats, 1);
        sealed(&mut world, true);
        world.event(Event::Again(view));
        world.all_ends();
        assert!(is_ready_as(&world, view, Kind::Video));
    }
}

#[test]
fn a_large_video_needs_twice_its_size() {
    let mut world = World::new(1);
    has_video(&mut world, film(100 * MIB), "video/mp4");
    let trouble = |world: &mut World| {
        let view = world.open_artifact(0, ART);
        world.one_ends();
        let state = world.page(view).state;
        world.close(view);
        state
    };
    assert_eq!(trouble(&mut world), State::failed(Trouble::NotStored));
    world.event(Event::Free(200 * M - 1));
    assert_eq!(trouble(&mut world), State::failed(Trouble::NotStored));
    world.event(Event::Free(200 * M));
    let view = world.open_artifact(0, ART);
    world.all_ends();
    assert!(is_ready_as(&world, view, Kind::Video));
    // It's larger than the folder, so it goes with its page.
    world.close(view);
    assert!(world.disk.is_empty());

    world.event(Event::Free(10_000 * M));
    has_video(&mut world, film(256 * MIB + 1), "video/mp4");
    assert_eq!(trouble(&mut world), State::failed(Trouble::TooLarge));
}

#[test]
fn a_closed_video_leaves_nothing() {
    let mut world = World::new(1);
    has_video(&mut world, film(5 * MIB), "video/mp4");
    // Closed after each number of steps, also while it's being looked at.
    let mut steps = 0;
    loop {
        let view = world.open_artifact(0, ART);
        for _ in 0..steps {
            world.one_ends();
        }
        let was_ready = matches!(world.page(view).state, State::Ready { .. });
        let was_whole = !world.written.is_empty() && world.disk.contains_key(&sha(&film(5 * MIB)));
        world.close(view);
        assert!(world.asked.is_empty());
        assert_eq!(
            world.disk.is_empty(),
            !was_ready && !was_whole,
            "after {steps} steps"
        );
        if was_ready || was_whole {
            break;
        }
        world.all_ends();
        steps += 1;
    }
    assert!(steps >= 12);
}

/// The type says video, and the first bytes say what it is.
#[test]
fn what_only_calls_itself_a_video_doesnt_play() {
    for (bytes, kind) in [
        (
            png(20, 10, 3 * MIB),
            Kind::Picture {
                format: Format::Png,
                width: 20,
                height: 10,
            },
        ),
        (b"words".to_vec(), Kind::Text),
        (package(10), Kind::AppPackage),
    ] {
        let mut world = World::new(1);
        has_video(&mut world, bytes.clone(), "video/mp4");
        let view = world.open_artifact(0, ART);
        world.all_ends();
        assert!(
            is_ready_as(&world, view, kind),
            "{:?}",
            world.page(view).state
        );
        assert!(world.shown(view) == &bytes[..]);
        assert_eq!(world.disk.len(), 1);
    }
    // One that is too large for everything but a video ends with its first piece.
    let mut world = World::new(1);
    world.event(Event::Free(1_000 * M));
    for mime in ["video/mp4", "application/octet-stream"] {
        has_video(&mut world, vec![b'a'; 65 * MIB], mime);
        let view = world.open_artifact(0, ART);
        world.all_ends();
        assert_eq!(world.trouble(view), Trouble::TooLarge);
        assert!(world.disk.is_empty());
    }
    assert_eq!(world.work.pieces, 2);
}

#[test]
fn a_video_whose_file_vanishes_is_loaded_again() {
    let mut world = World::new(1);
    let video = film(3 * MIB);
    has_video(&mut world, video.clone(), "video/mp4");
    let view = world.open_artifact(0, ART);
    for _ in 0..4 {
        world.one_ends();
    }
    let State::Playing {
        file: Stored::Folder(name),
        ..
    } = world.page(view).state
    else {
        panic!("it plays")
    };
    world.event(Event::FileGone(name));
    world.all_ends();
    assert!(world.shown(view) == &video[..]);
}
