//! What a Fonso has written, beyond its words: colors of code, "Show all", and links to files.

use phone_chat::{AllOf, Copied, Key};
use phone_core::phone_documents::{Opens, State, Stored, Target};
use phone_core::phone_words::{Block, Ink, Style, Styled};
use phone_core::{
    CopyIs, End, Kind, LinkIn, OnChat, OnDocument, OpenDocument, OpenPage, Refused, RowsFrom,
    TextStands, View,
};
use phone_question::{QuestionText, Says};
use serde_json::json;

use crate::chats::talking;
use crate::support::SECOND;
use crate::world::World;

/// A chat in which a Fonso has written this, last.
fn says(seed: u64, text: &str) -> (World, String) {
    let (mut world, ids) = talking(2, 1, seed);
    let ada = ids[0].to_string();
    world.in_the_chat(&ada, |chat| {
        chat.person("w3");
        chat.words(text);
        chat.rest();
    });
    world.opens_the_chat(&ada);
    world.run(3 * SECOND);
    (world, ada)
}

/// The last row with words of the Fonso.
fn last(world: &World) -> &phone_chat::Row {
    let page = world.screens.chat.as_ref().expect("a chat");
    let mut rows = page.rows.iter().rev();
    rows.find(|row| row.words().is_some()).expect("words")
}

fn near(world: &mut World, row: &Key) {
    world.does_in_the_chat(OnChat::Near {
        on_screen: vec![row.clone()],
        beside: vec![],
    });
    world.run(3 * SECOND);
}

/// The colors of the code in a row.
fn colors(row: &phone_chat::Row) -> Vec<Vec<Styled>> {
    let blocks = row.words().expect("words").blocks.iter();
    let codes = blocks.flat_map(|its| its.block.codes());
    codes.map(|code| code.text.styles.clone()).collect()
}

fn has(inks: &[Styled], ink: Ink) -> bool {
    inks.iter().any(|its| its.style == Style::Ink(ink))
}

#[test]
fn code_gets_its_colors_when_its_row_is_near() {
    let text =
        "So:\n\n```rust\n// one\nlet a = 1;\n```\n\n```\nplain\n```\n\n```nothing\nlet\n```\n";
    let (mut world, _) = says(40, text);
    assert!(colors(last(&world)).iter().all(Vec::is_empty));
    let row = last(&world).key.clone();
    near(&mut world, &row);
    let all = colors(last(&world));
    assert!(has(&all[0], Ink::Comment) && has(&all[0], Ink::Keyword) && has(&all[0], Ink::Number));
    assert_eq!(all[1..], [[], []], "nobody knows these languages");
    // When the screen loses its page, they are there with the words.
    world.core().next(Some(View::Chat));
    world.settle();
    let page = world.screens.chat.as_ref().expect("a chat");
    assert!(page.batches.last().expect("a batch").is_new);
    assert_eq!(colors(last(&world)), all);
}

/// The lines of a file come without colors, and those that the screen has got get them after that. What lies far below is read up to there.
#[test]
fn lines_of_a_file_get_their_colors() {
    let mut world = crate::documents::world(1);
    let mut text = String::from("/* a remark\n   that goes on */\n");
    for nth in 0..5_000 {
        text.push_str(&format!("let a{nth} = \"é\";\n"));
    }
    world
        .library
        .has(0, "/w/main.rs", text.clone().into_bytes());
    world.library.has(0, "/w/notes.txt", text.into_bytes());
    let plan = "Look:\n\n- so\n\n  ```rust\n  let a = 1;\n  ```\n";
    world.library.has(0, "/w/plan.md", plan.as_bytes().to_vec());
    world.open_document(crate::library::file_at(0, "/w/main.rs", Some(3_500)));
    world.run(10 * SECOND);
    let page = world.document();
    let of = |line: u64| {
        page.colors
            .get(&(line, vec![]))
            .cloned()
            .unwrap_or_default()
    };
    assert!(!page.lines.is_empty() && page.lines.keys().all(|line| has(&of(*line), Ink::String)));
    let text = page.text.expect("a text");
    world.on_document(OnDocument::Rows {
        text,
        from: RowsFrom::At(2_501),
    });
    world.run(SECOND);
    assert!(world.document().colors.contains_key(&(2_501, vec![])));

    world.open_document(crate::library::file_at(0, "/w/notes.txt", None));
    world.run(10 * SECOND);
    assert!(!world.document().lines.is_empty() && world.document().colors.is_empty());

    world.open_document(crate::library::file_at(0, "/w/plan.md", None));
    world.run(10 * SECOND);
    let colors = &world.document().colors;
    assert!(has(&colors[&(1, vec![0, 1])], Ink::Keyword), "{colors:?}");
}

