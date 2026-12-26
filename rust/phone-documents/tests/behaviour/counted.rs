//! How much work there is. Counted, because a time says nothing about the phone.

use phone_documents::{Row, State};

use crate::support::{KIB, MIB, png, text};
use crate::world::{Work, World, photo, row, sent, site};

/// What was done since `before`.
fn since(before: Work, world: &World) -> Work {
    let after = world.work;
    Work {
        statuses: after.statuses - before.statuses,
        stats: after.stats - before.stats,
        pieces: after.pieces - before.pieces,
        small: after.small - before.small,
        links: after.links - before.links,
        bundles: after.bundles - before.bundles,
        writes: after.writes - before.writes,
        written: after.written - before.written,
        notes: after.notes - before.notes,
        pages: after.pages - before.pages,
        rows: after.rows - before.rows,
        held: after.held,
    }
}

#[test]
fn a_file_of_8_megabytes() {
    let mut world = World::new(1);
    world.has(0, "/w/big.rs", text(1, 8 * MIB));
    let view = world.open_file(0, "/w/big.rs");
    world.all_ends();
    assert_eq!(world.shown(view).len(), 8 * MIB);
    let work = world.work;
    // The first 32 KB, seven whole megabytes, and the rest of the eighth.
    assert_eq!((work.pieces, work.writes, work.written), (9, 9, 8 * MIB));
    assert_eq!(work.held, 0);
}

#[test]
fn a_file_of_8_megabytes_from_an_older_computer() {
    let mut world = World::new(1);
    let computer = world.computers.values_mut().next().expect("there");
    computer.is_older = true;
    world.has(0, "/w/big.rs", text(1, 8 * MIB));
    let view = world.open_file(0, "/w/big.rs");
    // The network is faster than the storage, which is the worst case for the memory.
    while !matches!(world.page(view).state, State::Ready { .. }) {
        if world.asked.is_empty() {
            world.one_ends();
        } else {
            world.answer(world.asked.len() - 1, crate::world::Fate::Good);
        }
    }
    let work = world.work;
    assert_eq!(
        (work.pieces, work.writes, work.written),
        (257, 256, 8 * MIB),
        "and one question that it doesn't know"
    );
    assert_eq!(
        work.held,
        64 * KIB as u64,
        "bytes in memory beside the one that is written"
    );
    assert_eq!(work.pages, 45);
    // Once more: one question, and no byte.
    world.close(view);
    let before = world.work;
    let view = world.open_file(0, "/w/big.rs");
    world.all_ends();
    assert_eq!(world.shown(view).len(), 8 * MIB);
    let again = since(before, &world);
    assert_eq!((again.pieces, again.written, again.notes), (1, 0, 1));
}

#[test]
fn an_artifact_of_8_megabytes() {
    let mut world = World::new(1);
    world.has_artifact(0, "art_00000001", "big", text(1, 8 * MIB));
    let view = world.open_artifact(0, "art_00000001");
    world.all_ends();
    let work = world.work;
    assert_eq!(
        (work.stats, work.pieces, work.writes, work.written),
        (1, 8, 8, 8 * MIB)
    );
    assert_eq!(
        work.held, 0,
        "bytes in memory beside the one that is written"
    );
    world.close(view);
    let before = world.work;
    world.open_artifact(0, "art_00000001");
    let again = since(before, &world);
    assert_eq!(
        (again.stats, again.pieces, again.written, again.notes),
        (0, 0, 0, 1)
    );
}

/// A kept page is two notes, however many files it has: one for the text that was opened and one for the list of the page.
#[test]
fn a_kept_page_of_40_files() {
    let mut world = World::new(1);
    let home = "/w/index.html";
    world.has(0, home, "<p>Numbers</p>");
    let files: Vec<_> = (0..39)
        .map(|n| (format!("{n}.js"), format!("draw({n})")))
        .collect();
    let files: Vec<_> = files
        .iter()
        .map(|(path, text)| (&**path, &**text))
        .collect();
    *world.site(0, home) = site(&files);
    let opens = |world: &mut World| {
        let before = world.work;
        let view = world.open_file(0, home);
        world.all_ends();
        world.show(view);
        world.all_ends();
        let page = world.drawn(view);
        assert_eq!(page.files.all().len(), 40);
        assert!(page.files.all().iter().all(|file| file.is_there));
        world.close(view);
        since(before, world)
    };
    let first = opens(&mut world);
    // The text, the list and the 39 others are written, each together with its note. Two more notes say what the list lists, and that
    // the text is a file of the page, too.
    assert_eq!((first.writes, first.notes), (41, 2));
    for starts_anew in [false, true] {
        if starts_anew {
            world.start_anew();
        }
        let again = opens(&mut world);
        assert_eq!((again.writes, again.notes), (0, 2), "{starts_anew}");
    }
}

