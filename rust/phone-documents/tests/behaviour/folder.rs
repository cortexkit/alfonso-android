//! What is kept, and what goes.

use phone_documents::*;

use crate::support::{DAY, MIB, png, sha, text};
use crate::world::{World, computer, photo, row, site};

fn art(n: usize) -> String {
    format!("art_{n:08}")
}

/// Opens and closes an artifact of so many megabytes.
fn load(world: &mut World, n: usize, megabytes: usize) {
    world.has_artifact(0, &art(n), "x.txt", text(n, megabytes * MIB));
    let view = world.open_artifact(0, &art(n));
    world.event(Event::Load(view));
    world.all_ends();
    world.close(view);
}

fn has(world: &World, n: usize) -> bool {
    let artifact = &world.computers[&computer(0)].artifacts[&art(n)];
    world.disk.contains_key(&sha(&artifact.bytes))
}

fn size(world: &World) -> usize {
    world.disk.values().map(Vec::len).sum()
}

#[test]
fn the_longest_unopened_goes_first_and_an_open_one_never() {
    let mut world = World::new(1);
    for n in 0..7 {
        load(&mut world, n, 7);
    }
    assert_eq!(size(&world), 49 * MIB);
    // The first one is opened again, so it isn't the oldest any more, and the second one stays open.
    let first = world.open_artifact(0, &art(0));
    world.close(first);
    let second = world.open_artifact(0, &art(1));
    load(&mut world, 2, 7);
    load(&mut world, 7, 7);
    load(&mut world, 8, 7);
    let there: Vec<_> = (0..9).filter(|n| has(&world, *n)).collect();
    assert_eq!(there, [0, 1, 2, 5, 6, 7, 8]);
    world.close(second);
}

#[test]
fn the_order_survives_a_start_and_a_clock_that_goes_back() {
    let mut world = World::new(1);
    for n in 0..3 {
        load(&mut world, n, 7);
    }
    world.start_anew();
    world.now = 0;
    let view = world.open_artifact(0, &art(0));
    world.close(view);
    world.start_anew();
    for n in 3..8 {
        load(&mut world, n, 7);
    }
    assert!(has(&world, 0) && !has(&world, 1) && has(&world, 2));
}

#[test]
fn a_document_that_is_larger_than_the_folder_stands_there_while_its_open() {
    let mut world = World::new(1);
    load(&mut world, 0, 7);
    world.has_artifact(0, &art(1), "x.txt", text(1, 60 * MIB));
    let view = world.open_artifact(0, &art(1));
    world.all_ends();
    assert!(has(&world, 0), "it goes before anybody wants the large one");
    world.event(Event::Load(view));
    world.all_ends();
    assert_eq!(world.shown(view).len(), 60 * MIB);
    assert!(!has(&world, 0));
    world.close(view);
    assert_eq!(size(&world), 0);
}

#[test]
fn the_same_bytes_lie_there_once() {
    let mut world = World::new(2);
    let bytes = png(20, 10, 5_000);
    world.has(0, "/w/a.png", bytes.clone());
    world.has(0, "/w/b.png", bytes.clone());
    world.has(1, "/w/a.png", bytes.clone());
    world.has_artifact(1, &art(1), "x", bytes.clone());
    let views = [
        world.open_file(0, "/w/a.png"),
        world.open_file(0, "/w/b.png"),
        world.open_file(1, "/w/a.png"),
        world.open_artifact(1, &art(1)),
    ];
    world.all_ends();
    assert!(views.iter().all(|view| world.shown(*view) == bytes));
    assert_eq!((world.disk.len(), world.notes.len()), (1, 1));
    // One of the computers goes, and the other one still has it.
    for view in views {
        world.close(view);
    }
    world.paired.remove(&computer(0));
    world.event(Event::Unpaired(computer(0)));
    assert_eq!(world.disk.len(), 1);
    world.paired.remove(&computer(1));
    world.event(Event::Unpaired(computer(1)));
    assert_eq!((world.disk.len(), world.notes.len()), (0, 0));
}

#[test]
fn everything_of_an_unpaired_computer_goes_with_it() {
    let mut world = World::new(2);
    let sum = world.has_media(0, png(20, 10, 100));
    world.has(0, "/w/a.txt", "a");
    world.has(0, "/w/big.txt", text(1, 300_000));
    world.has(1, "/w/b.txt", "b");
    world.rows(0, vec![row("m1", "[x](/w/a.txt)", vec![photo(&sum)])]);
    let gone = world.open_file(0, "/w/a.txt");
    let stays = world.open_file(1, "/w/b.txt");
    world.all_ends();
    let half = world.open_file(0, "/w/big.txt");
    world.one_ends();
    assert_eq!(world.disk.len(), 4);

    world.paired.remove(&computer(0));
    world.chats.clear();
    world.asked.clear();
    // Its chat, its pages and what is asked there end by themselves.
    let orders = world
        .documents
        .handle(Event::Unpaired(computer(0)), crate::world::at(world.now));
    let deleted = orders.iter().filter_map(|order| match order {
        Order::Delete(names) => Some(names.len()),
        _ => None,
    });
    assert_eq!(deleted.sum::<usize>(), 3);
    assert_eq!(world.documents.asking(), []);
    let trouble = |view| world.documents.page(view).expect("it's open").state;
    assert_eq!(trouble(gone), State::failed(Trouble::Unpaired));
    assert_eq!(trouble(half), State::failed(Trouble::Unpaired));
    assert!(matches!(trouble(stays), State::Ready { .. }));
}

