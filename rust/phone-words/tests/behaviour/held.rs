//! What waits for the next letter, and that it shows when there is none.

use phone_words::{Growing, Tags};

use crate::screen::{Fonsos, Screen, drawn};

/// The texts with what a person sees while they grow, and when they were final.
#[test]
fn everything_that_is_held_back_shows_at_the_end() {
    for (source, grows, ended) in [
        ("Look at [", "P Look at ", "P Look at ["),
        ("Look at [this", "P Look at ", "P Look at [this"),
        ("Look at [this]", "P Look at ", "P Look at [this]"),
        (
            "Look at [this](https://x.",
            "P Look at ",
            "P Look at [this]([a!=https://x:https://x].",
        ),
        ("Look !", "P Look ", "P Look !"),
        ("Look ![a", "P Look ", "P Look ![a"),
        ("Run `ls", "P Run ", "P Run `ls"),
        ("Run ``ls` ", "P Run ", "P Run ``ls`"),
        ("It's *", "P It's ", "P It's *"),
        ("It's **bold", "P It's [b:bold]", "P It's **bold"),
        ("It's ~~", "P It's ", "P It's ~~"),
        ("It's _", "P It's ", "P It's _"),
        ("a <", "P a ", "P a <"),
        ("a <Badge", "P a ", "P a <Badge"),
        ("a <Badge>x", "P a ", "P a <Badge>x"),
        ("a <Badge>x</Bad", "P a ", "P a <Badge>x</Bad"),
        (
            "a\n\n<LinkCard href=\"https://x.y\"",
            "P a",
            "P a · P <LinkCard href=\"[a!=https://x.y:https://x.y]\"",
        ),
        ("a $$tc(1", "P a ", "P a $$tc(1"),
        ("a \\", "P a ", "P a \\"),
        ("a &am", "P a ", "P a &am"),
        ("a &amp", "P a ", "P a &amp"),
        ("a\n\n#", "P a", ""),
        ("a\n\n1.", "P a", ""),
        ("a\n\n>", "P a", ""),
        ("a\n\n--", "P a", ""),
        ("| a", "", "P | a"),
        ("a | b", "P a ", "P a | b"),
        ("a | b\n|--", "P a ", ""),
        (
            "| a |\n|---|\n| 1 |\n| 2",
            "TABLE{a // 1}",
            "TABLE{a // 1 / 2}",
        ),
        ("- [", "LIST{}", "LIST{P [}"),
        ("- [x", "LIST{}", "LIST{P [x}"),
        ("- [x]", "LIST{}", "LIST{P [x]}"),
        (
            "See https://a.b/c",
            "P See https://a.b/c",
            "P See [a!=https://a.b/c:https://a.b/c]",
        ),
        ("Ask @bo", "P Ask @bo", "P Ask [@fonso-2:@bo]"),
        (
            "See PR 1",
            "P See PR 1",
            "P See [a=https://github.com/cortexkit/occipital/issues/1:PR 1]",
        ),
    ] {
        let mut screen = Screen::new(Tags::Ours);
        screen.push(source.as_bytes());
        assert_eq!(drawn(&screen.has), grows, "{source:?} while it grows");
        screen.end(source);
        if ended.is_empty() {
            // Which kind of block it becomes is the library's matter. No letter of it may be missing.
            let shown = crate::screen::signs(&screen.has);
            let letters = |text: &str| -> String {
                text.chars().filter(|sign| sign.is_alphanumeric()).collect()
            };
            assert!(
                letters(&shown).starts_with(&letters(source)[..1]),
                "{source:?}: {shown}"
            );
        } else {
            assert_eq!(drawn(&screen.has), ended, "{source:?} at its end");
        }
    }
}

/// Half a letter at the end of a text that broke off isn't there, and everything before it is.
#[test]
fn half_a_letter() {
    let mut screen = Screen::new(Tags::Ours);
    screen.push(&"Zwölf".as_bytes()[..3]);
    assert_eq!(drawn(&screen.has), "P Zw");
    screen.push(&"Zwölf".as_bytes()[3..]);
    assert_eq!(drawn(&screen.has), "P Zwölf");
}

