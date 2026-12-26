//! The small pictures of a chat.

use phone_documents::*;

use crate::support::{KIB, MIB, MINUTE, SECOND, png, sha, text};
use crate::world::{Fate, World, chat, computer, photo, row, sent};

const ART: &str = "art_00000001";

/// A chat with so many photos, one in each row.
fn photos(world: &mut World, count: usize) -> Vec<Row> {
    let one = |n: usize| {
        let sum = world.has_media(0, png(1280, 720, 1000 + n));
        row(&format!("m{n}"), "", vec![photo(&sum)])
    };
    (0..count).map(one).collect()
}

fn small(world: &World, row: &Row) -> Small {
    world.small(0, &row.id, &row.pictures[0])
}

fn is_there(world: &World, row: &Row) -> bool {
    matches!(small(world, row).shows, Shows::Picture(_))
}

#[test]
fn two_come_at_once_the_nearest_first() {
    let mut world = World::new(1);
    let rows = photos(&mut world, 5);
    world.rows(0, rows.clone());
    let asked: Vec<_> = (0..world.asked.len())
        .map(|at| world.params(at)["sha256"].clone())
        .collect();
    let key = |row: &Row| match &row.pictures[0].key {
        PictureKey::Checksum(sum) => sum.to_string(),
        PictureKey::Sent { .. } => unreachable!(),
    };
    assert_eq!(asked, [key(&rows[0]), key(&rows[1])]);
    assert_eq!(world.asked[0].rank, Rank::Small);
    world.all_ends();
    assert!(rows.iter().all(|row| is_there(&world, row)));
    assert_eq!((world.work.small, world.work.rows), (5, 5));
}

#[test]
fn a_row_that_has_left_gives_its_place_up() {
    let mut world = World::new(1);
    let rows = photos(&mut world, 8);
    world.rows(0, rows[..5].to_vec());
    world.rows(0, rows[5..].to_vec());
    world.all_ends();
    // The two that were on their way came to their end, and are there when the row comes back.
    assert_eq!(world.work.small, 2 + 3);
    world.rows(0, rows[..2].to_vec());
    assert!(is_there(&world, &rows[0]) && is_there(&world, &rows[1]));
    assert_eq!(world.work.small, 5);
}

#[test]
fn a_kept_one_needs_no_computer() {
    let mut world = World::new(1);
    let rows = photos(&mut world, 2);
    world.rows(0, rows.clone());
    world.all_ends();
    world.down(0);
    world.start_anew();
    world.rows(0, rows.clone());
    assert!(rows.iter().all(|row| is_there(&world, row)));
    assert_eq!(world.work.small, 2);
}

#[test]
fn what_isnt_there_is_said_and_not_asked_for_again() {
    for code in [
        "unknown_media",
        "media_not_image",
        "unsupported",
        "media_too_large_to_thumb",
    ] {
        let mut world = World::new(1);
        let rows = photos(&mut world, 1);
        world.rows(0, rows.clone());
        let asked = world.asked.remove(0);
        world.event(Event::Answered(
            asked.ask,
            Some(Answer::Refused(code.into())),
        ));
        assert_eq!(small(&world, &rows[0]).shows, Shows::NotThere, "{code}");
        world.wait(60 * MINUTE);
        world.up(0);
        world.rows(0, vec![]);
        world.rows(0, rows.clone());
        assert_eq!(world.work.small, 1, "{code}");
        // A tap can still open the picture itself.
        let PictureKey::Checksum(sum) = &rows[0].pictures[0].key else {
            unreachable!()
        };
        let view = world.open(Source::Media {
            chat: chat(0),
            sha256: sum.clone(),
        });
        world.all_ends();
        assert_eq!(world.shown(view).len(), 1000);
    }
}

#[test]
fn a_computer_that_isnt_ready_says_nothing_about_a_picture() {
    let mut world = World::new(1);
    let rows = photos(&mut world, 1);
    world.rows(0, rows.clone());
    world.answer(0, Fate::NotNow);
    assert_eq!(small(&world, &rows[0]).shows, Shows::Nothing);
    world.wait(30 * SECOND);
    world.answer(0, Fate::Nonsense);
    world.up(0);
    world.all_ends();
    assert!(is_there(&world, &rows[0]));
    assert_eq!(world.work.small, 3);
}