fn all_of(world: &mut World, row: &Key, what: AllOf) -> End {
    let page = world.chat_number();
    let end = world.opens_over_the_chat(OpenDocument::Whole {
        page,
        row: row.clone(),
        what,
    });
    world.run(3 * SECOND);
    world.screens.ends[&end].clone()
}

fn a_block(world: &World, number: usize) -> AllOf {
    AllOf::Block {
        block: last(world).words().expect("words").blocks[number].number,
        within: vec![],
    }
}

#[test]
fn question_whole_opens_a_proposals_reason_and_a_diagram_in_the_talk() {
    let rows = "> | a | 2 |\n".repeat(450);
    let table = format!("> | one | two |\n> |---|---|\n{rows}");
    let diagram = "graph TD; A --> B";
    let mut world = World::new(1, 39);
    let mut ask = String::new();
    world.change_truth(|truth| {
        let fonso = truth.hire(0);
        ask = truth.ask(&fonso);
        truth.asked.proposals.insert(
            ask.clone(),
            json!({
                "purpose": "hire_decision",
                "whyItMatters": table,
                "hireDecision": { "action": "hire", "name": "Fern" },
                "thread": [
                    { "who": "agent" },
                    { "who": "user", "text": "How would it work?" },
                    { "who": "agent", "text": format!("```mermaid\n{diagram}\n```") },
                ],
            }),
        );
    });
    world.open();
    world.run(3 * SECOND);
    world.open_question(&ask);
    world.run(2 * SECOND);
    let (page, question) = world.screens.question.as_ref().expect("the question");
    let reason = question.proposal.as_ref().unwrap().reason.as_ref().unwrap();
    let why = question.about.as_ref().unwrap().why.as_ref().unwrap();
    assert!(std::sync::Arc::ptr_eq(reason, why));
    let block = reason.blocks[0].number;
    let table = OpenDocument::QuestionWhole {
        page: *page,
        version: question.number,
        text: QuestionText::Why,
        block,
        within: vec![0],
    };
    let files = world.document_files();
    let looks = world.tally.looks.clone();
    world.open_document(table.clone());
    world.run(SECOND);
    let document = world.document();
    assert!(matches!(
        document.state(),
        State::Ready {
            file: Stored::Memory,
            ..
        }
    ));
    assert!(matches!(
        document.news.text.as_ref().unwrap().is,
        TextStands::Table { count: 450, .. }
    ));
    assert_eq!(world.tally.looks, looks, "the words are already here");
    assert_eq!(world.document_files(), files);

    world.open_question(&ask);
    world.run(SECOND);
    let stale = world.command(Kind::Open(OpenPage::Document(table)));
    world.run(SECOND);
    assert_eq!(world.screens.ends[&stale], End::Refused(Refused::Gone));

    let diagram_tap = |world: &World| {
        let (page, question) = world.screens.question.as_ref().expect("the question again");
        let Says::Written(words) = &question.thread[1].says else {
            panic!("the Fonso's answer should be Markdown");
        };
        OpenDocument::QuestionWhole {
            page: *page,
            version: question.number,
            text: QuestionText::Thread(1),
            block: words.blocks[0].number,
            within: vec![],
        }
    };
    let stale = diagram_tap(&world);
    let diagram = "graph TD; B --> C";
    world.change_truth(|truth| {
        *truth
            .fonsos
            .values_mut()
            .find_map(|its| its.questions.get_mut(&ask))
            .unwrap() += 1;
        truth.asked.proposals.get_mut(&ask).unwrap()["thread"][2]["text"] =
            format!("```mermaid\n{diagram}\n```").into();
    });
    world.run(2 * SECOND);
    let stale = world.command(Kind::Open(OpenPage::Document(stale)));
    world.run(SECOND);
    assert_eq!(world.screens.ends[&stale], End::Refused(Refused::Gone));
    world.open_document(diagram_tap(&world));
    world.run(SECOND);
    assert_eq!(world.document().news.page.name.as_deref(), Some("mermaid"));
    world.change_truth(|truth| truth.end_question(&ask, crate::asked::How::Withdrawn));
    world.on_document(OnDocument::CopyText);
    world.run(SECOND);
    assert_eq!(
        world.document().copied,
        Some(Copied::Text {
            text: diagram.into(),
            missing: 0
        })
    );
}

