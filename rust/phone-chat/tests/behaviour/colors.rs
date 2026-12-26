//! The colors of code: they come after the words, only near the screen, one piece at a time, and stay.

use phone_chat::{Aim, Change, Event, Key};
use phone_words::{Change as Step, Styled};

use crate::phone::{PAGE, inks};
use crate::reading::with;
use crate::world::World;

/// A chat in which nothing is colored unless a test says so.
fn plain(text: &str) -> World {
    let mut world = with(2);
    world.phone.is_unchecked = true;
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w3"));
    world.run(1_000);
    world.write(|chat| chat.words(text));
    world.run(4_000);
    world
}

fn last_key(world: &World) -> Key {
    let mut rows = world.phone.screen.rows.iter().rev();
    let row = rows.find(|row| row.words().is_some());
    row.expect("words").key.clone()
}

/// The colors of each piece of code on the page, from the top.
fn colors(world: &World) -> Vec<(String, Vec<Styled>)> {
    let words = world.phone.screen.rows.iter().filter_map(|row| row.words());
    let blocks = words.flat_map(|words| &words.blocks);
    let codes = blocks.flat_map(|its| its.block.codes());
    let codes = codes.map(|code| (code.text.text.clone(), code.text.styles.clone()));
    codes.collect()
}

/// Works out all that is wanted, and says what was asked for.
fn works(world: &mut World) -> Vec<String> {
    let mut asked = Vec::new();
    while let Some(code) = world.phone.chats.take_code() {
        world.phone.chats.colored(code.number, inks(&code.text));
        asked.push(code.text);
    }
    world.phone.fetch();
    asked
}

const TWO: &str =
    "Look:\n\n```js\none\n```\n\nand\n\n```\nplain\n```\n\n- so\n\n  ```py\n  two\n  ```\n\nEnd. ";

#[test]
fn they_come_after_the_words_and_only_near_the_screen() {
    let mut world = plain(TWO);
    let chats = &mut world.phone.chats;
    assert!(
        chats.take_code().is_none(),
        "nobody has said that it's near"
    );
    chats.near(&["another row".into()], &[]);
    assert!(chats.take_code().is_none());
    let key = last_key(&world);
    let batches = world.phone.screen.batches.len();
    world.phone.chats.near(&[], &[key]);
    // The one in the middle has no language.
    assert_eq!(works(&mut world), ["one", "two"]);
    let of = |text: &str| (text.to_owned(), inks(text));
    let plain = ("plain".to_owned(), vec![]);
    assert_eq!(colors(&world), [of("one"), plain, of("two")]);
    let new = world.phone.screen.batches[batches..].iter();
    let steps = new
        .flat_map(|batch| &batch.changes)
        .flat_map(|change| match change {
            Change::Words { changes, .. } => changes.clone(),
            other => panic!("{other:?}"),
        });
    let steps: Vec<Step> = steps.collect();
    assert!(
        matches!(&steps[..], [Step::Styles { .. }, Step::Styles { .. }]),
        "one change for each block: {steps:?}"
    );
    assert_eq!(works(&mut world), [""; 0]);
}

#[test]
fn rows_on_the_screen_come_first() {
    let mut world = plain("```js\none\n```\n");
    let first = last_key(&world);
    world.write(|chat| chat.store_step());
    world.write(|chat| chat.call("a.rs"));
    world.write(|chat| chat.end_call());
    world.write(|chat| chat.words("```js\ntwo\n```\nmore "));
    world.run(4_000);
    let second = last_key(&world);
    assert_ne!(first, second);
    let chats = &mut world.phone.chats;
    chats.near(std::slice::from_ref(&second), std::slice::from_ref(&first));
    let code = chats.take_code().expect("a piece");
    assert_eq!((code.language.as_str(), code.text.as_str()), ("js", "two"));
    assert!(chats.take_code().is_none(), "one at a time");
    // The person has scrolled on, so nobody wants the other one any more.
    chats.near(&[second], &[]);
    chats.colored(code.number, vec![]);
    assert!(chats.take_code().is_none());
    // An answer without colors is one, too.
    chats.near(&[first], &[]);
    assert_eq!(works(&mut world), ["one"]);
}

/// The stored reply takes the place of the live one, the screen loses its page, a row is folded away: the colors are there at once.
#[test]
fn they_stay() {
    let mut world = plain("Look:\n\n```js\none\n```\n\nand ");
    let key = last_key(&world);
    world.phone.chats.near(&[key], &[]);
    assert_eq!(works(&mut world), ["one"]);
    let batches = world.phone.screen.batches.len();
    world.write(|chat| chat.words("more "));
    world.run(1_000);
    world.write(|chat| chat.rest());
    world.run(5_000);
    assert_eq!(colors(&world), [("one".to_owned(), inks("one"))]);
    for batch in &world.phone.screen.batches[batches..] {
        for change in &batch.changes {
            let (Change::Put { row, .. } | Change::Replace { row }) = change else {
                continue;
            };
            let blocks = row.words().into_iter().flat_map(|words| &words.blocks);
            let codes = blocks.flat_map(|its| its.block.codes());
            let mut codes = codes.filter(|code| code.text.text == "one");
            assert!(codes.all(|code| code.text.styles == inks("one")), "{row:?}");
        }
    }
    world.give(Event::Lost(PAGE.into()));
    world.run(1_000);
    assert_eq!(colors(&world), [("one".to_owned(), inks("one"))]);
    assert_eq!(works(&mut world), [""; 0], "nothing is worked out twice");
}

/// A piece that still grows has none, and an answer for a text that isn't there any more finds nothing.
#[test]
fn a_piece_that_grows_has_none() {
    let mut world = plain("```js\none\ntwo ");
    let key = last_key(&world);
    world.phone.chats.near(&[key], &[]);
    assert!(world.phone.chats.take_code().is_none());
    world.write(|chat| chat.words("\n```\nand "));
    world.run(4_000);
    assert_eq!(works(&mut world).len(), 1);
    assert!(colors(&world)[0].1 == inks("one"));
}
