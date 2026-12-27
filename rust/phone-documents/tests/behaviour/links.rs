//! Which links of a chat open.

use phone_documents::*;

use crate::support::{MINUTE, SECOND, png, sha, text};
use crate::world::{Fate, World, chat, computer, row};

const ART: &str = "art_00000001";

fn away(mut row: Row) -> Row {
    row.on_screen = false;
    row
}

#[test]
fn a_link_is_plain_text_until_the_computer_has_said_that_its_there() {
    let mut world = World::new(1);
    world.has(0, "/w/a.rs", text(1, 300));
    let words = "[a](/w/a.rs:12) [b](/w/b.rs) [c](https://example.com) [d](d.rs)";
    world.rows(0, vec![row("m1", words, vec![])]);
    let shown = |world: &World| world.documents.shown(&chat(0), &links(words));
    let web = Opens::Web {
        address: "https://example.com".into(),
        misled: None,
    };
    let before: Vec<_> = shown(&world).into_iter().map(|(_, opens)| opens).collect();
    assert_eq!(before, [Opens::Not, Opens::Not, web.clone(), Opens::Not]);
    assert_eq!(world.work.rows, 0);
    world.all_ends();
    let file = Opens::Document {
        source: Source::File {
            computer: computer(0),
            path: "/w/a.rs".into(),
        },
        line: Some(12),
        size: Some(300),
        name: Some("a.rs".into()),
    };
    let after = shown(&world);
    assert_eq!(after[0], (0..15, file));
    assert_eq!((&after[1].1, &after[2].1), (&Opens::Not, &web));
    assert_eq!(world.work.rows, 1);
}

#[test]
fn files_are_asked_about_together_32_at_most() {
    let mut world = World::new(1);
    let words: String = (0..500)
        .map(|n| format!("[x](/w/f{n}.rs:{n}) [again](/w/f{n}.rs) "))
        .collect();
    for n in 0..500 {
        world.has(0, &format!("/w/f{n}.rs"), "words");
    }
    world.rows(0, vec![row("m1", &words, vec![])]);
    assert_eq!(world.asked.len(), 1);
    world.all_ends();
    assert_eq!(world.work.statuses, 16);
    assert!((0..500).all(|n| world.is_chip(0, &format!("/w/f{n}.rs:7"))));
}

#[test]
fn nothing_is_asked_for_rows_that_nobody_sees() {
    let mut world = World::silent(1);
    world.rows(0, vec![row("m1", "[x](/w/a.rs)", vec![])]);
    world.rows(0, vec![row("m2", "[x](/w/b.rs)", vec![])]);
    world.up(0);
    assert_eq!(world.params(0)["paths"], serde_json::json!(["/w/b.rs"]));
    world.leave(0);
    assert!(world.asked.is_empty());
}

#[test]
fn no_is_asked_again_after_five_minutes_and_only_on_the_screen() {
    let mut world = World::new(1);
    let rows = vec![row("m1", "[x](/w/a.rs)", vec![])];
    world.rows(0, rows.clone());
    world.all_ends();
    world.has(0, "/w/a.rs", "words");
    world.wait(5 * MINUTE - 1);
    assert_eq!(world.work.statuses, 1);
    // It's near and not on the screen.
    world.rows(0, rows.iter().cloned().map(away).collect());
    world.wait(20 * MINUTE);
    assert_eq!(world.work.statuses, 1);
    assert_eq!(world.documents.wake_at(), None);
    world.rows(0, rows);
    world.all_ends();
    assert_eq!(world.work.statuses, 2);
    assert!(world.is_chip(0, "/w/a.rs"));
    // Yes holds as long as the chat is open.
    world.wait(60 * MINUTE);
    assert_eq!(world.work.statuses, 2);
}

#[test]
fn no_answer_is_no_no() {
    let mut world = World::new(1);
    world.has(0, "/w/a.rs", "words");
    world.rows(0, vec![row("m1", "[x](/w/a.rs)", vec![])]);
    world.answer(0, Fate::Lost);
    world.wait(30 * SECOND - 1);
    assert_eq!(world.work.statuses, 1);
    world.wait(1);
    world.answer(0, Fate::NotNow);
    assert_eq!(world.work.statuses, 2);
    // The computer comes back, and nobody waits for the half minute.
    world.up(0);
    assert_eq!(world.work.statuses, 3);
    world.down(0);
    world.wait(10 * MINUTE);
    world.up(0);
    world.all_ends();
    assert!(world.is_chip(0, "/w/a.rs"));
}

