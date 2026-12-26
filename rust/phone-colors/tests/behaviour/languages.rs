//! Every language once, and all the words for them.

use std::collections::BTreeSet;

use phone_colors::{Kind, Language};
use rune_highlights::Lang;

use crate::{code, said};

const LINES: &str = include_str!("../../fixtures/languages.txt");
const KINDS: &str = include_str!("../../fixtures/kinds.txt");

/// A newer version of Rune may read a line in another way. Then this shows what has changed, and somebody looks at it
/// before the file is written anew.
#[test]
fn one_line_of_each_language_has_the_kinds_that_were_written_down() {
    let mut now = String::new();
    let mut names = BTreeSet::new();
    for line in LINES.lines() {
        let (word, text) = line.split_once(" = ").expect("a language and a line");
        let mut code = code(word);
        code.add(text);
        let parts = code.parts(0..1).remove(0);
        assert!(!parts.is_empty(), "nothing is known about a line of {word}");
        now += &format!("{word}: {}\n", said(text, &parts));
        names.insert(Language::of_word(word).expect("a language").name());
    }
    let known: BTreeSet<_> = Lang::all().map(Lang::name).collect();
    assert_eq!(names, known, "a language has no line");
    assert!(now == KINDS, "the kinds are now:\n{now}");
}

#[test]
fn every_word_that_rune_knows_leads_to_its_language() {
    let mut count = 0;
    for (word, language) in Lang::aliases() {
        let found = Language::of_word(&word.to_uppercase()).map(Language::name);
        assert_eq!(found, Some(language.name()), "{word}");
        count += 1;
    }
    assert!(count > 200, "only {count} words");
}

#[test]
fn the_usual_other_words_are_known() {
    let words = [
        ("js", "javascript"),
        ("sh", "bash"),
        ("yml", "yaml"),
        ("py", "python"),
        ("python3", "python"),
        ("rs", "rust"),
        ("rust,ignore", "rust"),
        ("js {1,3-4}", "javascript"),
        ("python title=\"a.py\"", "python"),
        ("language-ts", "typescript"),
        ("{.kotlin .numbers}", "kotlin"),
        ("c++", "cpp"),
        ("C#", "csharp"),
        ("objective-c++", "objective-c"),
        ("postgresql", "sql"),
        ("typescriptreact", "tsx"),
        ("  json\n", "json"),
    ];
    for (word, language) in words {
        assert_eq!(
            Language::of_word(word).map(Language::name),
            Some(language),
            "{word}"
        );
    }
}

#[test]
fn a_word_for_plain_text_or_for_nothing_is_no_language() {
    for word in [
        "",
        " ",
        "text",
        "plain",
        "txt",
        "plaintext",
        "log",
        "console",
        "mermaid",
        "harbour",
        "{",
        "{.}",
        "language-",
        "日本",
        "ärger-ärger",
    ] {
        assert_eq!(Language::of_word(word), None, "{word:?}");
    }
}

#[test]
fn a_file_is_known_by_its_name() {
    let files = [
        ("/home/ada/boats/src/main.rs", Some("rust")),
        ("C:\\boats\\Program.cs", Some("csharp")),
        ("Dockerfile", Some("dockerfile")),
        ("dockerfile.build", Some("dockerfile")),
        ("boats/Makefile", Some("makefile")),
        ("CMakeLists.txt", Some("cmake")),
        (".zshrc", Some("bash")),
        ("Cargo.lock", Some("toml")),
        ("a.b.yml", Some("yaml")),
        ("notes.txt", None),
        ("page.ps", None),
        ("rust", None),
        ("boats.rs/", None),
        ("", None),
        (".", None),
    ];
    for (file, language) in files {
        assert_eq!(
            Language::of_file(file).map(Language::name),
            language,
            "{file}"
        );
    }
}

/// The table of colors is written for these names. A name that is missing takes the color of the one before its last dot.
#[test]
fn the_kinds_have_the_names_that_the_colors_are_made_for() {
    let names: Vec<_> = Kind::all().map(Kind::name).collect();
    assert_eq!(names.len(), 73);
    assert_eq!(names[0], "none");
    for name in [
        "attribute",
        "boolean",
        "comment",
        "constant",
        "function",
        "keyword",
        "number",
        "operator",
        "property",
        "punctuation",
        "string",
        "tag",
        "type",
        "variable",
    ] {
        assert!(names.contains(&name), "{name}");
    }
    assert!(
        Kind::all()
            .enumerate()
            .all(|(number, kind)| usize::from(kind.number()) == number)
    );
}