#[test]
fn a_long_piece_of_code_opens_alone() {
    let code = "let one = 1;\n".repeat(700);
    let (mut world, ada) = says(41, &format!("So:\n\n```rust\n{code}```\n"));
    let row = last(&world).key.clone();
    let files = world.document_files();
    let what = a_block(&world, 1);
    assert_eq!(all_of(&mut world, &row, what), End::Done);
    let page = world.document();
    assert_eq!(page.news.page.name.as_deref(), Some("rust"));
    let is_ready = |state: &State| {
        matches!(
            state,
            State::Ready {
                file: Stored::Memory,
                ..
            }
        )
    };
    assert!(is_ready(page.state()), "{:?}", page.state());
    let offers = page.news.offers.as_ref().expect("it can be shared");
    assert!(!offers.may_be_opened && offers.name == "code.txt");
    let text = page.news.text.as_ref().expect("a text");
    let is = |is: &TextStands| matches!(is, TextStands::Lines { count: 700, .. });
    assert!(is(&text.is), "{:?}", text.is);
    assert_eq!(
        (page.lines.len(), page.lines[&1].text.as_str()),
        (200, "let one = 1;")
    );
    assert!(has(&page.colors[&(200, vec![])], Ink::Keyword));
    // The chat goes on under it, and the page stays.
    world.in_the_chat(&ada, |chat| chat.undo(0));
    world.run(3 * SECOND);
    let text = world.document().text.expect("a text");
    world.on_document(OnDocument::Rows {
        text,
        from: RowsFrom::At(201),
    });
    world.on_document(OnDocument::CopyText);
    world.on_document(OnDocument::Copy);
    // These are for a document of a computer.
    world.on_document(OnDocument::TryAgain);
    world.on_document(OnDocument::LoadAll);
    world.run(SECOND);
    let page = world.document();
    assert_eq!(page.lines.len(), 400);
    assert_eq!(
        page.copied,
        Some(Copied::Text {
            text: code.trim_end().to_owned(),
            missing: 0
        })
    );
    let CopyIs::There(path) = &page.news.copy else {
        panic!("{:?}", page.news.copy);
    };
    assert!(path.ends_with("code.txt"));
    assert_eq!(
        std::fs::read_to_string(path).expect("a file"),
        code.trim_end()
    );
    assert_eq!(
        world.document_files(),
        files,
        "nothing lies among the documents"
    );
    // A screen that has lost the page gets it again.
    world.core().next(Some(View::Document));
    world.settle();
    assert_eq!(world.document().lines.len(), 200);
    world.comes_back_to(View::Chat);
    world.run(SECOND);
}