/// A chat of 60 rows: 40 links, two of three to files and one to an artifact, and 20 pictures, half of them from the
/// Fonso.
fn long_chat(world: &mut World) -> Vec<Row> {
    let mut rows = Vec::new();
    for n in 0..60 {
        let id = format!("m{n}");
        rows.push(match n % 3 {
            2 if n % 2 == 0 => {
                let sum = world.has_media(0, png(1280, 720, 300 * KIB + n));
                row(&id, "", vec![photo(&sum)])
            }
            2 => {
                let artifact = format!("art_1{n:07}");
                world.has_artifact(0, &artifact, "x", png(1280, 720, 330 * KIB + n));
                row(&id, "", vec![sent(&artifact, Some((330 * KIB + n) as u64))])
            }
            _ if n % 9 < 3 => {
                let artifact = format!("art_2{n:07}");
                world.has_artifact(0, &artifact, "report.md", "words");
                row(&id, &format!("[x]({artifact})"), vec![])
            }
            _ => {
                world.has(0, &format!("/w/{n}.rs"), "words");
                row(&id, &format!("[x](/w/{n}.rs:{n})"), vec![])
            }
        });
    }
    rows
}

/// The rows on a screen that begins with this one: six on it, six above and six below.
fn seen(rows: &[Row], first: usize) -> Vec<Row> {
    let mut near: Vec<_> = (rows.iter().enumerate())
        .filter(|(n, _)| (first.saturating_sub(6)..first + 12).contains(n))
        .map(|(n, row)| {
            let on_screen = (first..first + 6).contains(&n);
            (
                n.abs_diff(first + 3),
                Row {
                    on_screen,
                    ..row.clone()
                },
            )
        })
        .collect();
    near.sort_by_key(|(far, row)| (!row.on_screen, *far));
    near.into_iter().map(|(_, row)| row).collect()
}

#[test]
fn a_chat_with_40_links_and_20_pictures_there_and_back() {
    let mut world = World::new(1);
    let rows = long_chat(&mut world);
    let links = rows.iter().map(|row| row.links.len()).sum::<usize>();
    let pictures = rows.iter().map(|row| row.pictures.len()).sum::<usize>();
    assert_eq!((links, pictures), (40, 20));
    let steps: Vec<_> = (0..=54).collect();
    for first in &steps {
        world.rows(0, seen(&rows, *first));
        // The person is quicker than the network.
        world.one_ends();
        world.one_ends();
        world.one_ends();
    }
    world.all_ends();
    let there = world.work;
    // Each artifact and each picture once. Files that come up together are asked about together.
    assert_eq!((there.stats, there.small), (14 + 10, 20), "{there:?}");
    assert!(there.statuses <= 24, "{there:?}");
    assert_eq!(there.notes, 0);
    // A picture of the Fonso comes whole, because this computer doesn't make it smaller.
    assert_eq!(there.pieces, 10);
    assert!(there.written < 10 * 331 * KIB + 10 * 61_000);
    assert!(there.rows <= 60, "{there:?}");
    for first in steps.iter().rev() {
        world.rows(0, seen(&rows, *first));
        world.one_ends();
    }
    world.all_ends();
    let back = since(there, &world);
    let nothing = Work {
        held: back.held,
        ..Work::default()
    };
    assert_eq!(back, nothing, "the way back costs something");
}

#[test]
fn the_same_rows_once_more_are_nothing() {
    let mut world = World::new(1);
    let rows = seen(&long_chat(&mut world), 20);
    world.rows(0, rows.clone());
    world.all_ends();
    let before = world.work;
    world.rows(0, rows);
    world.event(phone_documents::Event::Tick);
    assert_eq!(
        since(before, &world),
        Work {
            held: before.held,
            ..Work::default()
        }
    );
    assert_eq!(world.documents.wake_at(), None);
}
