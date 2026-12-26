//! What is asked of whoever knows the widths, and what happens with a wrong answer.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use alfonso_diagram::{
    Break, Drawing, Face, Item, MOST_MEASURED, MOST_MEASURED_BYTES, Widths, Words, draw,
};

use crate::kinds::sources;
use crate::{MadeUp, drawn, texts, width};

/// Does with each question whatever a test wants.
struct With<F>(F);

impl<F: Fn(&str, Face, Widths) -> Option<Widths>> Words for With<F> {
    fn measure(&self, text: &str, face: Face) -> Option<Widths> {
        (self.0)(text, face, MadeUp::default().measure(text, face)?)
    }
}

const FLOW: &str = "flowchart TD\n A[Boat] --> B[Harbour]";

fn drawn_with(answer: impl Fn(&str, Face, Widths) -> Option<Widths> + 'static) -> Option<Drawing> {
    draw(FLOW, 346.0, false, With(answer))
}

#[test]
fn each_text_is_measured_once_in_a_diagram() {
    for (kind, source) in sources() {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&asked);
        let words = With(move |text: &str, face: Face, widths| {
            seen.borrow_mut().push(format!("{text:?} {face:?}"));
            assert!(!text.is_empty() && !text.contains('\n'));
            Some(widths)
        });
        draw(&source, 346.0, false, words).expect("a drawing");
        let asked = asked.borrow();
        assert_eq!(
            asked.iter().collect::<HashSet<_>>().len(),
            asked.len(),
            "{kind}: {asked:?}"
        );
    }
}

#[test]
fn whoever_measures_can_end_the_diagram() {
    assert!(drawn_with(|_, _, widths| Some(widths)).is_some());
    assert_eq!(
        drawn_with(|text, _, widths| (text != "Harbour").then_some(widths)),
        None
    );
    // The next one is drawn again.
    assert!(drawn_with(|_, _, widths| Some(widths)).is_some());
}

#[test]
fn an_answer_that_cant_be_right_ends_the_diagram() {
    let wrong: [fn(&mut Widths); 9] = [
        |widths| widths.breaks.clear(),
        |widths| widths.breaks[0].at -= 1,
        |widths| widths.breaks[0].at += 1,
        |widths| {
            widths.breaks.insert(
                0,
                Break {
                    at: 0,
                    width: 0.0,
                    seen: 0.0,
                },
            )
        },
        |widths| widths.breaks.push(widths.breaks[0]),
        |widths| widths.breaks[0].width = f32::NAN,
        |widths| widths.breaks[0].seen = f32::INFINITY,
        |widths| widths.ascent = -1.0,
        |widths| widths.descent = f32::NAN,
    ];
    for (number, change) in wrong.into_iter().enumerate() {
        let answer = move |_: &str, _, mut widths| {
            change(&mut widths);
            Some(widths)
        };
        assert_eq!(drawn_with(answer), None, "wrong answer {number}");
    }
    // A place in the middle of a sign.
    let words = With(|text: &str, _, mut widths: Widths| {
        if text.starts_with('ß') {
            widths.breaks.insert(
                0,
                Break {
                    at: 1,
                    width: 1.0,
                    seen: 1.0,
                },
            );
        }
        Some(widths)
    });
    assert_eq!(draw("flowchart TD\n A[ß] --> B", 346.0, false, words), None);
}

#[test]
fn a_box_is_as_wide_as_its_words_need() {
    let wide = |factor: f32| {
        let answer = move |_: &str, _, mut widths: Widths| {
            for place in &mut widths.breaks {
                place.width *= factor;
                place.seen *= factor;
            }
            Some(widths)
        };
        drawn_with(answer).expect("a drawing").size[0]
    };
    let word = width(
        "Harbour",
        Face {
            size: 13.0,
            weight: 400,
            is_slanted: false,
            is_code: false,
        },
    );
    assert!(
        (wide(2.0) - wide(1.5) - word / 2.0).abs() < 0.05,
        "{} {} {word}",
        wide(2.0),
        wide(1.5)
    );
}

/// The boxes of a flowchart are the closed shapes with a fill. Each line of words has to lie within one of them.
#[test]
fn every_word_lies_in_its_box() {
    let long = "A long name for a boat that needs more than one line because it goes on and on";
    let source = format!(
        "flowchart TD\n A[{long}] --> B[\"日本の港\"]\n B --> C{{Is there room for it?}}\n C --> D[ab]\n A --> E[averyveryverylongwordwithoutanyspaceinitthatcannotbebrokenanywhere]"
    );
    let drawing = drawn(&source);
    assert!(texts(&drawing).len() > 6);
    let boxes: Vec<[f32; 4]> = drawing
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Shape(shape) if shape.fill.is_some() => {
                let points = shape.contours[0].points.iter();
                Some(
                    points.fold([f32::MAX, f32::MAX, 0.0, 0.0], |[l, t, r, b], [x, y]| {
                        [l.min(*x), t.min(*y), r.max(*x), b.max(*y)]
                    }),
                )
            }
            _ => None,
        })
        .collect();
    for item in &drawing.items {
        let Item::Text(text) = item else { continue };
        let [left, foot] = text.at;
        let [piece] = &text.pieces[..] else {
            panic!("one piece")
        };
        let right = left + width(&piece.text, piece.face) * text.scale;
        let head = foot - 0.93 * piece.face.size * text.scale;
        let is_inside =
            |[l, t, r, b]: &[f32; 4]| left >= *l && head >= *t && right <= *r && foot <= *b;
        assert!(
            boxes.iter().any(is_inside),
            "{:?} from {left} to {right} isn't in one of {boxes:?}",
            piece.text
        );
    }
}

