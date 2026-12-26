//! From a selection on the screen to the bytes of the file, and back.

use phone_documents::{LaidOut, Markdown, Marked, Piece, Plain, Spot, selected};

use crate::support::Random;

fn spot(block: u64, text: u32, letter: u32) -> Spot {
    let piece = Piece { block, text };
    Spot { piece, letter }
}

fn at(block: u64, text: u32, letters: std::ops::Range<u32>) -> Marked {
    let piece = Piece { block, text };
    Marked { piece, letters }
}

const PLAN: &str = "\
We ship in **three weeks**, says [Ada](https://a.example).

- 👍🏽 Then we rest.
- [x] Or `not`.

| When | What |
|------|------|
| May  | rest |

---

> Said so:
>
> | a | b |
> |---|---|
> | c | d |

The end.
";

#[test]
fn the_signs_around_words_belong_to_a_selection_that_goes_across_them() {
    let plan = Markdown::new(PLAN.into());
    let quote = |from, to| selected(&plan, from, to).map(|bytes| &PLAN[bytes]);
    // Inside of the bold words, exactly them, and with something around them.
    assert_eq!(quote(spot(0, 0, 11), spot(0, 0, 16)), Some("three"));
    assert_eq!(quote(spot(0, 0, 11), spot(0, 0, 22)), Some("three weeks"));
    let across = "in **three weeks**, ";
    assert_eq!(quote(spot(0, 0, 8), spot(0, 0, 24)), Some(across));
    // From right to left it's the same.
    assert_eq!(quote(spot(0, 0, 16), spot(0, 0, 11)), Some("three"));
    // A link is quoted with its address once the selection goes across its end.
    let link = "Ada](https://a.example).";
    assert_eq!(quote(spot(0, 0, 29), spot(0, 0, 33)), Some(link));
    // Android counts the thumb and its color as four.
    assert_eq!(quote(spot(1, 0, 0), spot(1, 0, 4)), Some("👍🏽"));
    assert_eq!(quote(spot(1, 0, 5), spot(1, 0, 9)), Some("Then"));
    // Over two pieces, and over the end of one into nothing of the next.
    let two = "rest.\n- [x] Or `not`.";
    assert_eq!(quote(spot(1, 0, 13), spot(1, 1, 7)), Some(two));
    assert_eq!(quote(spot(1, 0, 13), spot(1, 1, 0)), Some("rest."));
    assert_eq!(quote(spot(0, 0, 33), spot(1, 0, 4)), Some("👍🏽"));
    // A picture without a description stands there as one sign.
    let picture = Markdown::new("See ![](plan.png).".into());
    let bytes = selected(&picture, spot(0, 0, 4), spot(0, 0, 5));
    assert_eq!(bytes.map(|bytes| bytes.start), Some(4));
    // Nothing is marked.
    assert_eq!(quote(spot(1, 0, 3), spot(1, 0, 3)), None);
    assert_eq!(quote(spot(0, 0, 33), spot(1, 0, 0)), None);
    assert_eq!(quote(spot(9, 0, 0), spot(9, 0, 3)), None);
}

#[test]
fn of_a_table_and_a_line_across_the_text_there_is_only_the_whole() {
    let plan = Markdown::new(PLAN.into());
    let quote = |from, to| selected(&plan, from, to).map(|bytes| &PLAN[bytes]);
    let table = "| When | What |\n|------|------|\n| May  | rest |";
    assert_eq!(quote(spot(2, 3, 0), spot(2, 3, 2)), Some(table));
    assert_eq!(quote(spot(2, 0, 1), spot(2, 3, 2)), Some(table));
    assert_eq!(quote(spot(3, 0, 0), spot(3, 0, 0)), Some("---"));
    let last = format!("not`.\n\n{table}");
    assert_eq!(quote(spot(1, 1, 3), spot(2, 0, 1)), Some(&*last));
    // One that stands in something else, too.
    let within = "| a | b |\n> |---|---|\n> | c | d |";
    assert_eq!(quote(spot(4, 4, 0), spot(4, 4, 1)), Some(within));
    assert_eq!(quote(spot(4, 0, 0), spot(4, 0, 4)), Some("Said"));
    let to_the_end = format!("{within}\n\nThe");
    assert_eq!(quote(spot(4, 1, 0), spot(5, 0, 3)), Some(&*to_the_end));
}

