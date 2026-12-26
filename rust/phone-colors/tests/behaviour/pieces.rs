//! It doesn't matter in which pieces the lines come and are asked for.

use phone_colors::Kind;
use rune_highlights::{Highlighter, Lang};

use crate::{all, code, said};

/// Remarks, texts and other languages that go over several lines, with signs that take one, two and four bytes.
const TEXTS: &[(&str, &str)] = &[
    (
        "rust",
        "/* one\n/* two */\n still */ let a = r#\"\nfn x() {}\n\"#;\n// 🚢 ship\nlet b = 'ß'; let c = \"🚢\"; // end\n",
    ),
    (
        "javascript",
        "const a = `one ${1 +\n 2} two\n`;\n/* open\n\n close */ a()",
    ),
    (
        "python",
        "\"\"\"Words\nif True:\n\"\"\"\ndef f():\n    return '''\n日本\n''' + str(1)",
    ),
    (
        "html",
        "<style>\n.a { color: red }\n</style>\n<script>\nlet a = 1; /* x\n*/\n</script>\n<!-- a\nb --> <p>",
    ),
    (
        "markdown",
        "# One\n```rust\nlet a = 1;\n/* open\n```\nand `code`",
    ),
    ("yaml", "a: |\n  one: two\n  three\nb: 4"),
    ("sql", "SELECT 'one\ntwo', 3 -- four\nFROM five"),
    ("php", "<p>\n<?php\n$a = <<<X\none $b\nX;\n?>\n<b>"),
];

#[test]
fn the_kinds_are_the_same_whole_line_by_line_and_in_random_pieces() {
    for (word, text) in TEXTS {
        let lines: Vec<_> = text.lines().collect();
        let whole = all(word, &lines, std::iter::once(0..lines.len()));
        assert!(
            whole.iter().flatten().count() > 5,
            "{word} has hardly any kinds"
        );
        let one_by_one = all(word, &lines, (0..lines.len()).map(|line| line..line + 1));
        assert_eq!(one_by_one, whole, "{word}, line by line");
        let backwards = all(
            word,
            &lines,
            (0..lines.len()).rev().map(|line| line..line + 1),
        );
        assert_eq!(backwards, whole, "{word}, from the end");
        let mut chance = 7_u64;
        for _ in 0..50 {
            let mut at = 0;
            let windows = std::iter::from_fn(|| {
                chance = chance
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                let end = (at + 1 + (chance >> 33) as usize % 3).min(lines.len());
                let window = at..end;
                at = end;
                (!window.is_empty()).then_some(window)
            });
            assert_eq!(all(word, &lines, windows), whole, "{word}, in pieces");
        }
    }
}

/// Rune can also read a text in one go, by another way through its rules. Both have to say the same.
#[test]
fn the_kinds_are_those_of_rune_itself() {
    for (word, text) in TEXTS {
        let lines: Vec<_> = text.lines().collect();
        let ours = all(word, &lines, std::iter::once(0..lines.len()));
        let ours: Vec<_> = lines
            .iter()
            .zip(&ours)
            .map(|(line, parts)| said(line, parts))
            .collect();
        let found = Highlighter::new().highlight(Lang::from_name(word).expect("a language"), text);
        let mut begins = 0;
        for (line, ours) in lines.iter().zip(ours) {
            let mut theirs: Vec<(usize, usize, &str)> = Vec::new();
            for (bytes, token) in &found {
                let (start, end) = (bytes.start.max(begins), bytes.end.min(begins + line.len()));
                if start >= end {
                    continue;
                }
                match theirs.last_mut() {
                    Some(last) if last.1 == start && last.2 == token.name() => last.1 = end,
                    _ => theirs.push((start, end, token.name())),
                }
            }
            let theirs = theirs
                .iter()
                .map(|(start, end, name)| format!("{name} {:?}", &text[*start..*end]));
            assert_eq!(ours, theirs.collect::<Vec<_>>().join(", "), "{word}");
            begins += line.len() + 1;
        }
    }
}

#[test]
fn places_are_counted_as_android_counts_them() {
    let mut code = code("rust");
    let line = "\"🚢\" /* ß */ 1";
    code.add(line);
    let parts = code.parts(0..1).remove(0);
    let places: Vec<_> = parts
        .iter()
        .map(|part| (part.units.clone(), part.kind.name()))
        .collect();
    assert_eq!(
        places,
        [(0..5, "string"), (5..13, "comment"), (13..14, "number")]
    );
}

/// Rune takes a lone "\r" for the end of a line. Then each line behind it would get the kinds of the one before.
#[test]
fn a_sign_that_ends_a_line_elsewhere_doesnt_move_the_lines_behind_it() {
    let mut code = code("rust");
    code.add("let a = 1;\r// a\rremark\r");
    code.add("one\ntwo");
    code.add("\"text\"");
    let lines = code.parts(0..3);
    assert_eq!(
        said(
            "let a = 1;\r// a\rremark\r",
            &lines[0][lines[0].len() - 1..]
        ),
        "comment \"// a\\rremark\\r\""
    );
    assert_eq!(said("\"text\"", &lines[2]), "string \"\\\"text\\\"\"");
}

#[test]
fn no_part_has_the_kind_none_and_none_is_empty_or_out_of_order() {
    for (word, text) in TEXTS {
        let lines: Vec<_> = text.lines().collect();
        for (line, parts) in lines
            .iter()
            .zip(all(word, &lines, std::iter::once(0..lines.len())))
        {
            let mut end = 0;
            for part in &parts {
                assert!(
                    part.units.start >= end && part.units.end > part.units.start,
                    "{word}: {line}"
                );
                assert_ne!(Some(part.kind), Kind::all().next());
                end = part.units.end;
            }
            assert!(end as usize <= line.encode_utf16().count());
        }
    }
}