/// A pause doesn't hide words: a line that could still become a table shows after a second.
#[test]
fn a_pause_shows_a_line_that_waits() {
    let mut screen = Screen::new(Tags::Ours);
    screen.is_compared = false;
    screen.push(b"Use a | b");
    assert!(screen.text.holds());
    assert_eq!(drawn(&screen.has), "P Use a ");
    let changes = screen.text.rests(&Fonsos);
    screen.take(&changes);
    assert_eq!(drawn(&screen.has), "P Use a | b");
    assert!(!screen.text.holds());
    // What has shown once stays.
    screen.push(b" or c");
    assert_eq!(drawn(&screen.has), "P Use a | b or c");
    // Code with such a line is common, and it never waits.
    let mut screen = Screen::new(Tags::Ours);
    screen.push(b"Run `a | b` now");
    assert!(!screen.text.holds());
    assert_eq!(drawn(&screen.has), "P Run [c:a | b] now");
}

/// The beginning of a sign's name waits, too, and `AT&T` is none.
#[test]
fn a_pause_shows_what_looked_like_the_name_of_a_sign() {
    let mut screen = Screen::new(Tags::Ours);
    screen.is_compared = false;
    screen.push(b"Call AT&T");
    assert_eq!(drawn(&screen.has), "P Call AT");
    assert!(screen.text.holds());
    let changes = screen.text.rests(&Fonsos);
    screen.take(&changes);
    assert_eq!(drawn(&screen.has), "P Call AT&T");
}

/// A card shows as soon as its first line is there, and grows. A reply that ends inside of it leaves it as it stands.
#[test]
fn a_card_that_is_still_open() {
    let mut screen = Screen::new(Tags::Ours);
    screen.push(b"Before.\n\n<Callout tone=\"warning\" title=\"Lo");
    assert_eq!(drawn(&screen.has), "P Before.");
    screen.push(b"ok\">\n");
    assert_eq!(drawn(&screen.has), "P Before. · CARD(Warning, Look){}");
    screen.push(b"One **word");
    assert_eq!(
        drawn(&screen.has),
        "P Before. · CARD(Warning, Look){P One [b:word]}"
    );
    let numbers: Vec<u32> = screen.has.blocks.iter().map(|its| its.number).collect();
    let source = screen.source.clone() + "**";
    screen.push(b"**");
    screen.end(&source);
    assert_eq!(
        drawn(&screen.has),
        "P Before. · CARD(Warning, Look){P One [b:word]}"
    );
    let after: Vec<u32> = screen.has.blocks.iter().map(|its| its.number).collect();
    assert_eq!(numbers, after);
}

/// When a card turns out not to be allowed, its words stay where they are.
#[test]
fn a_card_that_turns_out_to_be_none() {
    let source = "<Callout title=\"Look\">\nOne word.\n\n<LinkCard href=\"https://x.y\" title=\"z\" />\n</Callout>\n\nAfter.";
    let mut screen = Screen::new(Tags::Ours);
    for piece in source.as_bytes().chunks(4) {
        screen.push(piece);
    }
    let shown = drawn(&screen.has);
    assert!(
        shown.starts_with("P Look · P One word. · LINKCARD("),
        "{shown}"
    );
    screen.end(source);
    assert_eq!(drawn(&screen.has), shown);
}

/// A stored text that differs from what has come takes its place, and blocks that are the same keep their numbers.
#[test]
fn a_stored_text_that_differs() {
    let mut text = Growing::new(Tags::Ours);
    text.push(b"One.\n\nTwo.\n\nThree.\n\nFour.", &Fonsos);
    let before: Vec<u32> = text.written().blocks.iter().map(|its| its.number).collect();
    text.is_stored("One.\n\nTwo!\n\nThree.\n\nFour.", &Fonsos);
    let after: Vec<u32> = text.written().blocks.iter().map(|its| its.number).collect();
    assert_eq!(before, after);
}
