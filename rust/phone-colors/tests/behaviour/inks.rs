//! The sixteen meanings, and how few parts a page of code has.

use phone_colors::{Code, Kind, Language, MOST_PARTS, inks};
use phone_words::{Ink, Style, Styled};

fn language(word: &str) -> Language {
    Language::of_word(word).expect("a language")
}

/// Each part with its words.
fn drawn(word: &str, text: &str) -> Vec<(Ink, String)> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let its = |styled: &Styled| {
        let Style::Ink(ink) = styled.style else {
            panic!("{styled:?}");
        };
        let words = &units[styled.letters.start as usize..styled.letters.end as usize];
        (ink, String::from_utf16(words).expect("whole letters"))
    };
    inks(language(word), text).iter().map(its).collect()
}

#[test]
fn a_piece_of_rust() {
    let text = "// é 🙂 one\n// two\nlet name = \"a\\n\";\n";
    let parts = drawn("rust", text);
    assert_eq!(parts[0], (Ink::Comment, "// é 🙂 one\n// two".into()));
    assert_eq!(parts[1].0, Ink::Keyword);
    assert_eq!(parts[1].1.trim(), "let");
    let of = |ink| parts.iter().filter(|(its, _)| *its == ink).count();
    assert_eq!((of(Ink::String), of(Ink::Number)), (2, 1), "{parts:?}");
    assert!(
        !parts.iter().any(|(_, words)| words.contains("name")),
        "{parts:?}"
    );
}

/// Neighbors that mean the same are one part, and one that means something else, or a word without a meaning, parts them.
#[test]
fn neighbors_are_joined() {
    let parts = drawn("rust", "((a)) (( [] ))\n  ))");
    assert_eq!(parts.len(), 2, "{parts:?}");
    assert_eq!(parts[1].1, ")) (( [] ))\n  ))");
}

/// Every kind is found in the table, itself or by its beginning, or is one that looks like the text.
#[test]
fn every_kind_has_its_meaning() {
    let without: Vec<&str> = (Kind::all().filter(|kind| kind.ink().is_none()))
        .map(Kind::name)
        .filter(|name| {
            let first = name.split('.').next().unwrap_or_default();
            let like_the_text = [
                "background",
                "embedded",
                "emphasis",
                "foreground",
                "none",
                "text",
                "variable",
            ];
            !like_the_text.contains(&first)
        })
        .collect();
    assert_eq!(without, [""; 0], "kinds that nobody has thought of");
    assert!(Kind::all().all(|kind| kind.ink() != Some(Ink::Parameter)));
}

/// Two hundred lines of a program as people write it. A screen measures and draws each part by itself.
#[test]
fn a_page_of_code_has_few_parts() {
    let text = include_str!("../../fixtures/ordinary.rs.txt");
    assert_eq!(text.lines().count(), 200);
    let parts = inks(language("rust"), text);
    println!("{} parts", parts.len());
    assert!(
        (300..=1_300).contains(&parts.len()),
        "{} parts",
        parts.len()
    );
}

/// What a machine has written gets colors up to the end of a line, and none behind it.
#[test]
fn too_many_parts_end_with_a_line() {
    let line = "1,\"a\",".repeat(100);
    let text = format!("{line}\n").repeat(40);
    let parts = inks(language("js"), &text);
    assert!(
        parts.len() <= MOST_PARTS && parts.len() > MOST_PARTS - 1_000,
        "{}",
        parts.len()
    );
    let end = parts.last().expect("some").letters.end as usize;
    assert_eq!(
        end % (line.len() + 1),
        line.len(),
        "the last line is a whole one"
    );
}

/// Lines of a file get the same meanings as the whole text, but for what goes over the end of a line.
#[test]
fn single_lines() {
    let text = "/* one\ntwo */ 1\n";
    let lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut code = Code::new(language("js"));
    lines.iter().for_each(|line| code.add(line));
    let inks = code.inks(0..2);
    assert_eq!(
        inks[0],
        [Styled {
            letters: 0..6,
            style: Style::Ink(Ink::Comment)
        }]
    );
    assert_eq!(inks[1].len(), 2);
    assert_eq!(inks[1][0].letters.start, 0);
}