#[test]
fn nothing_jumps_while_a_row_is_on_the_screen() {
    let mut world = World::new(1);
    let mut rows = photos(&mut world, 1);
    let mut picture = rows[0].pictures[0].clone();
    assert_eq!(small(&world, &rows[0]).shape, Shape::Of(1280, 720));
    picture.size = None;
    rows[0].pictures = [picture.clone()].into();
    world.rows(0, rows.clone());
    world.all_ends();
    assert!(is_there(&world, &rows[0]));
    assert_eq!(small(&world, &rows[0]).shape, Shape::Square);
    // A later page of the chat knows the size, and the row is still on the screen.
    picture.size = Some((1280, 720));
    rows[0].pictures = [picture.clone()].into();
    world.rows(0, rows.clone());
    assert_eq!(small(&world, &rows[0]).shape, Shape::Square);
    // It leaves and comes back.
    rows[0].on_screen = false;
    world.rows(0, rows.clone());
    rows[0].on_screen = true;
    world.rows(0, rows.clone());
    assert_eq!(small(&world, &rows[0]).shape, Shape::Of(1280, 720));
    // Without a size in the row, the one that came with the picture counts.
    picture.size = None;
    rows[0].pictures = [picture].into();
    world.rows(0, vec![]);
    world.rows(0, rows.clone());
    assert_eq!(small(&world, &rows[0]).shape, Shape::Of(1024, 576));
}

#[test]
fn the_longest_side_is_as_long_as_it_should_be() {
    for (width, height, place) in [
        (1280, 720, (180, 101)),
        (720, 1280, (101, 180)),
        (40, 40, (180, 180)),
        (10_000, 1, (180, 1)),
        (u32::MAX, u32::MAX, (180, 180)),
    ] {
        assert_eq!(Shape::Of(width, height).with_side(180), place);
    }
}

/// Such a computer refuses it, and the picture itself is small enough.
#[test]
fn a_sent_picture_that_cant_be_made_smaller_comes_whole() {
    let mut world = World::new(1);
    let bytes = png(1280, 720, 330 * KIB);
    world.has_artifact(0, ART, "Harbour", bytes.clone());
    let rows = vec![row("m1", "", vec![sent(ART, Some(330 * KIB as u64))])];
    world.rows(0, rows.clone());
    assert_eq!(world.params(0)["messageId"], "msg_1");
    world.all_ends();
    let Shows::Picture(Stored::Folder(name)) = small(&world, &rows[0]).shows else {
        panic!("it's there")
    };
    assert_eq!(*name, *sha(&bytes));
    // A tap has nothing to load any more.
    let pieces = world.work.pieces;
    let view = world.open_artifact(0, ART);
    assert_eq!((world.shown(view), world.work.pieces), (&bytes[..], pieces));
}

/// Its file is on the phone already, because a tap has opened it. Then nothing has to come any more, and nothing else happens either.
#[test]
fn what_was_sent_as_a_picture_and_is_none_says_so_at_once() {
    let mut world = World::new(1);
    world.has_artifact(0, ART, "Notes", text(1, 3 * KIB));
    let view = world.open_artifact(0, ART);
    world.all_ends();
    world.close(view);
    let rows = vec![row("m1", "", vec![sent(ART, None)])];
    world.rows(0, rows.clone());
    world.all_ends();
    assert_eq!(small(&world, &rows[0]).shows, Shows::NotThere);
}

#[test]
fn a_sent_picture_is_made_smaller_where_a_computer_can() {
    let mut world = World::new(1);
    world
        .computers
        .get_mut(&computer(0))
        .expect("there")
        .makes_sent_smaller = true;
    world.has_artifact(0, ART, "Harbour", png(1280, 720, 330 * KIB));
    let rows = vec![row("m1", "", vec![sent(ART, Some(330 * KIB as u64))])];
    world.rows(0, rows.clone());
    world.all_ends();
    assert!(is_there(&world, &rows[0]));
    assert_eq!((world.work.stats, world.work.pieces), (0, 0));
}

#[test]
fn a_large_sent_picture_waits_for_a_tap() {
    let mut world = World::new(1);
    let size = 2 * MIB as u64 + 1;
    world.has_artifact(0, ART, "Harbour", png(1280, 720, size as usize));
    for bytes in [Some(size), None] {
        let rows = vec![row("m1", "", vec![sent(ART, bytes)])];
        world.rows(0, rows.clone());
        world.all_ends();
        assert_eq!(small(&world, &rows[0]).shows, Shows::Large(size));
        assert_eq!(world.work.pieces, 0);
        world.leave(0);
    }
    let rows = vec![row("m1", "", vec![sent(ART, Some(size))])];
    world.rows(0, rows.clone());
    world.all_ends();
    let view = world.open_artifact(0, ART);
    world.all_ends();
    assert!(
        is_there(&world, &rows[0]),
        "it was loaded, and its place doesn't show it"
    );
    world.close(view);
    assert!(is_there(&world, &rows[0]));
}

#[test]
fn whole_pictures_count_among_the_two_and_end_with_the_chat() {
    let mut world = World::new(1);
    let mut rows = Vec::new();
    for n in 1..=5 {
        let id = format!("art_0000000{n}");
        world.has_artifact(0, &id, "x", png(1280, 720, 300 * KIB + n));
        rows.push(row(&format!("m{n}"), "", vec![sent(&id, None)]));
    }
    world.rows(0, rows.clone());
    while world.work.pieces < 3 {
        assert!(world.asked.len() <= 2, "{:?}", world.asked);
        world.one_ends();
    }
    world.leave(0);
    assert!(world.asked.is_empty());
    let half = world
        .disk
        .keys()
        .filter(|name| name.ends_with(".part"))
        .count();
    assert_eq!(half, 0);
}