/// The write was under way when the computer went.
#[test]
fn what_gets_its_name_after_its_computer_has_gone_goes_too() {
    let mut world = World::new(1);
    world.has(0, "/w/a.txt", "a");
    let view = world.open_file(0, "/w/a.txt");
    world.answer(0, crate::world::Fate::Good);
    world.close(view);
    world.paired.clear();
    world.event(Event::Unpaired(computer(0)));
    world.all_ends();
    assert!(world.disk.is_empty() && world.notes.is_empty());
}

#[test]
fn signing_out_leaves_nothing() {
    let mut world = World::new(1);
    let computer = world.computers.values_mut().next().expect("there");
    computer.is_older = true;
    let sum = world.has_media(0, png(20, 10, 100));
    world.has(0, "/w/a.txt", text(1, 300_000));
    world.has(0, "/w/b.txt", "b");
    world.rows(0, vec![row("m1", "[x](/w/a.txt)", vec![photo(&sum)])]);
    world.open_file(0, "/w/b.txt");
    world.all_ends();
    world.open_file(0, "/w/a.txt");
    world.one_ends();
    world.one_ends();
    // It asks for three small pieces, and the first of them is just being written.
    world.one_ends();
    world.one_ends();
    assert!(!world.disk.is_empty() && !world.asked.is_empty());
    world.views.clear();
    world.pages.clear();
    world.chats.clear();
    world.event(Event::SignedOut);
    assert!(world.disk.is_empty() && world.notes.is_empty() && world.asked.is_empty());
    // The end of the write that was under way comes afterwards.
    world.all_ends();
    assert_eq!(world.documents.wake_at(), None);
}

#[test]
fn a_start_clears_away_what_isnt_right() {
    let mut world = World::new(2);
    for (n, name) in ["whole", "short", "no note", "strange", "of another"]
        .iter()
        .enumerate()
    {
        world.has(usize::from(n == 4), &format!("/w/{n}.txt"), *name);
        world.open_file(usize::from(n == 4), &format!("/w/{n}.txt"));
    }
    world.all_ends();
    world.has(0, "/w/half.txt", text(9, 100_000));
    world.open_file(0, "/w/half.txt");
    world.one_ends();
    assert_eq!(world.disk.len(), 6);
    world.disk.insert(sha(b"short"), b"sho".to_vec());
    world.notes.remove(&sha(b"no note"));
    world
        .notes
        .insert(sha(b"strange"), Note::new(b"{".to_vec()));
    world.disk.insert("../x".into(), b"x".to_vec());
    world.notes.insert(sha(b"nothing"), Note::new(Vec::new()));
    world.paired.remove(&computer(1));
    world.start_anew();
    assert_eq!(world.disk.keys().collect::<Vec<_>>(), [&sha(b"whole")]);
    assert_eq!(world.notes.keys().collect::<Vec<_>>(), [&sha(b"whole")]);
    let view = world.open_file(0, "/w/0.txt");
    let written = world.work.written;
    world.all_ends();
    assert_eq!(
        (world.shown(view), world.work.written),
        (&b"whole"[..], written)
    );
}

/// Looking at a chat isn't a write for each picture.
#[test]
fn a_small_picture_is_noted_once_in_an_hour() {
    let mut world = World::new(1);
    let sum = world.has_media(0, png(20, 10, 100));
    let rows = vec![row("m1", "", vec![photo(&sum)])];
    world.rows(0, rows.clone());
    world.all_ends();
    for _ in 0..20 {
        world.rows(0, vec![]);
        world.rows(0, rows.clone());
    }
    assert_eq!(world.work.notes, 0);
    world.wait(DAY);
    world.rows(0, vec![]);
    world.rows(0, rows);
    assert_eq!(world.work.notes, 1);
}

const HOME: &str = "/w/index.html";

/// A page with three files of four megabytes beside it.
fn has_a_page(world: &mut World, number: usize) {
    world.has(number, HOME, "<p>Numbers</p>");
    let large = ["a", "b", "c"].map(|letter| letter.repeat(4 * MIB));
    *world.site(number, HOME) = site(&[
        ("a.txt", &large[0]),
        ("b.txt", &large[1]),
        ("c.txt", &large[2]),
    ]);
}