/// The app has just started: the chat stands there from the storage before any computer answers.
#[test]
fn links_open_as_soon_as_the_computer_is_there() {
    let mut world = World::silent(1);
    world.has(0, "/w/a.rs", "words");
    world.has_artifact(0, ART, "report", "words");
    world.rows(0, vec![row("m1", "[x](/w/a.rs) [y](art_00000001)", vec![])]);
    world.wait(MINUTE);
    world.up(0);
    world.all_ends();
    assert!(world.is_chip(0, "/w/a.rs") && world.is_chip(0, ART));
}

#[test]
fn a_refusal_of_the_whole_question_is_a_no() {
    let mut world = World::new(1);
    world.rows(0, vec![row("m1", "[x](/w/a.rs)", vec![])]);
    let asked = world.asked.remove(0);
    world.event(Event::Answered(
        asked.ask,
        Some(Answer::Refused("fed_not_exposed".into())),
    ));
    world.wait(5 * MINUTE - 1);
    assert_eq!(world.work.statuses, 1);
}

#[test]
fn an_artifact_opens_by_what_it_is_and_where_it_is() {
    let mut world = World::new(3);
    world.has_artifact(0, ART, "The report", text(1, 77));
    world.has_artifact(0, "art_00000002", "The run", "");
    world.has_artifact(0, "art_00000003", "The editor", "");
    let artifacts = &mut world
        .computers
        .get_mut(&computer(0))
        .expect("there")
        .artifacts;
    artifacts.get_mut("art_00000002").expect("there").leads =
        Some("https://example.com/run".into());
    artifacts.get_mut("art_00000003").expect("there").leads = Some("vscode://x".into());
    world.has_artifact(2, "art_00000004", "Of another Fonso", "words");
    let words =
        "[a](art_00000001) [b](art_00000002) [c](art_00000003) [d](art_00000004) [e](art_00000005)";
    world.rows(0, vec![row("m1", words, vec![])]);
    assert_eq!(world.asked.len(), 4, "at most four at once");
    world.all_ends();
    let Opens::Document { size, name, .. } = world.opens(0, ART) else {
        panic!("it opens")
    };
    assert_eq!((size, name.as_deref()), (Some(77), Some("The report")));
    assert_eq!(
        world.opens(0, "art_00000002"),
        Opens::Web {
            address: "https://example.com/run".into(),
            misled: None
        }
    );
    assert_eq!(world.opens(0, "art_00000003"), Opens::Not);
    let Opens::Document { source, .. } = world.opens(0, "art_00000004") else {
        panic!("it opens")
    };
    let elsewhere = Source::Artifact {
        computer: computer(2),
        id: "art_00000004".into(),
    };
    assert_eq!(source, elsewhere);
    assert_eq!(world.opens(0, "art_00000005"), Opens::Not);
    assert_eq!(world.work.stats, 5 + 2 * 2);
    // The one that leads nowhere is asked for again, and nobody else.
    world.wait(5 * MINUTE);
    world.all_ends();
    assert_eq!(world.work.stats, 5 + 4 + 1 + 3);
}

#[test]
fn the_label_of_each_link_counts_when_one_artifact_resolves() {
    let mut world = World::new(1);
    world.has_artifact(0, ART, "The run", "");
    let address = "https://example.org/run";
    world
        .computers
        .get_mut(&computer(0))
        .unwrap()
        .artifacts
        .get_mut(ART)
        .unwrap()
        .leads = Some(address.into());
    let words =
        "[**example.com**](art_00000001) [example.org](art_00000001) [the run](art_00000001)";
    let links = links(words);
    let shown = |world: &World| {
        world
            .documents
            .shown(&chat(0), &links)
            .into_iter()
            .map(|(_, opens)| opens)
            .collect::<Vec<_>>()
    };
    world.rows(0, vec![row("m1", words, vec![])]);
    assert_eq!(shown(&world), [Opens::Not, Opens::Not, Opens::Not]);
    assert_eq!(world.asked.len(), 1);
    world.all_ends();
    let after = shown(&world);
    let Opens::Web {
        address: actual,
        misled: Some(warning),
    } = &after[0]
    else {
        panic!("a warning for the first label: {after:?}")
    };
    assert_eq!(actual.as_ref(), address);
    assert_eq!(
        (&*warning.says, &*warning.leads),
        ("example.com", "example.org")
    );
    for opens in &after[1..] {
        assert_eq!(
            opens,
            &Opens::Web {
                address: address.into(),
                misled: None
            }
        );
    }
}

