//! One more word costs the same, however much there is already. What is counted is how many letters and changes go to the screen.

use phone_words::{Change, Growing, Tags};

use crate::screen::Fonsos;

/// The letters and the bytes that one more word brings to the screen, with how many changes, and how much of the text was looked at.
fn one_word(before: &str) -> ((usize, usize, usize), usize) {
    let mut text = Growing::new(Tags::Ours);
    text.push(before.as_bytes(), &Fonsos);
    // What the first words have settled is behind them only after a few more.
    for word in ["and ", "some ", "more "] {
        text.push(word.as_bytes(), &Fonsos);
    }
    let work = text.work();
    let changes = text.push(b"again ", &Fonsos);
    let sent = (
        changes.iter().map(Change::letters).sum(),
        changes.iter().map(Change::weight).sum(),
        changes.len(),
    );
    (sent, text.work() - work)
}

#[test]
fn one_more_word_in_a_reply_of_100_and_of_10_000_words() {
    let ten = "Ten words with **bold ones** and `code` @Juniper in it. ";
    for (name, start, words, end) in [
        ("paragraphs", "", format!("{ten}\n\n"), ""),
        ("one paragraph", "", ten.to_owned(), ""),
        ("a list", "", format!("- {ten}\n"), "- the last one "),
        (
            "a list in a list",
            "- first\n",
            format!("  - {ten}\n"),
            "  - the last one ",
        ),
        ("a quote", "", format!("> {ten}\n>\n"), "> the last one "),
        (
            "a card",
            "<Callout title=\"t\">\n",
            format!("{ten}\n\n"),
            "the last one ",
        ),
        ("code", "```\n", "let ten = 10;\n".to_owned(), "let last = "),
    ] {
        let costs =
            [10, 1_000].map(|tens| one_word(&format!("{start}{}{end}", words.repeat(tens))));
        println!("{name}: {costs:?}");
        for (_, work) in costs {
            // No more than what isn't settled yet at the end of the text.
            assert!(work <= 1_200, "{name}: {costs:?}");
        }
        let costs = costs.map(|(sent, _)| sent);
        if name == "code" {
            // Behind the lines that are shown only their number changes.
            assert_eq!(costs[1].0, 0);
            continue;
        }
        if [
            "paragraphs",
            "a list",
            "a list in a list",
            "a quote",
            "a card",
        ]
        .contains(&name)
        {
            // Behind so many blocks nothing more is given out, if each word stands in a block of its own.
            assert!(
                costs[1].0 <= costs[0].0 && costs[1].1 <= costs[0].1 + 16,
                "{name}: {costs:?}"
            );
        } else {
            assert_eq!(costs[0], costs[1], "{name}");
        }
        assert!(costs[0].0 <= 16 && costs[0].2 == 1, "{name}: {costs:?}");
    }
}

/// A table gets a row when its line has ended, and nothing before that.
#[test]
fn a_table_grows_by_whole_rows() {
    let mut text = Growing::new(Tags::Ours);
    text.push(b"| a | b |\n|---|---|\n| 1 | 2 |\n", &Fonsos);
    assert!(text.push(b"| 3 | fo", &Fonsos).is_empty());
    let changes = text.push(b"ur |\n", &Fonsos);
    assert!(
        matches!(&changes[..], [Change::Adds { keeps: 1, .. }]),
        "{changes:?}"
    );
}