#[test]
fn a_long_text_breaks_where_it_may() {
    let drawing = drawn(
        "flowchart TD\n A[A long name for a boat that needs more than one line because it goes on]",
    );
    let lines = texts(&drawing);
    assert!(
        lines.len() > 1
            && lines
                .iter()
                .all(|line| !line.ends_with(' ') && !line.starts_with(' ')),
        "{lines:?}"
    );
    assert_eq!(
        lines.join(" "),
        "A long name for a boat that needs more than one line because it goes on"
    );
    let goes_on: Vec<_> = drawing
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Text(text) = item {
                Some(text.goes_on)
            } else {
                None
            }
        })
        .collect();
    assert!(!goes_on[0] && goes_on[1..].iter().all(|goes_on| *goes_on));
}

#[test]
fn code_in_a_label_is_code_and_breaks_with_the_words() {
    // The lines of the first label, with the code in its marks again.
    let lines = |label: &str| -> Vec<String> {
        let drawing = drawn(&format!("flowchart TD\n A[\"{label}\"] --> B[end]"));
        let line = |item: &Item| match item {
            Item::Text(text) => {
                let pieces = text.pieces.iter().map(|piece| {
                    assert_eq!(
                        piece.face.size,
                        if piece.face.is_code { 12.0 } else { 13.0 }
                    );
                    let mark = if piece.face.is_code { "`" } else { "" };
                    format!("{mark}{}{mark}", piece.text)
                });
                Some(pieces.collect())
            }
            Item::Shape(_) => None,
        };
        let mut lines: Vec<String> = drawing.items.iter().filter_map(line).collect();
        assert_eq!(lines.pop().as_deref(), Some("end"));
        lines
    };
    assert_eq!(lines("src/main.rs"), ["`src/main.rs`"]);
    assert_eq!(lines("see `main.rs` first"), ["see `main.rs` first"]);
    // Rune gives code more room than words before it breaks.
    assert_eq!(lines("a/path/that/is/quite/long/main.rs").len(), 1);

    let long = "this text has `code.in.it()`. It is far too long for a single line";
    let its = lines(long);
    assert!(its.len() > 1, "{its:?}");
    assert_eq!(its.join(" "), long);
    // The full stop doesn't begin a line, however little room there is before it.
    for letters in 1..30 {
        let label = format!("{} `code.in.it()`. And more", "a".repeat(letters));
        let its = lines(&label);
        assert_eq!(its.join(" "), label);
    }
}

#[test]
fn whoever_has_no_time_left_can_end_the_diagram() {
    /// Says no after so many questions.
    struct Until(MadeUp, Cell<usize>);
    impl Words for Until {
        fn measure(&self, text: &str, face: Face) -> Option<Widths> {
            assert!(self.1.get() > 0, "it was asked for {text:?} after the no");
            self.0.measure(text, face)
        }
        fn go_on(&self) -> bool {
            assert!(self.1.get() > 0, "it was asked again after the no");
            self.1.set(self.1.get() - 1);
            self.1.get() > 0
        }
    }
    let until = |times: usize| {
        draw(
            FLOW,
            346.0,
            false,
            Until(MadeUp::default(), Cell::new(times)),
        )
    };
    let enough = (1..10_000)
        .find(|times| until(*times).is_some())
        .expect("a drawing");
    assert!(enough > 3, "it was only asked {enough} times");
    assert_eq!(until(enough), draw(FLOW, 346.0, false, MadeUp::default()));
}

#[test]
fn the_pieces_of_a_line_stand_next_to_each_other() {
    let drawing = drawn("flowchart TD\n A[\"see `main.rs` first\"]");
    let Some(Item::Text(text)) = drawing.items.last() else {
        panic!("a text")
    };
    let mut at = 0.0;
    for piece in &text.pieces {
        assert!((piece.x - at).abs() < 1e-3);
        at += width(&piece.text, piece.face);
    }
    let middle = text.at[0] + at * text.scale / 2.0;
    assert!((middle - drawing.size[0] / 2.0).abs() < 0.1);
}

/// Without a limit a small source could keep a phone measuring for minutes.
#[test]
fn a_diagram_that_measures_too_much_isnt_drawn() {
    let words = MadeUp::default();
    let asked = Rc::clone(&words.asked);
    let bytes = Rc::new(RefCell::new(0));
    let sum = Rc::clone(&bytes);
    let source = {
        // Every arrow has the same long name with another end.
        let name = "long name ".repeat(3);
        let arrows = (0..190).map(|number| format!("A-->|{name}{number}|B\n"));
        format!("flowchart TD\n{}", arrows.collect::<String>())
    };
    let counted = With(move |text: &str, face, _| {
        *sum.borrow_mut() += text.len();
        words.measure(text, face)
    });
    let _ = draw(&source, 346.0, false, counted);
    assert!(
        asked.get() <= MOST_MEASURED && *bytes.borrow() <= MOST_MEASURED_BYTES,
        "{} texts, {} bytes",
        asked.get(),
        bytes.borrow()
    );
}