#[test]
fn a_passage_is_tinted_where_it_is_drawn() {
    let plan = Markdown::new(PLAN.into());
    let place = |words: &str| {
        let start = PLAN.find(words).expect("it's there");
        start..start + words.len()
    };
    assert_eq!(plan.marked(place("weeks")), [at(0, 0, 17..22)]);
    let two = place("we rest.\n- [x] Or");
    assert_eq!(plan.marked(two), [at(1, 0, 10..18), at(1, 1, 0..2)]);
    assert_eq!(plan.marked(place("rest |")), [at(2, 3, 0..4)]);
    assert_eq!(plan.marked(0..PLAN.len()).len(), 1 + 2 + 4 + 5 + 1);
}

/// In a source file the passage is always whole lines, also when a letter was touched or the line is cut on the screen.
#[test]
fn in_a_plain_text_whole_lines_are_marked() {
    let long = "z".repeat(3_000);
    let text = format!("\u{FEFF}one\r\n\r\ntwo\n{long}\nlast");
    let plain = Plain::new(text.as_str().into());
    let quote = |from, to| selected(&plain, from, to).map(|bytes| &text[bytes]);
    assert_eq!(quote(spot(1, 0, 1), spot(1, 0, 2)), Some("one"));
    let three = "one\r\n\r\ntwo";
    assert_eq!(quote(spot(1, 0, 1), spot(3, 0, 1)), Some(three));
    assert_eq!(quote(spot(3, 0, 0), spot(4, 0, 0)), Some("two"));
    let to_the_end = format!("{long}\nlast");
    assert_eq!(quote(spot(3, 0, 3), spot(5, 0, 4)), Some(&*to_the_end));
    assert_eq!(quote(spot(4, 0, 7), spot(4, 0, 9)), Some(&*long));
    assert_eq!(
        quote(spot(2, 0, 0), spot(2, 0, 0)),
        None,
        "an empty line has nothing to quote"
    );
    assert_eq!(quote(spot(6, 0, 0), spot(6, 0, 1)), None);
    let two = text.find("two").expect("it's there");
    assert_eq!(plain.marked(two..two + 3), [at(3, 0, 0..3)]);
}

/// Any two places lead to words that stand in the file, and those are drawn where they were marked.
#[test]
fn every_selection_leads_to_its_own_bytes() {
    let mut random = Random::new(4);
    let words = [
        "a",
        "é",
        "👍🏽",
        "**שלום**",
        " ",
        "[x](y)",
        "`c`",
        "&amp;",
        "\\*",
        "![](p)",
        "![d](p)",
        "\n",
        "\n\n- ",
        "\n\n1. ",
        "\n\n> ",
        "\n\n# ",
        "\n\n",
        "\n\n---\n\n",
        "\n\n| a | b |\n|---|---|\n| c | **d** |\n\n",
        "\n\n```\nlet x;\n```\n\n",
        "\n> | a |\n> |---|\n> | b |\n\n",
        "\r\n",
        "\t",
        "<Badge/>",
        "https://a.example/b",
    ];
    for _ in 0..3_000 {
        let source: String = (0..1 + random.below(20))
            .map(|_| random.one_of(&words))
            .collect();
        let document: Box<dyn LaidOut> = match random.below(4) {
            0 => Box::new(Plain::new(source.as_str().into())),
            _ => Box::new(Markdown::new(source.as_str().into())),
        };
        let place = |random: &mut Random| {
            spot(
                random.below(8) as u64,
                random.below(4) as u32,
                random.below(20) as u32,
            )
        };
        let (one, other) = (place(&mut random), place(&mut random));
        let found = selected(&*document, one, other);
        assert_eq!(found, selected(&*document, other, one), "{source:?}");
        let Some(bytes) = found else { continue };
        assert!(
            source.get(bytes.clone()).is_some(),
            "{bytes:?} in {source:?}"
        );
        let (first, last) = (one.min(other).piece, one.max(other).piece);
        for mark in document.marked(bytes) {
            let is_near = (first.block..=last.block).contains(&mark.piece.block);
            assert!(is_near, "{mark:?} for {one:?} to {other:?} in {source:?}");
        }
    }
}
