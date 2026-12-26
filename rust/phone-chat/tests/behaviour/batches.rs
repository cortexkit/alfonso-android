//! What a batch holds, in which order, and what is held in memory.

use alfonso_chat::chat_levels::Level;
use phone_chat::{Aim, Change, Edge, Event, Says};

use crate::phone::{PAGE, STUDIO, address, text};
use crate::reading::with;
use crate::world::World;
use phone_chat::fakes::{BEGAN, Chat, Computer};

fn keys(changes: &[Change]) -> Vec<String> {
    let key = |change: &Change| match change {
        Change::Put { row, .. } | Change::Replace { row } => row.key.to_string(),
        Change::Remove { key } | Change::Words { key, .. } | Change::Typed { key, .. } => {
            key.to_string()
        }
        Change::Beside { row } => row.key.to_string(),
    };
    changes.iter().map(key).collect()
}

#[test]
fn a_page_comes_in_batches_the_rows_near_the_reader_first() {
    let mut world = with(900);
    world.open(Aim::Usual);
    world.run(1_000);
    while world.phone.chats.entries() < 830 {
        world.sees(0, 10, false);
        world.run(1_000);
    }
    let rows = world.phone.screen.rows.clone();
    world.sees(300, 310, false);
    world.give(Event::Lost(PAGE.into()));
    let mut sizes = Vec::new();
    while let Some(batch) = world.phone.fetch_one() {
        sizes.push(batch.changes.len());
        assert_eq!(batch.is_new, sizes.len() == 1);
        assert_eq!(batch.has_more, sizes.iter().sum::<usize>() < rows.len());
        if sizes.len() == 1 {
            let keys = keys(&batch.changes);
            assert!(
                rows[300..=310]
                    .iter()
                    .all(|row| keys.contains(&row.key.to_string()))
            );
            assert_eq!(keys[0], *rows[300 - 24].key, "as many above as below");
        }
    }
    assert_eq!(sizes[..4], [60, 200, 200, 200]);
    assert_eq!(world.phone.screen.rows, rows);
}

#[test]
fn a_stretch_has_the_moment_of_its_first_part() {
    let mut chat = Chat::new("ses", "one");
    chat.person("Read the notes.");
    chat.call("first.txt");
    chat.store_step();
    chat.call("second.txt");
    chat.rest();
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    world.give(Event::Open {
        page: PAGE.into(),
        at: Some(address(STUDIO, &key)),
        level: Level::Activity,
        aim: Aim::Usual,
    });
    world.run(1_000);

    let rows = &world.phone.screen.rows;
    assert_eq!(rows[0].at, Some(BEGAN + 60_000));
    let line = rows
        .iter()
        .find(|row| matches!(row.says, Says::Stretch(_)))
        .expect("a stretch of the two calls");
    assert_eq!(line.at, Some(BEGAN + 120_000));
    world.give(Event::Folds {
        page: PAGE.into(),
        key: line.key.clone(),
        open: true,
    });
    world.phone.fetch();
    let calls = world
        .phone
        .screen
        .rows
        .iter()
        .filter(|row| matches!(row.says, Says::Call(_)));
    assert_eq!(
        calls.map(|row| row.at).collect::<Vec<_>>(),
        [Some(BEGAN + 120_000), Some(BEGAN + 180_000),]
    );
}

#[test]
fn a_stretch_that_closes_costs_keys_and_its_line_keeps_its_place() {
    let mut chat = Chat::new("ses", "one");
    chat.person("w1");
    for nth in 0..400 {
        chat.call(&format!("{nth}.rs"));
    }
    chat.rest();
    chat.person("w2");
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    world.give(Event::Open {
        page: PAGE.into(),
        at: Some(address(STUDIO, &key)),
        level: Level::Activity,
        aim: Aim::Usual,
    });
    world.run(1_000);
    while world.phone.screen.facts.above != Edge::Whole {
        let last = world.phone.screen.rows.len() - 1;
        world.sees(0, last, true);
        world.run(1_000);
    }
    let line = world
        .phone
        .screen
        .rows
        .iter()
        .find(|row| matches!(row.says, Says::Stretch(_)))
        .unwrap();
    let line = line.key.clone();
    let closed = world.phone.text();
    world.give(Event::Folds {
        page: PAGE.into(),
        key: line.clone(),
        open: true,
    });
    world.phone.fetch();
    assert_eq!(world.phone.text().len(), closed.len() + 400);
    world.give(Event::Folds {
        page: PAGE.into(),
        key: line,
        open: false,
    });
    let batch = world.phone.fetch_one().unwrap();
    assert!(!batch.has_more, "it's one batch");
    let removed = batch
        .changes
        .iter()
        .filter(|change| matches!(change, Change::Remove { .. }));
    assert_eq!((removed.count(), batch.changes.len()), (400, 401));
    assert_eq!(world.phone.text(), closed);
}