#[test]
fn a_video_shows_its_poster_or_only_its_facts() {
    let mut world = World::new(1);
    let video = |sum: &str| Picture {
        is_video: true,
        ..photo(sum)
    };
    let (a, b) = (sha(b"a"), sha(b"b"));
    let rows = vec![row(
        "m1",
        "",
        vec![
            video(&a),
            video(&b),
            Picture {
                is_video: true,
                ..sent(ART, Some(9))
            },
        ],
    )];
    world.rows(0, rows.clone());
    let facts = r#""video":{"codec":"av1","durationMs":61000,"width":64,"height":32}"#;
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.encode(png(64, 32, 50));
    for body in [
        format!(
            r#"{{"result":{{{facts},"mime":"image/png","width":64,"height":32,"data":"{data}"}}}}"#
        ),
        format!(r#"{{"result":{{{facts}}}}}"#),
    ] {
        let asked = world.asked.remove(0);
        world.event(Event::Answered(
            asked.ask,
            Some(Answer::Body(body.into_bytes())),
        ));
    }
    world.all_ends();
    let known = Some(Video {
        length: Some(61_000),
        width: 64,
        height: 32,
    });
    let place = |n: usize| world.small(0, "m1", &rows[0].pictures[n]);
    assert!(matches!(place(0).shows, Shows::Picture(_)));
    assert_eq!((place(0).video, place(1).video), (known.clone(), known));
    assert_eq!(place(1).shows, Shows::NotThere);
    // The whole video isn't loaded for its place, however small it is.
    assert_eq!((place(2).shows, world.work.stats), (Shows::NotThere, 0));
}

#[test]
fn a_photo_from_this_phone_stands_there_at_once() {
    let mut world = World::new(1);
    let rows = photos(&mut world, 1);
    let PictureKey::Checksum(sum) = &rows[0].pictures[0].key else {
        unreachable!()
    };
    let own = Own {
        sha256: sum.clone(),
        path: "/data/outbox/f1.png".into(),
        facts: Facts::of(&png(1280, 720, 1000)),
    };
    world.event(Event::Own(vec![own]));
    world.rows(0, rows.clone());
    assert_eq!(
        small(&world, &rows[0]).shows,
        Shows::Picture(Stored::Own("/data/outbox/f1.png".into()))
    );
    assert!(world.asked.is_empty());
    world.event(Event::Own(vec![]));
    world.all_ends();
    assert!(matches!(
        small(&world, &rows[0]).shows,
        Shows::Picture(Stored::Folder(_))
    ));
}

#[test]
fn a_picture_whose_file_is_gone_comes_again_but_not_for_ever() {
    let mut world = World::new(1);
    let rows = photos(&mut world, 1);
    world.rows(0, rows.clone());
    world.all_ends();
    for times in 1..=4 {
        let name = world.disk.keys().next().cloned();
        let Some(name) = name else { break };
        world.disk.clear();
        world.lost.insert(name.clone());
        world.event(Event::FileGone(name.as_str().into()));
        assert!(!is_there(&world, &rows[0]));
        world.all_ends();
        assert_eq!(world.work.small, 1 + times.min(2));
    }
}

#[test]
fn a_small_picture_that_cant_be_stored_waits() {
    let mut world = World::new(1);
    let rows = photos(&mut world, 1);
    world.is_full = true;
    world.rows(0, rows.clone());
    world.all_ends();
    assert_eq!(
        (small(&world, &rows[0]).shows, world.disk.len()),
        (Shows::Nothing, 0)
    );
    world.is_full = false;
    world.wait(5 * MINUTE);
    world.all_ends();
    assert!(is_there(&world, &rows[0]));
}

#[test]
fn an_opened_picture_begins_with_its_small_one() {
    let mut world = World::new(1);
    let rows = photos(&mut world, 1);
    world.rows(0, rows.clone());
    world.all_ends();
    let Shows::Picture(small) = small(&world, &rows[0]).shows else {
        panic!("it's there")
    };
    let PictureKey::Checksum(sum) = &rows[0].pictures[0].key else {
        unreachable!()
    };
    let view = world.open(Source::Media {
        chat: chat(0),
        sha256: sum.clone(),
    });
    let page = world.page(view);
    assert_eq!((page.small, page.state), (Some(small), State::Loading));
}

#[test]
fn a_key_that_no_computer_can_know_isnt_asked_for() {
    let mut world = World::new(1);
    let rows = vec![row(
        "m1",
        "",
        vec![photo("../../x"), sent("art_../x", None)],
    )];
    world.rows(0, rows.clone());
    assert!(world.asked.is_empty());
    assert_eq!(
        world.small(0, "m1", &rows[0].pictures[0]).shows,
        Shows::NotThere
    );
    let _ = text(1, 1);
}
