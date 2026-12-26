//! What the page of a step shows first: a command, a change, a file that was read, or the arguments of any other tool.

use phone_chat::{Copied, First, How, StepLine, TextId, What};
use serde_json::{Value, json};

use crate::desk::{Desk, page_with, whole};
use crate::over::all_lines;

const EXACT: &str = "session.transcript_page";

/// The page of a finished call, read whole.
fn call(tool: &str, arguments: Value, output: &str) -> Desk {
    let page = page_with(&[(tool, "one", arguments, true)]);
    let mut desk = Desk::open("ses", "s", &page);
    desk.tap(0);
    let (number, _) = desk.take(EXACT);
    desk.answer(number, Ok(&whole(&page, &[output])));
    desk
}

/// A change as a person would write it down: the numbers in both files, the sign and the line.
fn change(desk: &Desk) -> Vec<String> {
    let number = |number: &Option<u32>| number.map_or("·".to_owned(), |number| number.to_string());
    let line = |line: &StepLine| match &line.what {
        What::Head(head) => {
            let (nth, of) = head.nth;
            let at = head
                .line
                .map_or(String::new(), |line| format!(" line {line}"));
            let to = head
                .to
                .as_ref()
                .map_or(String::new(), |to| format!(" to {to}"));
            let what = head
                .at
                .as_ref()
                .map_or(String::new(), |at| format!(" in {at}"));
            let how = match head.how {
                How::Changed => "",
                How::Written => " written",
                How::Deleted => " deleted",
            };
            let numbers = if head.is_numbered {
                ""
            } else {
                " without numbers"
            };
            format!(
                "{nth}/{of} {}{to}{at}{what}{how} +{} -{}{numbers}",
                head.path, head.added, head.removed
            )
        }
        What::Same { old, new } => format!("{} {}   {}", number(old), number(new), line.text),
        What::Gone(old) => format!("{} - {}", number(old), line.text),
        What::New(new) => format!("{} + {}", number(new), line.text),
        What::GoneUnseen { from, to } => format!("{from}..{to} -"),
        other => panic!("{other:?}"),
    };
    all_lines(&desk.chats, TextId::Change)
        .iter()
        .map(line)
        .collect()
}

fn changed(tool: &str, arguments: Value) -> Vec<String> {
    let desk = call(tool, arguments, "done");
    assert!(
        matches!(desk.step().first, First::Change(_)),
        "{:?}",
        desk.step().first
    );
    assert!(
        desk.step().output.is_none(),
        "it would only say what stands above already"
    );
    change(&desk)
}

#[test]
fn an_edit_by_its_words_has_no_numbers_and_invents_none() {
    let arguments = json!({
        "filePath": "/home/ada/harbour-walk/handout.md",
        "oldString": "# Harbour walk\nThe walk takes an hour.\nBring water.",
        "newString": "# Harbour walk\nThe upper path takes 35 minutes.\nBring water.\nAnd a hat.",
    });
    assert_eq!(
        changed("edit", arguments),
        [
            "1/1 ~/harbour-walk/handout.md +2 -1 without numbers",
            "· ·   # Harbour walk",
            "· - The walk takes an hour.",
            "· + The upper path takes 35 minutes.",
            "· ·   Bring water.",
            "· + And a hat.",
        ]
    );
}

#[test]
fn several_edits_by_lines_are_numbered_in_the_new_file() {
    let arguments = json!({"path": "a.rs", "edits": [
        {"startLine": 5, "endLine": 7, "content": "one\n"},
        {"startLine": 20, "endLine": 20, "content": "two\nthree"},
        {"startLine": 30, "endLine": 31, "content": ""},
        {"oldString": "four", "newString": ""},
    ]});
    let desk = call("edit", arguments.clone(), "done");
    let First::Change(all) = &desk.step().first else {
        panic!()
    };
    assert_eq!(
        (all.files, all.changes, all.added, all.removed),
        (1, 4, 3, 7)
    );
    assert_eq!(all.path.as_deref(), Some("a.rs"));
    assert_eq!(
        change(&desk),
        [
            "1/4 a.rs line 5 +1 -3",
            "5..7 -",
            "5 + one",
            "2/4 a.rs line 20 +2 -1",
            "20..20 -",
            "18 + two",
            "19 + three",
            "3/4 a.rs line 30 +0 -2",
            "30..31 -",
            "4/4 a.rs +0 -1 without numbers",
            "· - four",
        ]
    );
    let Some(Copied::Text { text, .. }) = desk.chats.step_copy(TextId::Change) else {
        panic!()
    };
    assert_eq!(
        text,
        "a.rs\n+ one\na.rs\n+ two\n+ three\na.rs\na.rs\n- four\n"
    );
}