fn draws_the_page(world: &mut World, number: usize) -> ViewId {
    let view = world.open_file(number, HOME);
    world.all_ends();
    world.show(view);
    world.all_ends();
    let page = world.drawn(view);
    assert!(page.files.all().iter().all(|file| file.is_there));
    view
}

/// Whether the list of the last page is in the folder, and how many of its files are.
fn there_is_of_the_page(world: &World) -> (bool, usize) {
    let served = world.served.last().expect("a page");
    let computers = world.computers.values();
    let mut lists = computers.filter_map(|its| its.artifacts.get(&served.manifest));
    let list = lists.next().expect("it was sealed");
    let is_there = |bytes: &[u8]| world.disk.contains_key(&sha(bytes));
    let files = served.files.iter();
    let files = files.filter(|(_, _, bytes, _)| is_there(bytes)).count();
    (is_there(&list.bytes), files)
}

/// Opening a kept page writes only that its list was used. The files are as young as the list for all that, and a list never stays
/// behind without them.
#[test]
fn a_kept_page_goes_as_a_whole_and_its_list_first() {
    let mut world = World::new(1);
    has_a_page(&mut world, 0);
    let view = draws_the_page(&mut world, 0);
    world.close(view);
    for n in 0..5 {
        load(&mut world, n, 7);
    }
    // Only what is on the storage counts from here on, before the opening and after it.
    world.start_anew();
    let view = draws_the_page(&mut world, 0);
    world.close(view);
    world.start_anew();
    assert_eq!(there_is_of_the_page(&world), (true, 4));
    for n in 5..10 {
        load(&mut world, n, 7);
        assert!(!has(&world, n - 5), "{n}: the page was used after it");
        assert_eq!(there_is_of_the_page(&world), (true, 4), "{n}");
    }
    // Now the page is the oldest. A part of it is enough to make room, and the list is in that part.
    load(&mut world, 10, 7);
    let (has_its_list, files) = there_is_of_the_page(&world);
    assert!(!has_its_list && files > 0, "{files} files are there");

    // So the next opening asks for the list like the first one, and draws all of it.
    let pieces = world.work.pieces;
    let view = draws_the_page(&mut world, 0);
    assert!(world.work.pieces > pieces);
    world.close(view);
    assert_eq!(there_is_of_the_page(&world), (true, 4));
}

/// The same bytes lie there once. When the page was opened from another computer, too, they are also that one's.
#[test]
fn the_files_of_a_page_belong_to_each_computer_where_it_was_opened() {
    let mut world = World::new(2);
    for number in 0..2 {
        has_a_page(&mut world, number);
        let view = draws_the_page(&mut world, number);
        world.close(view);
    }
    world.paired.retain(|key| *key != computer(0));
    world.event(Event::Unpaired(computer(0)));
    world.start_anew();
    assert_eq!(there_is_of_the_page(&world), (true, 4));
}

#[test]
fn clearing_leaves_what_somebody_looks_at_and_what_is_coming() {
    let mut world = World::new(1);
    let sum = world.has_media(0, png(20, 10, 100));
    for n in 0..3 {
        load(&mut world, n, 1);
    }
    world.has(0, "/w/open.html", "<p>open</p>");
    *world.site(0, "/w/open.html") = site(&[("a.js", "a"), ("b.js", "b")]);
    let open = world.open_file(0, "/w/open.html");
    world.show(open);
    world.has(0, "/w/passed.html", "<p>passed</p>");
    *world.site(0, "/w/passed.html") = site(&[("a.js", "a"), ("c.js", "c")]);
    let passed = world.open_file(0, "/w/passed.html");
    world.show(passed);
    world.all_ends();
    world.event(Event::RunFully(passed));
    world.close(passed);
    world.rows(0, vec![row("m1", "", vec![photo(&sum)])]);
    world.all_ends();
    world.has(0, "/w/large.txt", text(7, 300_000));
    let coming = world.open_file(0, "/w/large.txt");
    world.one_ends();
    let on_the_row = |world: &World| match world.small(0, "m1", &photo(&sum)).shows {
        Shows::Picture(Stored::Folder(name)) => world.disk.contains_key(&*name),
        other => panic!("{other:?}"),
    };
    assert!(on_the_row(&world));

    world.event(Event::Clear);
    assert!((0..3).all(|n| !has(&world, n)));
    for beside in ["a", "b"] {
        assert!(world.disk.contains_key(&sha(beside.as_bytes())), "{beside}");
    }
    assert!(!world.disk.contains_key(&sha(b"c")));
    assert!(on_the_row(&world));
    world.all_ends();
    assert_eq!(world.shown(coming), &text(7, 300_000)[..]);
    let files = world.drawn(open).files;
    for file in files.all() {
        world.needs(open, file.number);
    }
    assert!(world.got.iter().all(|(_, _, stored)| stored.is_some()));

    // What the person has allowed isn't a file that can be loaded again.
    let passed = world.open_file(0, "/w/passed.html");
    world.show(passed);
    world.all_ends();
    assert!(world.drawn(passed).runs_fully);
}