#[test]
fn a_line_that_goes_on_under_another_name_says_which_one_it_was() {
    let mut chat = Chat::new("ses", "one");
    chat.person("w1");
    for nth in 0..200 {
        chat.call(&format!("{nth}.rs"));
        chat.store_step();
        chat.end_call();
    }
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    world.give(Event::Open {
        page: PAGE.into(),
        at: Some(address(STUDIO, &key)),
        level: Level::Activity,
        aim: Aim::Usual,
    });
    world.run(1_000);
    for _ in 0..2 {
        world.sees(0, 8, false);
        world.run(1_000);
    }
    let all = world
        .phone
        .screen
        .batches
        .iter()
        .flat_map(|batch| &batch.changes);
    let lines: Vec<(String, Option<String>)> = all
        .filter_map(|change| match change {
            Change::Put { row, was, .. } if matches!(row.says, Says::Stretch(_)) => {
                Some((row.key.to_string(), was.as_ref().map(ToString::to_string)))
            }
            _ => None,
        })
        .collect();
    assert!(
        lines.len() >= 2,
        "older pages make the stretch longer: {lines:?}"
    );
    assert_eq!(lines[0].1, None);
    for pair in lines.windows(2) {
        assert_eq!(pair[1].1.as_ref(), Some(&pair[0].0));
    }
}

/// The line gets another name twice before the screen has time for it. Then the screen still has the first one, and has to
/// hear that this one is gone.
#[test]
fn a_line_that_changes_its_name_twice_at_once_takes_the_place_of_the_one_on_the_screen() {
    let mut chat = Chat::new("ses", "one");
    chat.person("w1");
    for nth in 0..200 {
        chat.call(&format!("{nth}.rs"));
        chat.store_step();
        chat.end_call();
    }
    let mut world = World::new(Computer::with(chat));
    let key = world.studio().chat().key.clone();
    world.give(Event::Open {
        page: PAGE.into(),
        at: Some(address(STUDIO, &key)),
        level: Level::Activity,
        aim: Aim::Usual,
    });
    world.run(1_000);
    let first = world.phone.screen.rows[0].key.clone();
    let batches = world.phone.screen.batches.len();
    world.phone.is_slow = Some(Box::new(|| Some(0)));
    for _ in 0..3 {
        world.sees(0, 0, false);
        world.pass(1_000);
    }
    world.phone.is_slow = None;
    world.phone.look();
    let late = &world.phone.screen.batches[batches..];
    let places: Vec<Option<&str>> = late
        .iter()
        .flat_map(|batch| &batch.changes)
        .filter_map(|change| match change {
            Change::Put { row, was, .. } if matches!(row.says, Says::Stretch(_)) => {
                Some(was.as_deref())
            }
            _ => None,
        })
        .collect();
    assert_eq!(places, [Some(&*first)]);
}

#[test]
fn a_text_that_is_longer_than_a_batch_comes_in_parts() {
    let long = "Zwölf Boxkämpfer 🥊 jagen. ".repeat(20_000);
    let mut chat = Chat::new("ses", "one");
    chat.person("w1");
    let id = chat.person(&long);
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.run(2_000);
    assert_eq!(text(&world.phone.screen.rows[1]), long.trim());
    let parts = world.phone.screen.batches.iter().filter(|batch| {
        batch
            .changes
            .iter()
            .any(|change| crate::phone::weight(change) > 100_000)
    });
    assert!(parts.count() >= 2);
    assert_eq!(
        world
            .phone
            .chats
            .message_of(&world.phone.screen.rows[1].key),
        Some(id.as_str())
    );
}