#[test]
fn a_written_file_and_a_function_written_anew() {
    assert_eq!(
        changed("write", json!({"path": "a.rs", "content": "one\r\ntwo\n"})),
        ["1/1 a.rs line 1 written +2 -0", "1 + one", "2 + two",]
    );
    assert_eq!(
        changed(
            "edit",
            json!({"path": "a.rs", "symbol": "walk", "content": "fn walk() {}"})
        ),
        ["1/1 a.rs in walk +1 -0 without numbers", "· + fn walk() {}",]
    );
}

#[test]
fn a_patch_of_several_files() {
    let patch = "*** Begin Patch\n*** Update File: src/a.rs\n*** Move to: src/b.rs\n@@ fn walk()\n one\n-two\n+three\n@@\n+four\n\
        *** Add File: c.md\n+# Title\n+--- not a head\n*** Delete File: d.txt\n*** End Patch\n";
    assert_eq!(
        changed("apply_patch", json!({"patchText": patch})),
        [
            "1/4 src/a.rs to src/b.rs in fn walk() +1 -1 without numbers",
            "· ·   one",
            "· - two",
            "· + three",
            "2/4 src/a.rs to src/b.rs +1 -0 without numbers",
            "· + four",
            "3/4 c.md line 1 written +2 -0",
            "1 + # Title",
            "2 + --- not a head",
            "4/4 d.txt deleted +0 -0 without numbers",
        ]
    );
}

#[test]
fn a_patch_that_diff_has_written_has_numbers() {
    let patch = "diff --git a/walk.md b/walk.md\n--- a/walk.md\n+++ b/walk.md\n@@ -7,3 +7,3 @@ Harbour\n # Harbour walk\n-The walk\n\
        +The path\n \n@@ -20 +20,2 @@\n--- a line that begins with two signs\n+++ another one\n+last\n\\ No newline at end of file\n";
    assert_eq!(
        changed("patch", json!({"patch": patch})),
        [
            "1/2 walk.md line 7 in Harbour +1 -1",
            "7 7   # Harbour walk",
            "8 - The walk",
            "8 + The path",
            "9 9   ",
            "2/2 walk.md line 20 +2 -1",
            "20 - -- a line that begins with two signs",
            "20 + ++ another one",
            "21 + last",
        ]
    );
}

#[test]
fn a_change_of_a_hundred_thousand_lines_comes_in_windows_too() {
    let old: String = (0..50_000).map(|nth| format!("old {nth}\n")).collect();
    let new: String = (0..50_000).map(|nth| format!("new {nth}\n")).collect();
    let desk = call(
        "edit",
        json!({"path": "a.rs", "oldString": old, "newString": new}),
        "done",
    );
    assert!(format!("{:?}", desk.step()).len() < 2_000);
    assert_eq!(all_lines(&desk.chats, TextId::Change).len(), 100_001);
}

#[test]
fn a_change_that_failed_says_why() {
    let page = page_with(&[(
        "edit",
        "one",
        json!({"path": "a.rs", "oldString": "a", "newString": "b"}),
        true,
    )]);
    let mut desk = Desk::open("ses", "s", &page);
    desk.tap(0);
    let mut answer = whole(&page, &["the words aren't in the file"]);
    answer["result"]["messages"][0]["parts"][0]["isError"] = true.into();
    let (number, _) = desk.take(EXACT);
    desk.answer(number, Ok(&answer));
    let output = desk.step().output.clone().unwrap();
    assert_eq!(
        (output.has_failed, output.text.whole.as_deref()),
        (true, Some("the words aren't in the file"))
    );
}

#[test]
fn a_command_with_its_folder_and_what_it_is_for() {
    let arguments = json!({
        "command": "cd out &&\npdfinfo -box handout.pdf", "workdir": "/Users/ada/harbour-walk",
        "description": "Check the page size", "timeout": 5_000,
    });
    // The harness has put the name of its provider before the tool's.
    for tool in ["bash", "mcp__aft__bash", "aft_bash"] {
        let desk = call(tool, arguments.clone(), "ok");
        let First::Command {
            command,
            folder,
            about,
        } = &desk.step().first
        else {
            panic!("{tool}")
        };
        assert_eq!((command.lines, command.whole.as_deref()), (2, None));
        assert_eq!(folder.as_deref(), Some("~/harbour-walk"));
        assert_eq!(
            about.as_ref().unwrap().whole.as_deref(),
            Some("Check the page size")
        );
        let lines = all_lines(&desk.chats, TextId::Command);
        assert_eq!(lines[1].text, "pdfinfo -box handout.pdf");
    }
}