#[test]
fn an_artifact_that_a_silent_computer_may_have_is_asked_for_when_its_back() {
    let mut world = World::new(2);
    world.has_artifact(1, ART, "report", "words");
    world.down(1);
    world.rows(0, vec![row("m1", "[a](art_00000001)", vec![])]);
    world.all_ends();
    assert!(!world.is_chip(0, ART));
    world.up(1);
    world.all_ends();
    assert!(world.is_chip(0, ART));
}

#[test]
fn an_artifact_on_the_phone_needs_no_question() {
    let mut world = World::new(1);
    world.has_artifact(0, ART, "report.md", "words");
    let view = world.open_artifact(0, ART);
    world.all_ends();
    world.close(view);
    world.down(0);
    let stats = world.work.stats;
    world.rows(0, vec![row("m1", "[a](art_00000001)", vec![])]);
    assert!(world.is_chip(0, ART));
    assert_eq!(world.work.stats, stats);
}

#[test]
fn a_question_opens_while_the_bell_has_it() {
    let mut world = World::new(1);
    let ask = "ask_1234abcd";
    world.rows(
        0,
        vec![
            row("m1", "[a](ask_1234abcd)", vec![]),
            row("m2", "words", vec![]),
        ],
    );
    assert_eq!(world.opens(0, ask), Opens::Not);
    world.event(Event::Questions(vec![ask.into()]));
    assert_eq!(
        (world.opens(0, ask), world.work.rows),
        (Opens::Question(ask.into()), 1)
    );
    world.event(Event::Questions(vec![ask.into(), "ask_00000002".into()]));
    assert_eq!(world.work.rows, 1);
    world.event(Event::Questions(vec![]));
    assert_eq!((world.opens(0, ask), world.work.rows), (Opens::Not, 2));
}

#[test]
fn a_chat_that_was_closed_knows_nothing_any_more() {
    let mut world = World::new(1);
    world.has(0, "/w/a.rs", "words");
    let rows = vec![row("m1", "[x](/w/a.rs)", vec![])];
    world.rows(0, rows.clone());
    world.all_ends();
    world.leave(0);
    assert!(!world.is_chip(0, "/w/a.rs"));
    world.rows(0, rows);
    world.all_ends();
    assert_eq!(world.work.statuses, 2);
}

/// A chip whose document is opened is the way for both: nothing is asked twice.
#[test]
fn a_tap_on_a_chip_opens_what_it_names() {
    let mut world = World::new(2);
    let bytes = png(20, 10, 500);
    world.has_artifact(1, ART, "chart", bytes.clone());
    world.rows(0, vec![row("m1", "[a](art_00000001)", vec![])]);
    world.all_ends();
    let Opens::Document { source, line, .. } = world.opens(0, ART) else {
        panic!("it opens")
    };
    let stats = world.work.stats;
    let view = world.open_at(source, line);
    world.all_ends();
    assert_eq!(
        world.work.stats,
        stats + 1,
        "it's asked where it is already known to be"
    );
    assert_eq!(sha(world.shown(view)), sha(&bytes));
}

/// The path is asked about and read as it was written. One on a server is never asked about, however it comes to the phone.
#[test]
fn a_path_of_windows_is_a_chip_and_one_on_a_server_never_is() {
    let path = r"C:\Users\zoe\report.html";
    let mut world = World::new(1);
    world.has(0, path, "<p>words</p>");
    let words = r"[a](C:\Users\zoe\report.html:3) [b](\\\\server\\share\\a.txt) [c](%5C%5Cserver%5Cshare%5Ca.txt)";
    world.rows(0, vec![row("m1", words, vec![])]);
    assert_eq!(world.asked.len(), 1);
    assert_eq!(world.params(0)["paths"], serde_json::json!([path]));
    world.all_ends();
    assert!(world.is_chip(0, r"C:\Users\zoe\report.html:3"));

    let view = world.open_file(0, path);
    assert_eq!(world.params(0)["path"], path);
    world.all_ends();
    assert_eq!(world.shown(view), b"<p>words</p>");
    world.show(view);
    assert_eq!(world.params(0)["path"], path);
    world.all_ends();
    world.drawn(view);

    for server in [r"\\server\share\a.html", "//server/share/a.html"] {
        let view = world.open_file(0, server);
        assert_eq!(world.trouble(view), Trouble::Denied, "{server}");
        assert_eq!(world.page(view).web, None);
        world.event(Event::Page(view));
        world.event(Event::Again(view));
        assert!(world.asked.is_empty(), "{server}");
    }
}
