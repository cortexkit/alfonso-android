//! Colors of code: when a piece can have them, and that nothing loses them again.

use std::cell::RefCell;

use phone_words::{Around, Change, Growing, Ink, Named, Style, Styled, Tags, apply};

/// Whoever has worked colors out. Every piece of code gets one part over its first letter.
#[derive(Default)]
struct Colors {
    known: RefCell<Vec<(String, String)>>,
}

fn inks() -> Vec<Styled> {
    vec![Styled {
        letters: 0..1,
        style: Style::Ink(Ink::Keyword),
    }]
}

impl Around for Colors {
    fn who(&self, _: &str) -> Option<Named> {
        None
    }

    fn repository(&self) -> Option<(&str, &str, &str)> {
        None
    }

    fn links_ids(&self) -> bool {
        false
    }

    fn inks(&self, language: &str, code: &str) -> Option<Vec<Styled>> {
        let known = self.known.borrow();
        let is_known = known.iter().any(|(a, b)| a == language && b == code);
        is_known.then(inks)
    }
}

/// What can have colors now: the number of the block, the way inside, the language and the code.
fn ended(text: &Growing) -> Vec<(u32, Vec<u32>, String, String)> {
    let codes = text.codes().into_iter();
    let its = codes.map(|(block, code)| {
        let words = (code.language.to_owned(), code.text.text.clone());
        (block, code.within, words.0, words.1)
    });
    its.collect()
}

/// Colors all that has ended and has none.
fn color(text: &mut Growing, colors: &Colors) -> Vec<Change> {
    let mut out = Vec::new();
    for (_, _, language, code) in ended(text) {
        let words = (language.clone(), code.clone());
        if !colors.known.borrow().contains(&words) {
            colors.known.borrow_mut().push(words);
        }
        out.extend(text.colored(&language, &code, &inks()));
    }
    out
}

fn colored(text: &Growing) -> usize {
    let codes = text.codes().into_iter();
    codes.filter(|(_, its)| its.text.styles == inks()).count()
}

#[test]
fn an_open_piece_has_none() {
    let colors = Colors::default();
    let mut text = Growing::new(Tags::Ours);
    for piece in ["```rs\n", "let a = 1;\n", "let b", " = 2;\n", "``", "`"] {
        text.push(piece.as_bytes(), &colors);
        assert_eq!(ended(&text), [], "after {piece:?}");
    }
    text.push(b"\n", &colors);
    let code = "let a = 1;\nlet b = 2;";
    assert_eq!(ended(&text), [(0, vec![], "rs".into(), code.into())]);
    let changes = color(&mut text, &colors);
    let styles = Change::Styles {
        block: 0,
        within: vec![],
        styles: inks(),
    };
    assert_eq!(changes, [styles]);
    assert_eq!(color(&mut text, &colors), [], "once is enough");
}

/// A piece that is the last thing of a message ends without another line.
#[test]
fn the_end_of_the_text_ends_it() {
    let colors = Colors::default();
    let whole = "Look:\n\n```js\n1\n```";
    let mut text = Growing::new(Tags::Ours);
    text.push(whole.as_bytes(), &colors);
    assert_eq!(ended(&text), []);
    assert_eq!(text.is_stored(whole, &colors), []);
    assert_eq!(ended(&text).len(), 1);
    // Also one that was never closed.
    let mut text = Growing::new(Tags::Ours);
    text.push(b"```js\n1\n2", &colors);
    text.is_stored("```js\n1\n2", &colors);
    assert_eq!(ended(&text).len(), 1);
}

#[test]
fn pieces_inside_of_lists_and_quotes() {
    let colors = Colors::default();
    let whole = "- one\n  ```js\n  1\n  ```\n- two\n\n> ~~~py\n> 2\n> ~~~\n\nEnd.\n";
    let mut text = Growing::new(Tags::Ours);
    for letter in whole.split_inclusive(|_| true) {
        text.push(letter.as_bytes(), &colors);
        color(&mut text, &colors);
    }
    let its = ended(&text);
    assert_eq!(its[0], (0, vec![0, 1], "js".into(), "1".into()));
    assert_eq!(its[1], (1, vec![0], "py".into(), "2".into()));
    assert_eq!(colored(&text), 2);
}

/// Whatever comes, a piece that has its colors keeps them, and the steps lead the screen to the same.
#[test]
fn colors_stay() {
    let whole = "One\n\n```js\nlet a = 1;\n```\n\nTwo *three*\n\n- four\n\n  ```py\n  5\n  ```\n\n  six\n\
                 - seven\n\n```\nplain\n```\n\nThe end `x`.\n";
    for size in 1..12 {
        let colors = Colors::default();
        let mut text = Growing::new(Tags::Ours);
        let mut screen = text.written().clone();
        let mut had = 0;
        let bytes = whole.as_bytes();
        for piece in bytes.chunks(size) {
            let changes = text.push(piece, &colors);
            apply(&mut screen, &changes).expect("steps that fit");
            assert!(
                colored(&text) >= had,
                "colors went away in pieces of {size}"
            );
            let changes = color(&mut text, &colors);
            apply(&mut screen, &changes).expect("steps that fit");
            had = colored(&text);
            assert_eq!(had, ended(&text).len());
        }
        let changes = text.is_stored(whole, &colors);
        assert_eq!(changes, [], "in pieces of {size}");
        assert_eq!((colored(&text), &screen), (3, text.written()));
        assert_eq!(text.again(whole, &colors), []);
        // A row that is made anew has them at once.
        let anew = Growing::stored(whole, Tags::Ours, &colors).into_written();
        let blocks = |its: &phone_words::Written| {
            let blocks = its.blocks.iter().map(|its| its.block.clone());
            blocks.collect::<Vec<_>>()
        };
        assert_eq!(blocks(&anew), blocks(text.written()));
    }
}

/// The colors belong to the words. When these are others in the stored text, the old colors go.
#[test]
fn another_text_has_none() {
    let colors = Colors::default();
    let mut text = Growing::new(Tags::Ours);
    text.push(b"```js\n1\n```\n", &colors);
    color(&mut text, &colors);
    text.is_stored("```js\n2\n```\n", &colors);
    assert_eq!((colored(&text), ended(&text).len()), (0, 1));
    assert_eq!(text.colored("js", "1", &inks()), []);
}
