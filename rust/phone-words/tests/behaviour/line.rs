//! Short texts that are no reply, such as a step on a Fonso's board: only links and marks among the words are read.

use phone_words::{Style, Target, among_words};

/// The text with its styles written into it: `[b:…]` for bold words, `[web …:…]` for a link, and so on.
fn drawn(source: &str) -> String {
    let text = among_words(source);
    let units: Vec<u16> = text.text.encode_utf16().collect();
    let mut out = String::new();
    for at in 0..=units.len() {
        let ends = text
            .styles
            .iter()
            .filter(|its| its.letters.end as usize == at);
        ends.for_each(|_| out.push(']'));
        for its in text
            .styles
            .iter()
            .filter(|its| its.letters.start as usize == at)
        {
            out.push('[');
            out.push_str(&match &its.style {
                Style::Strong => "b:".to_owned(),
                Style::Emphasis => "i:".to_owned(),
                Style::Strikethrough => "s:".to_owned(),
                Style::Code => "c:".to_owned(),
                Style::Link { target, .. } => match target {
                    Target::Web { address: to, .. } => format!("web {to}:"),
                    Target::File { path, line } => format!("file {path} {line:?}:"),
                    Target::Artifact { id, .. } => format!("artifact {id}:"),
                    Target::Question(id) => format!("question {id}:"),
                    Target::Nothing => panic!("a link to nothing"),
                },
                other => panic!("{other:?} among these words"),
            });
        }
        // Half of a character that takes two UTF-16 units can't be written. No text that is drawn here has one.
        out.extend(
            units
                .get(at)
                .and_then(|unit| char::from_u32((*unit).into())),
        );
    }
    out
}

#[test]
fn each_link_that_the_phone_can_open_has_its_place_and_its_target() {
    assert_eq!(
        drawn(
            "Read [the draft](/Users/ada/a%20plan/draft.md:12), then [this](https://example.org/x)"
        ),
        "Read [file /Users/ada/a plan/draft.md Some(12):the draft], then [web https://example.org/x:this]"
    );
    assert_eq!(
        drawn(
            "[why](ask_1234abcd4e7a3b05) and [the report](art_12ab34cd) at https://example.org/y."
        ),
        "[question ask_1234abcd4e7a3b05:why] and [artifact art_12ab34cd:the report] at \
         [web https://example.org/y:https://example.org/y]."
    );
}

/// Links to a work item, an approval, a relative path, and addresses that are none of the web. The phone opens none of them.
#[test]
fn a_link_to_nowhere_is_only_words() {
    for to in [
        "wi_12ab34cd",
        "el_12ab34cd",
        "notes/draft.md",
        "mailto:ada@example.org",
        "javascript:x",
    ] {
        assert_eq!(
            drawn(&format!("See [it]({to}) soon")),
            "See it soon",
            "{to}"
        );
    }
}

#[test]
fn simple_marks_go_and_lie_over_the_words() {
    assert_eq!(
        drawn("**Ship** it, *slowly*, not ~~today~~ `now` and __[here](https://x.y/)__"),
        "[b:Ship] it, [i:slowly], not [s:today] [c:now] and [b:[web https://x.y/:here]]"
    );
    assert_eq!(drawn("_\"Quoted\"_ first"), "[i:\"Quoted\"] first");
    // Signs that mark nothing are signs.
    assert_eq!(
        drawn("2 * 3 * 4, a_b_c, [x], 5 < 6 & 7"),
        "2 * 3 * 4, a_b_c, [x], 5 < 6 & 7"
    );
}

/// In a whole document these would begin a quote, a list, a heading, a piece of code or a table.
#[test]
fn what_begins_a_block_elsewhere_stays_as_it_is_written() {
    for source in [
        "> 5 ms is too slow, *said",
        "1. [x",
        "- one *",
        "# 12 & 13",
        "    four blanks *",
        "---",
        "```rust",
        "[a]: https",
        "| a | b |\n|---|---|\n| [1 | 2 |",
        "",
        "\n\nA *",
    ] {
        assert_eq!(drawn(source), source, "{source:?}");
    }
    assert_eq!(
        drawn("- [a](https://x.y/)\n- **b**"),
        "- [web https://x.y/:a]\n- [b:b]"
    );
}

/// Places are counted in UTF-16 units, as Android does.
#[test]
fn places_count_what_stands_before_them() {
    let text = among_words("  \u{1F331} grün **ja**\n\u{1F331} [so](https://x.y/)");
    assert_eq!(text.text, "  \u{1F331} grün ja\n\u{1F331} so");
    let places: Vec<_> = text.styles.iter().map(|its| its.letters.clone()).collect();
    assert_eq!(places, [10..12, 16..18]);
}

/// Words are never lost, whatever somebody writes.
#[test]
fn no_letter_is_lost() {
    let signs = [
        "*",
        "_",
        "`",
        "[",
        "]",
        "(",
        ")",
        "~",
        "<",
        ">",
        "&",
        "\\",
        " ",
        "\n",
        "a",
        "ß",
        "\u{1F331}",
        "://",
        "#",
        "!",
        "|",
    ];
    let mut number = 7_u64;
    for _ in 0..20_000 {
        let mut source = String::new();
        for _ in 0..12 {
            number = number
                .wrapping_mul(0x5851_F42D_4C95_7F2D)
                .wrapping_add(0x1405_7B7E_F767_814F);
            source.push_str(signs[(number >> 33) as usize % signs.len()]);
        }
        let text = among_words(&source);
        let letters = |text: &str| {
            text.chars()
                .filter(|sign| "aß\u{1F331}".contains(*sign))
                .count()
        };
        let of_links: usize = text
            .styles
            .iter()
            .filter(|its| matches!(its.style, Style::Link { .. }))
            .count();
        assert!(
            of_links > 0 || letters(&text.text) == letters(&source) || source.contains(['(', '<']),
            "{source:?}: {text:?}"
        );
        let units = text.text.encode_utf16().count() as u32;
        assert!(
            text.styles
                .iter()
                .all(|its| its.letters.start <= its.letters.end && its.letters.end <= units)
        );
    }
}