#[test]
fn a_long_table_and_a_long_reply_open_alone() {
    let rows = "| *a* | 2 |\n".repeat(450);
    let table = format!("| one | two |\n|---|--:|\n{rows}\n");
    let reply = format!(
        "{table}<Badge tone=\"success\">Passed</Badge>\n\n{}",
        "One.\n\n".repeat(420)
    );
    let (mut world, ada) = says(42, &reply);
    let row = last(&world).key.clone();
    let what = a_block(&world, 0);
    assert_eq!(all_of(&mut world, &row, what), End::Done);
    let page = world.document();
    assert_eq!(page.news.page.name, None);
    let text = page.news.text.as_ref().expect("a text");
    let TextStands::Table { head, count, .. } = &text.is else {
        panic!("{:?}", text.is);
    };
    assert_eq!((head.len(), *count, page.table.len()), (2, 450, 200));
    let text = text.number;
    for at in [200, 400] {
        world.on_document(OnDocument::Rows {
            text,
            from: RowsFrom::At(at),
        });
    }
    world.on_document(OnDocument::CopyText);
    world.run(SECOND);
    assert_eq!(world.document().table.len(), 450);
    let Some(Copied::Text { text, .. }) = &world.document().copied else {
        panic!("{:?}", world.document().copied);
    };
    let lines: Vec<&str> = text.lines().take(3).collect();
    assert_eq!(lines, ["one  two", "───  ───", "a      2"]);

    world.comes_back_to(View::Chat);
    world.run(SECOND);
    assert_eq!(all_of(&mut world, &row, AllOf::Reply), End::Done);
    let name = world.truth.fonsos[&*ada].name.clone();
    let page = world.document();
    assert_eq!(page.news.page.name.as_deref(), Some(name.as_str()));
    let text = page.news.text.as_ref().expect("a text");
    assert_eq!(text.is, TextStands::Blocks { count: 422 });
    let Block::Table { rows, of: None, .. } = &page.blocks[&0] else {
        panic!("{:?}", page.blocks[&0]);
    };
    assert_eq!(rows.len(), 450, "nothing is left out");
}

#[test]
fn nothing_opens_for_a_row_that_has_gone() {
    let (mut world, _) = says(43, "Only this.\n");
    let row = last(&world).key.clone();
    let what = a_block(&world, 0);
    let gone = End::Refused(Refused::Gone);
    assert_eq!(
        all_of(&mut world, &row, what),
        gone,
        "all of it is there already"
    );
    let nowhere: Key = "another row".into();
    assert_eq!(all_of(&mut world, &nowhere, AllOf::Reply), gone);
    let end = world.command(Kind::Open(OpenPage::Document(OpenDocument::Whole {
        page: world.chat_number() + 100,
        row,
        what: AllOf::Reply,
    })));
    world.run(SECOND);
    assert_eq!(world.screens.ends[&end], gone);
    assert!(world.screens.document.is_none());
}

/// A link to a file is only words until its computer has said that the file is there. Nobody is asked about a row that isn't near.
#[test]
fn a_link_opens_when_its_file_is_there() {
    let text = "[here](/w/plan.md:12), [not here](/w/gone.md), [again](/w/plan.md:12), [web](https://example.org/x)\n";
    let (mut world, ada) = says(44, text);
    world.library.has(0, "/w/plan.md", b"# A plan\n".to_vec());
    let page = |world: &World| world.screens.chat.clone().expect("a chat");
    let asked = |world: &World| world.library.calls.get("operator.file_status").copied();
    assert_eq!((page(&world).links_came, asked(&world)), (0, None));
    let row = last(&world).key.clone();
    near(&mut world, &row);
    let its = page(&world);
    let [(target, opens)] = &its.links[..] else {
        panic!("only the one that is there: {:?}", its.links);
    };
    assert!(matches!(target, Target::File { path, line: Some(12) } if &**path == "/w/plan.md"));
    assert!(
        matches!(opens, Opens::Document { line: Some(12), .. }),
        "{opens:?}"
    );
    // The same rows once more are no news.
    near(&mut world, &row);
    assert_eq!(page(&world).links_came, 1);

    let end = world.opens_over_the_chat(OpenDocument::Linked {
        from: LinkIn::Chat(its.links_of.clone().expect("its chat")),
        link: Box::new(opens.clone()),
    });
    world.run(5 * SECOND);
    assert_eq!(world.screens.ends[&end], End::Done);
    assert_eq!(world.shown_bytes(), b"# A plan\n");
    world.comes_back_to(View::Chat);
    world.run(SECOND);

    // A link in words that come later is asked about, too, and a page that was lost gets all of it again.
    world.library.has(0, "/w/more.md", b"More\n".to_vec());
    world.in_the_chat(&ada, |chat| chat.words("See [more](/w/more.md) for it. "));
    world.run(5 * SECOND);
    let row = last(&world).key.clone();
    near(&mut world, &row);
    assert_eq!(page(&world).links.len(), 2);
    world.core().next(Some(View::Chat));
    world.run(3 * SECOND);
    assert!(!page(&world).links.is_empty());
}