#[test]
fn a_file_that_was_read_and_which_lines() {
    let lines = |arguments: Value| match &call("read", arguments, "text").step().first {
        First::Read { lines, .. } => *lines,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        lines(json!({"path": "a", "startLine": 3, "endLine": 9})),
        Some((3, Some(9)))
    );
    assert_eq!(lines(json!({"path": "a", "startLine": 3})), Some((3, None)));
    assert_eq!(
        lines(json!({"filePath": "a", "offset": 100, "limit": 50})),
        Some((100, Some(149)))
    );
    assert_eq!(lines(json!({"filePath": "a"})), None);
}

#[test]
fn a_known_tool_shows_its_arguments_as_a_person_looks_for_them() {
    let shown = |tool: &str, arguments: Value| {
        let desk = call(tool, arguments, "text");
        let First::Fields(fields) = desk.step().first.clone() else {
            panic!("{:?}", desk.step().first)
        };
        let fields = fields.into_iter().map(|field| {
            let value = all_lines(&desk.chats, field.value.id);
            let value: Vec<&str> = value.iter().map(|line| line.text.trim()).collect();
            format!("{}: {}", field.name, value.join(""))
        });
        fields.collect::<Vec<_>>()
    };
    let search =
        json!({"includeTests": false, "topK": 5, "query": "ramp", "path": "", "hint": "not shown"});
    assert_eq!(
        shown("search", search),
        ["Query: ramp", "Results: 5", "Include tests: false"]
    );
    let grep = json!({"include": "*.md", "path": "docs", "pattern": "ramp"});
    assert_eq!(
        shown("grep", grep),
        ["Pattern: ramp", "Path: docs", "Include: *.md"]
    );
    let zoom = json!({"symbols": ["walk", "run"], "path": "a.rs"});
    assert_eq!(
        shown("aft_zoom", zoom),
        ["Path: a.rs", "Symbols: [\"walk\",\"run\"]"]
    );
    let task = json!({"prompt": "Look at it.", "subagent_type": "mason"});
    assert_eq!(
        shown("task", task),
        ["Worker: mason", "Prompt: Look at it."]
    );
}

#[test]
fn an_unknown_tool_shows_its_arguments_as_they_are() {
    let desk = call("weather", json!({"where": "harbour", "days": 3}), "sunny");
    let First::Arguments(arguments) = &desk.step().first else {
        panic!()
    };
    assert_eq!(
        arguments.whole.as_deref(),
        Some(r#"{"where":"harbour","days":3}"#)
    );
    assert_eq!(
        call("weather", json!({}), "sunny").step().first,
        First::Nothing
    );
}

#[test]
fn the_step_uses_the_computers_structured_input() {
    let mut page = page_with(&[("read", "one", json!({"path": "raw.txt"}), false)]);
    page["result"]["messages"][0]["parts"][0]["input"] = json!({"path": "input.txt"});
    let mut desk = Desk::open("ses", "s", &page);
    desk.tap(0);
    assert!(matches!(&desk.step().first, First::Read { path, .. } if path == "input.txt"));
    assert!(!desk.step().is_shortened);
}

#[test]
fn a_complete_arguments_object_does_not_need_separate_input() {
    let page = page_with(&[("read", "one", json!({"path": "whole.txt"}), true)]);
    let mut desk = Desk::open("ses", "s", &page);
    desk.tap(0);
    assert!(matches!(&desk.step().first, First::Read { path, .. } if path == "whole.txt"));
    assert!(!desk.step().is_shortened);
}

#[test]
fn incomplete_json_stays_hidden_while_a_call_runs() {
    let mut page = page_with(&[("bash", "one", json!({}), false)]);
    let part = &mut page["result"]["messages"][0]["parts"][0];
    part["arguments"] = r#"{"command":"echo"#.into();
    let mut desk = Desk::open("ses", "s", &page);
    desk.tap(0);
    assert_eq!(desk.step().first, First::Nothing);
}

#[test]
fn shortened_arguments_say_so_until_the_whole_ones_come() {
    let long = "x".repeat(5_000);
    let page = page_with(&[("bash", "one", json!({ "command": long }), true)]);
    let mut short = page.clone();
    let part = &mut short["result"]["messages"][0]["parts"][0];
    part["arguments"] = format!("{{\"command\":\"{}", "x".repeat(2_000)).into();
    part["argumentsTruncated"] = true.into();
    let mut desk = Desk::open("ses", "s", &short);
    desk.tap(0);
    let First::Arguments(arguments) = &desk.step().first else {
        panic!("{:?}", desk.step().first)
    };
    assert!(desk.step().is_shortened);
    assert_eq!(arguments.bytes, 2_000 + r#"{"command":""#.len() as u64);
    let (number, _) = desk.take(EXACT);
    desk.answer(number, Ok(&whole(&page, &["done"])));
    let First::Command { command, .. } = desk.step().first.clone() else {
        panic!()
    };
    assert!(!desk.step().is_shortened && command.bytes == 5_000);
}