#[test]
fn a_slow_screen_gets_all_new_words_at_once_with_the_moment_of_the_first() {
    let mut world = with(2);
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w3"));
    world.write(|chat| chat.words("Äh, "));
    world.run(2_000);
    world.phone.is_slow = Some(Box::new(|| Some(0)));
    let began = world.phone.now.display;
    let key = world.phone.screen.rows[3].key.clone();
    for chunk in ["one ", "two ", "three "] {
        world.write(|chat| chat.words(chunk));
        // The screen fetches everything after this, so only the clock may move.
        world.pass(200);
    }
    world.pass(1_000);
    let batch = world.phone.fetch_one().unwrap();
    let [
        Change::Words {
            key: named,
            changes,
            flow,
        },
    ] = &batch.changes[..]
    else {
        panic!("one change of words: {:?}", batch.changes);
    };
    let [phone_words::Change::Words { from, words, .. }] = &changes[..] else {
        panic!("one step in one text: {changes:?}");
    };
    assert_eq!((named, *from, words.trim()), (&key, 4, "one two three"));
    assert!(flow.grows);
    let fresh = flow.fresh.expect("words that are new");
    assert_eq!(fresh.from, 4);
    assert!((began..began + 400).contains(&fresh.since), "{fresh:?}");
    assert!(world.phone.fetch_one().is_none());
}

/// However fast a Fonso writes, the screen lays out its paragraph no more than thirty times in a second.
#[test]
fn a_fast_model_makes_no_more_than_thirty_batches_in_a_second() {
    let mut world = with(2);
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w3"));
    world.run(2_000);
    let batches = world.phone.screen.batches.len();
    for nth in 0..400 {
        world.write(|chat| chat.words(&format!("w{} ", nth + 4)));
        world.run(5);
    }
    let batches = world.phone.screen.batches.len() - batches;
    assert!((20..=62).contains(&batches), "{batches} in two seconds");
}

#[test]
fn a_long_chat_scrolled_through_stays_below_the_limit() {
    let mut world = with(10_000);
    world.phone.is_unchecked = true;
    world.open(Aim::Usual);
    world.run(1_000);
    let mut most = 0;
    for _ in 0..80 {
        world.sees(0, 10, false);
        world.run(1_000);
        most = most.max(world.phone.chats.entries());
    }
    // An answer can have two hundred entries, and what is too much goes after it.
    assert!((900..=1_200).contains(&most), "{most}");
    let text = world.phone.text();
    let numbers: Vec<usize> = (text.iter())
        .filter_map(|line| line.rsplit_once('w')?.1.parse().ok())
        .collect();
    assert_eq!(numbers.len(), text.len());
    let whole: Vec<usize> = (numbers[0]..numbers[0] + numbers.len()).collect();
    assert_eq!(numbers, whole, "one stretch without a hole");
    assert!(numbers[0] < 9_000, "the reader isn't stopped by the limit");
    assert_eq!(world.phone.screen.facts.below, Edge::More);
    world.give(Event::ToEnd(PAGE.into()));
    world.run(1_000);
    assert_eq!(world.phone.text().last().unwrap(), "said: w10000");
}

/// It begins with a short chat, because the toy computer makes its whole list anew for each message.
#[test]
fn a_chat_that_grows_all_day_stays_below_the_limit() {
    let mut world = with(200);
    world.phone.is_unchecked = true;
    world.open(Aim::Usual);
    world.run(1_000);
    let mut most = 0;
    for nth in 0..1_200 {
        world.write(|chat| chat.person(&format!("x{nth}")));
        world.run(200);
        most = most.max(world.phone.chats.entries());
    }
    // They come one by one, so there's never more than what is held.
    assert_eq!(most, 1_000);
    let text = world.phone.text();
    assert!(
        text.iter().any(|line| line == "person: x1199"),
        "the newest is there"
    );
}
