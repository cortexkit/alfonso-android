//! The words of a Fonso on the page: who is named in them, what waits, and what is left out.

use phone_chat::{Aim, AllOf, Change, Event, Repository, Unknown, WholeText};
use phone_words::{Block, Named, Style, StyledText};

use crate::phone::PAGE;
use crate::reading::with;
use crate::world::World;

fn last_text(world: &World) -> StyledText {
    let rows = world.phone.screen.rows.iter().rev();
    let words = rows.filter_map(|row| row.words()).next().expect("words");
    let block = &words.blocks.last().expect("a block").block;
    (*block.texts().last().expect("a text")).clone()
}

fn a_reply(text: &str) -> World {
    let mut world = with(2);
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w3"));
    world.run(1_000);
    world.write(|chat| chat.words(text));
    world.run(4_000);
    world
}

#[test]
fn a_name_that_becomes_known_changes_only_its_text() {
    let mut world = a_reply("One paragraph.\n\nAsk @Juniper about it. ");
    assert_eq!(last_text(&world).styles, []);
    let asked = |world: &World| {
        let asked = world.phone.unknown.iter();
        asked
            .filter(|its| **its == Unknown::Called("juniper".into()))
            .count()
    };
    assert_eq!(asked(&world), 1);
    let batches = world.phone.screen.batches.len();
    let called = vec![("juniper".to_owned(), Some("fonso-7".to_owned()))];
    world.give(Event::Called(called));
    world.run(1_000);
    let styles = last_text(&world).styles;
    assert_eq!(styles.len(), 1);
    assert_eq!(
        styles[0].style,
        Style::Mention(Named::Fonso("fonso-7".into()))
    );
    assert_eq!(styles[0].letters, 4..12);
    let new = world.phone.screen.batches[batches..].iter();
    let new: Vec<&Change> = new.flat_map(|batch| &batch.changes).collect();
    let [Change::Words { changes, .. }] = &new[..] else {
        panic!("one change of one row: {new:?}");
    };
    assert!(
        matches!(&changes[..], [phone_words::Change::Styles { block: 1, .. }]),
        "{changes:?}"
    );
    assert_eq!(asked(&world), 1, "nobody is asked for twice");
}

/// The shared rules close a bold word that is still open where the reader has got to. The row goes on all the same, and isn't made anew.
#[test]
fn words_inside_of_open_marks_go_on_in_their_place() {
    let mut world = a_reply("Some **bold ");
    let batches = world.phone.screen.batches.len();
    for word in ["words ", "and ", "*more ", "of* ", "them** ", "end "] {
        world.write(|chat| chat.words(word));
        world.run(1_000);
    }
    let text = last_text(&world);
    assert_eq!(text.text.trim_end(), "Some bold words and more of them end");
    let new = world.phone.screen.batches[batches..].iter();
    for change in new.flat_map(|batch| &batch.changes) {
        let Change::Words { changes, .. } = change else {
            panic!("the row goes on: {change:?}");
        };
        let is_a_step = |its: &phone_words::Change| {
            matches!(
                its,
                phone_words::Change::Words { block: 0, .. }
                    | phone_words::Change::Styles { block: 0, .. }
            )
        };
        assert!(changes.iter().all(is_a_step), "{changes:?}");
    }
}

/// The text ends right behind a bold word, and no word more tells the row of it. No star may show then.
#[test]
fn a_text_that_ends_with_a_mark_shows_no_star() {
    let mut world = a_reply("Some **bold ");
    world.write(|chat| chat.words("words**"));
    world.run(4_000);
    world.write(|chat| chat.rest());
    world.run(4_000);
    let text = last_text(&world);
    assert_eq!(text.text, "Some bold words");
    assert!(
        matches!(&text.styles[..], [its] if its.letters == (5..15)),
        "{text:?}"
    );
    let rows = world.phone.screen.rows.iter();
    assert!(rows.filter_map(|row| row.flow()).all(|flow| !flow.grows));
}

/// A piece of code has only ended when something else follows its last mark. The shared rules cut a blank there, and for them the row
/// stays as it was when the mark comes. The code shows all the same.
#[test]
fn code_at_the_end_of_a_growing_text_shows() {
    let is_code = |world: &World| {
        let text = last_text(world);
        assert_eq!(text.text.trim_end(), "Do this and that");
        let [code] = &text.styles[..] else {
            panic!("one style: {text:?}")
        };
        assert_eq!((&code.style, &code.letters), (&Style::Code, &(3..16)));
    };
    is_code(&a_reply("Do `this and that` "));

    // The page is opened in the middle of the code, so all of its words are there before its end.
    let mut world = with(2);
    world.write(|chat| chat.person("w3"));
    world.write(|chat| chat.words("Do `this and that"));
    world.run(1_000);
    world.open(Aim::Usual);
    world.run(4_000);
    assert_eq!(last_text(&world).text.trim_end(), "Do");
    world.write(|chat| chat.words("` "));
    world.run(4_000);
    is_code(&world);
}

