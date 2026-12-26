//! What a look at a step, or for an old message, costs the network: how many calls and watches, and how many bytes come.
//!
//! The numbers stand here as they are. When one grows, somebody has to say why.

use phone_chat::{Aim, Event, Goal, Says, SearchAct, StepAct};

use crate::phone::PAGE;
use crate::world::World;
use phone_chat::fakes::{Chat, Computer, Makers};

/// A chat of a thousand messages. Every tenth has a finished command that has printed two kilobytes, and some of them say
/// "ramp".
fn long() -> World {
    let mut chat = Chat::new("ses", "one");
    for nth in 0..1_000 {
        if nth % 10 == 9 {
            chat.run("make", "foreground");
            chat.prints(&"forty letters, and with its end it's one\n".repeat(50));
            chat.store_step();
            chat.end_call();
        } else {
            let ramp = if nth % 300 == 100 {
                " and the ramp"
            } else {
                ""
            };
            chat.fill(1, || format!("Some words of the message{ramp}."));
        }
    }
    let mut world = World::new(Computer::with(chat));
    world.open(Aim::Usual);
    world.run(2_000);
    let last = world.phone.screen.rows.len() - 1;
    world.sees(last - 10, last, true);
    world.run(5_000);
    world
}

/// What was asked for and how much has come, since the last time.
#[derive(Debug, PartialEq)]
struct Cost {
    calls: usize,
    watches: usize,
    bytes: usize,
}

fn cost(world: &mut World, what: impl FnOnce(&mut World)) -> Cost {
    world.run(5_000);
    let (asked, bytes) = (world.asked.len(), world.bytes);
    what(world);
    world.run(5_000);
    let is_watch = |(operation, _): &&(String, serde_json::Value)| operation.starts_with("shells.");
    let asked = &world.asked[asked..];
    let watches = asked.iter().filter(is_watch).count();
    Cost {
        calls: asked.len() - watches,
        watches,
        bytes: world.bytes - bytes,
    }
}

fn last_call(world: &World) -> String {
    let rows = world.phone.screen.rows.iter().rev();
    let mut calls = rows.filter_map(|row| match &row.says {
        Says::Call(call) => call.call.clone(),
        _ => None,
    });
    calls.next().expect("a call")
}

#[test]
fn a_look_at_steps_costs_one_call_for_each() {
    let mut world = long();
    let call = last_call(&world);
    let one = cost(&mut world, |world| {
        world.give(Event::Step(StepAct::Open { call }));
    });
    println!("one step: {one:?}");
    assert_eq!(
        (one.calls, one.watches),
        (1, 1),
        "the call, and the commands of the Fonso once"
    );
    world.sees(0, 10, false);
    world.run(5_000);
    let calls = |world: &World| {
        let rows = world.phone.screen.rows.iter();
        rows.filter(|row| matches!(row.says, Says::Call(_))).count()
    };
    while calls(&world) < 12 {
        world.sees(0, 10, false);
        world.run(5_000);
    }
    let ten = cost(&mut world, |world| {
        for _ in 0..10 {
            world.give(Event::Step(StepAct::Before));
            world.run(2_000);
        }
    });
    println!("ten more: {ten:?}");
    assert_eq!((ten.calls, ten.watches), (10, 0));
    assert!(
        ten.bytes < 10 * 3_000,
        "two kilobytes of output, and what is around them"
    );
    assert!(
        world.phone.chats.step_work() < 3_000,
        "only the shown one is held"
    );
    let closed = cost(&mut world, |world| {
        world.give(Event::Step(StepAct::Closed));
        world.run(3_600_000);
    });
    assert_eq!((closed.calls, closed.watches), (0, 0));
    assert!(
        closed.bytes < 180 * 100,
        "only the chat's watch says three times a minute that it stands"
    );
}

#[test]
fn a_search_with_a_look_at_three_hits() {
    let mut world = long();
    let search = cost(&mut world, |world| {
        world.give(Event::Search(SearchAct::Open(PAGE.into())));
        for words in ["r", "ra", "ram", "ramp"] {
            world.give(Event::Search(SearchAct::Types(words.into())));
            world.run(150);
        }
    });
    println!("a search: {search:?}");
    assert_eq!(
        search.calls, 2,
        "who runs the chat, and one question: the letters before the last one aren't asked for"
    );
    let hits = world.phone.over.search.clone().unwrap().hits;
    assert_eq!(hits.len(), 3);
    let looks = cost(&mut world, |world| {
        for hit in &hits {
            let message = hit.message.clone();
            world.give(Event::LookFor {
                page: PAGE.into(),
                goal: Goal::Message { message },
                sent: None,
            });
            world.run(2_000);
        }
    });
    println!("three looks: {looks:?}");
    assert_eq!(
        (looks.calls, looks.watches),
        (9, 0),
        "around the hit, and what comes next above and below it"
    );
    assert!(
        looks.bytes < 9 * 20_000,
        "thirty entries each, and not the way there"
    );
}

/// What the rows cost: named by the shared rules, made for the screen, the letters copied, rows gone through, and entries made
/// into parts.
fn of_the_rows(world: &mut World, what: impl FnOnce(&mut World)) -> [u64; 5] {
    let work = |world: &World| {
        let work = world.phone.chats.work();
        [
            work.named,
            work.made,
            work.letters,
            work.passed,
            work.entries,
        ]
    };
    let before = work(world);
    what(world);
    let after = work(world);
    std::array::from_fn(|nth| after[nth] - before[nth])
}

/// A page on which all entries of a chat stand, with a reply that is being written.
fn full(entries: usize) -> World {
    let mut chat = Chat::new("ses", "one");
    chat.fill(entries, || "some words".into());
    chat.person("w1");
    chat.words("w2 ");
    let mut world = World::new(Computer::with(chat));
    world.phone.is_unchecked = true;
    world.open(Aim::Usual);
    world.run(1_000);
    for _ in 0..entries / 60 + 1 {
        world.sees(0, 5, false);
        world.run(1_000);
    }
    world.give(Event::ToEnd(PAGE.into()));
    world.run(1_000);
    let last = world.phone.screen.rows.len() - 1;
    world.sees(last - 5, last, true);
    world.run(40_000);
    world
}

#[test]
fn a_word_costs_the_same_in_a_long_chat_as_in_a_short_one() {
    let cost = |entries: usize| {
        let mut world = full(entries);
        let batches = world.phone.screen.batches.len();
        let word = of_the_rows(&mut world, |world| {
            world.write(|chat| chat.words("w3 "));
            world.run(1_000);
        });
        println!(
            "one word: {word:?}, with {} entries held",
            world.phone.chats.entries()
        );
        assert_eq!(world.phone.screen.batches.len(), batches + 1);
        assert!(world.phone.waiting.is_empty(), "nothing is written for it");
        word
    };
    let [named, made, letters, passed, entries] = cost(10);
    assert_eq!((named, made, letters, passed, entries), (1, 0, 3, 0, 1));
    assert_eq!(cost(10), cost(800));
    assert_eq!(cost(10), cost(3_000), "with as many as the phone holds");
}

/// A chat with so many calls that have cards, and a reply that is being written.
fn drawn(calls: usize) -> World {
    let mut chat = Chat::new("ses", "one");
    chat.has_cards = true;
    chat.person("w1");
    for nth in 0..calls {
        chat.call(&format!("{nth}.rs"));
        chat.store_step();
        chat.end_call();
    }
    chat.words("w2 ");
    let mut world = World::new(Computer {
        makers: Makers::of_code_tools(),
        ..Computer::with(chat)
    });
    world.phone.is_unchecked = true;
    world.open(Aim::Usual);
    world.run(1_000);
    let last = world.phone.screen.rows.len() - 1;
    world.sees(last - 11, last, true);
    world.run(10_000);
    world
}

#[test]
fn a_chat_of_ten_thousand_calls_makes_only_the_cards_near_the_screen() {
    let mut cards = Vec::new();
    for calls in [100, 10_000] {
        let world = drawn(calls);
        let made = world.phone.chats.cards_made();
        println!("{calls} calls: {made} cards were made until the chat stands");
        let rows = world.phone.screen.rows.iter().rev().take(12);
        let plain = rows.filter(|row| matches!(&row.says, Says::Call(call) if call.card.is_none()));
        assert_eq!(plain.count(), 0);
        cards.push(made);
    }
    assert_eq!(cards[0], cards[1]);
    // Thirty rows count as seen until the screen says what it shows, and twenty calls above them are made ready.
    assert!(cards[1] <= 60, "{}", cards[1]);
}

#[test]
fn a_word_of_a_reply_makes_no_card_and_asks_for_none() {
    let mut world = drawn(100);
    let (made, asked) = (world.phone.chats.cards_made(), world.asked.len());
    let word = of_the_rows(&mut world, |world| {
        world.write(|chat| chat.words("w3 "));
        world.run(1_000);
    });
    println!("one word below cards: {word:?}");
    assert_eq!(word, [1, 0, 3, 0, 1], "as in a chat without cards");
    assert_eq!(world.phone.chats.cards_made(), made);
    assert_eq!(world.asked.len(), asked);
}

#[test]
fn coming_back_makes_no_row_anew() {
    let mut world = full(800);
    let back = of_the_rows(&mut world, |world| {
        world.give(Event::Left);
        world.run(1_000);
        world.open(Aim::Usual);
        world.phone.fetch_one();
    });
    println!("coming back: {back:?}");
    let [named, made, _, _, entries] = back;
    assert_eq!((named, entries), (0, 0), "every row is there already");
    assert_eq!(made, 60, "the first batch for a screen that has nothing");
}

#[test]
fn a_run_of_four_hundred_calls_scrolled_through_folded_and_unfolded() {
    let mut chat = Chat::new("ses", "one");
    chat.fill(40, || "some words".into());
    chat.person("w1");
    for nth in 0..400 {
        chat.call(&format!("{nth}.rs"));
        chat.store_step();
        chat.end_call();
    }
    chat.words("w2");
    chat.rest();
    let mut world = World::new(Computer::with(chat));
    world.phone.is_unchecked = true;
    world.open(Aim::Usual);
    let scrolled = of_the_rows(&mut world, |world| {
        world.run(1_000);
        while world.phone.screen.rows.len() < 440 {
            world.sees(0, 8, false);
            world.run(1_000);
        }
    });
    println!("scrolled through: {scrolled:?}");
    let level = |world: &mut World, level: alfonso_chat::chat_levels::Level| {
        world.give(Event::Shows {
            page: PAGE.into(),
            level,
        });
        world.phone.fetch();
    };
    use alfonso_chat::chat_levels::Level;
    let folds = of_the_rows(&mut world, |world| level(world, Level::Activity));
    println!("folded: {folds:?}");
    let line = world
        .phone
        .screen
        .rows
        .iter()
        .find_map(|row| match row.says {
            Says::Stretch(_) => Some(row.key.clone()),
            _ => None,
        });
    let line = line.expect("the line of the run");
    let unfolds = of_the_rows(&mut world, |world| {
        world.give(Event::Folds {
            page: PAGE.into(),
            key: line,
            open: true,
        });
        world.phone.fetch();
    });
    println!("unfolded: {unfolds:?}");
    // Each row of the run is made once, and no entry again.
    assert_eq!((folds[4], unfolds[4]), (0, 0));
    assert_eq!(unfolds[1], 401);
}