#[test]
fn a_live_index_never_shows_even_when_cut_inside_the_number() {
    let mut world = with(2);
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w3"));
    world.run(1_000);

    let shown = |world: &World| {
        world
            .phone
            .screen
            .rows
            .iter()
            .rev()
            .find_map(|row| row.words())
            .map(|words| {
                words
                    .blocks
                    .iter()
                    .flat_map(|block| block.block.texts())
                    .map(|text| text.text.as_str())
                    .collect::<String>()
            })
    };
    let before = shown(&world);
    for piece in ["§", "1", "2", "§ "] {
        world.write(|chat| chat.words(piece));
        world.run(1_000);
        assert_eq!(shown(&world), before);
    }
    world.write(|chat| chat.words("Do `this and that"));
    world.run(4_000);
    world.write(|chat| chat.words("` "));
    world.run(4_000);
    let text = last_text(&world);
    assert_eq!(text.text.trim_end(), "Do this and that");
    assert!(
        matches!(&text.styles[..], [code] if code.style == Style::Code && code.letters == (3..16))
    );
}

#[test]
fn an_issue_is_a_link_as_soon_as_the_repository_is_known() {
    let mut world = a_reply("See PR 12 for it. ");
    assert_eq!(last_text(&world).styles, []);
    world.give(Event::WorksOn {
        page: PAGE.into(),
        repository: Some(Repository {
            host: "github.com".into(),
            owner: "example".into(),
            name: "garden".into(),
        }),
    });
    world.run(1_000);
    assert!(matches!(&last_text(&world).styles[..], [its] if its.letters == (4..9)));
}

/// A line that could still become the names of a table's columns waits for the next line, but not for longer than a second.
#[test]
fn words_that_wait_show_after_a_pause() {
    let mut world = with(2);
    world.open(Aim::Usual);
    world.write(|chat| chat.person("w3"));
    world.run(1_000);
    world.write(|chat| chat.words("one | two "));
    world.run(700);
    assert_eq!(last_text(&world).text.trim(), "one");
    world.run(3_000);
    assert_eq!(last_text(&world).text.trim(), "one | two");
}

/// The page has the first lines of a long piece of code, and gives all of it to whoever asks.
#[test]
fn a_long_piece_of_code_can_be_opened_whole() {
    let code = "let one = 1;\n".repeat(300);
    let text = format!("Look:\n\n```rust\n{code}```\n");
    let mut world = a_reply(&text);
    // The last words of so long a text take a while at the pace of reading.
    world.run(30_000);
    let rows = world.phone.screen.rows.iter().rev();
    let row = rows.clone().find(|row| row.words().is_some()).unwrap();
    let its = row.words().unwrap().blocks.last().unwrap();
    assert!(
        matches!(&its.block, Block::Code { of: Some(300), .. }),
        "{its:?}"
    );
    let long = AllOf::Block {
        block: its.number,
        within: vec![],
    };
    let chats = &world.phone.chats;
    let copy = chats.whole(&row.key, &long).expect("it's there");
    assert_eq!(copy.language.as_deref(), Some("rust"));
    let reply = chats.whole(&row.key, &AllOf::Reply).expect("it's there");
    // Nothing opens for a block that is there as a whole, or for one that isn't there.
    for number in [0, 77] {
        let short = AllOf::Block {
            block: number,
            within: vec![],
        };
        assert!(chats.whole(&row.key, &short).is_none());
    }
    assert!(chats.whole("another row", &AllOf::Reply).is_none());
    // The copy stays when the chat has gone.
    world.give(Event::Left);
    let Some(WholeText::Code(whole)) = copy.read() else {
        panic!("the whole code");
    };
    assert_eq!(whole, code.trim_end());
    let whole = reply.read().expect("the whole reply");
    assert_eq!(whole.plain(), format!("Look:\n\n{}", code.trim_end()));
}

/// A table inside of a list is found by its way, and who is named in it is known there, too.
#[test]
fn a_long_table_can_be_opened_whole() {
    let rows = "  | @Juniper | 2 |\n".repeat(130);
    let mut world = a_reply(&format!(
        "- so\n\n  | who | n |\n  |---|--:|\n{rows}\n\nEnd. "
    ));
    world.run(30_000);
    let called = vec![("juniper".to_owned(), Some("fonso-7".to_owned()))];
    world.give(Event::Called(called));
    world.run(1_000);
    let shown = world.phone.screen.rows.iter().rev();
    let row = shown.clone().find(|row| row.words().is_some()).unwrap();
    let within = vec![0, 1];
    let block = &row.words().unwrap().blocks[0];
    let table = block.block.inside(&within);
    assert!(
        matches!(table, Some(Block::Table { of: Some(130), .. })),
        "{table:?}"
    );
    let what = AllOf::Block {
        block: block.number,
        within,
    };
    let copy = world
        .phone
        .chats
        .whole(&row.key, &what)
        .expect("it's there");
    assert_eq!(copy.language, None);
    let whole = copy.read().expect("a table");
    let WholeText::Table { rows, .. } = &whole else {
        panic!("{whole:?}");
    };
    assert_eq!(rows.len(), 130);
    let is_named = |cell: &StyledText| {
        let mut styles = cell.styles.iter();
        styles.any(|its| its.style == Style::Mention(Named::Fonso("fonso-7".into())))
    };
    assert!(rows.iter().all(|row| is_named(&row.cells[0])));
    let plain = whole.plain();
    let lines: Vec<&str> = plain.lines().collect();
    assert_eq!(lines[..3], ["who       n", "────────  ─", "@Juniper  2"]);
}
