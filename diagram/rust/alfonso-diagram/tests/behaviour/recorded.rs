//! The cases that were recorded on an iPhone.
//!
//! Its words were measured with the iPhone's own typeface, which no other phone has. So a drawing of ours has other places.
//! What was recorded is read and compared exactly, and what we make of the same sources is compared in all that doesn't hang on
//! the width of a letter: words, colors, kinds of shapes and their order.

use std::path::PathBuf;

use alfonso_diagram::{Color, Drawing, Ends, Item, draw, read};
use serde::Deserialize;

use crate::{MadeUp, is_whole, texts, width};

#[derive(Deserialize)]
struct Case {
    name: String,
    source: String,
    append: Option<Repeated>,
    width: f32,
    dark: bool,
    svg: Option<String>,
}

#[derive(Deserialize)]
struct Repeated {
    text: String,
    count: usize,
}

fn file(name: &str) -> String {
    let place = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/recorded")
        .join(name);
    std::fs::read_to_string(place).expect("a recorded file")
}

fn cases() -> Vec<Case> {
    serde_json::from_str(&file("cases.json")).expect("the cases")
}

pub(crate) fn recorded(name: &str) -> Drawing {
    read(&file(&format!("{name}.svg")), MadeUp::default()).expect("it was drawn on an iPhone")
}

/// Colors and kinds, one after the other. Only the first of several equal ones counts, because a dashed line has as many
/// shapes as it has dashes, and a longer word makes it longer.
fn looks(drawing: &Drawing) -> Vec<String> {
    let look = |item: &Item| match item {
        Item::Shape(shape) => {
            let closed: Vec<_> = shape
                .contours
                .iter()
                .map(|contour| contour.is_closed)
                .collect();
            let line = shape
                .stroke
                .map(|stroke| (stroke.color, stroke.ends, stroke.corners));
            format!("shape {:?} {line:?} {closed:?}", shape.fill)
        }
        Item::Text(text) => {
            let face = text.pieces[0].face;
            format!("text {:?} {} {}", text.color, face.size, face.weight)
        }
    };
    let mut looks: Vec<_> = drawing.items.iter().map(look).collect();
    looks.dedup();
    looks
}

#[test]
fn the_recorded_sources_give_the_same_words_colors_and_shapes() {
    let cases = cases();
    assert_eq!(cases.len(), 9);
    for case in cases {
        let more = case
            .append
            .map(|more| more.text.repeat(more.count))
            .unwrap_or_default();
        let ours = draw(
            &(case.source + &more),
            case.width,
            case.dark,
            MadeUp::default(),
        );
        let (Some(ours), Some(_)) = (&ours, &case.svg) else {
            assert!(ours.is_none() && case.svg.is_none(), "{}", case.name);
            continue;
        };
        is_whole(ours);
        let theirs = recorded(&case.name);
        assert_eq!(texts(ours), texts(&theirs), "{}", case.name);
        assert_eq!(looks(ours), looks(&theirs), "{}", case.name);
    }
}

/// How many shapes and texts each file has, how large it is, and how much smaller than its layout: as the file and the
/// iPhone's tests say.
#[test]
fn a_recorded_drawing_is_read_whole() {
    let files = [
        ("flow", 16, 5, [314.0, 42.64], 0.78),
        ("sequence", 26, 6, [171.0, 171.0], 1.0),
        ("sequence-dark", 58, 10, [314.0, 227.65], 0.92),
        ("loop-dark", 20, 6, [176.75, 266.22], 1.0),
        ("pie", 9, 7, [295.95, 234.97], 1.0),
        ("pie-dark", 9, 7, [303.73, 234.99], 1.0),
        ("unicode", 6, 2, [115.63, 119.0], 1.0),
        ("phone-break", 2, 2, [101.58, 55.0], 1.0),
        ("phone-edge-label", 8, 3, [237.98, 39.0], 1.0),
        ("phone-note", 7, 3, [75.0, 141.0], 1.0),
        ("phone-self-message", 7, 3, [134.38, 151.0], 1.0),
    ];
    for (name, shapes, lines, size, scale) in files {
        let drawing = recorded(name);
        assert_eq!(drawing.size, size, "{name}");
        assert_eq!(texts(&drawing).len(), lines, "{name}");
        assert_eq!(drawing.items.len() - lines, shapes, "{name}");
        for item in &drawing.items {
            if let Item::Text(text) = item {
                assert_eq!(text.scale, scale, "{name}");
            }
        }
    }
}

/// One small file, thing by thing, with what its SVG says.
#[test]
fn a_recorded_drawing_is_exactly_what_its_file_says() {
    let drawing = recorded("flow");
    let Item::Shape(line) = &drawing.items[0] else {
        panic!("a line comes first")
    };
    let stroke = line.stroke.expect("it's drawn");
    assert_eq!(
        (line.fill, stroke.color, stroke.ends, stroke.corners),
        (None, Color(0xFF85_8689), Ends::Round, Ends::Round)
    );
    // 1.5 in a group that is made smaller by 0.78.
    assert!((stroke.width - 1.17).abs() < 1e-5);
    let [contour] = &line.contours[..] else {
        panic!("one line")
    };
    assert!(!contour.is_closed);
    assert_eq!(contour.points.len(), 38);
    assert_eq!(
        contour.points[0],
        [(61.82 * 0.78) as f32, (20.21 * 0.78) as f32]
    );
    let Item::Shape(head) = &drawing.items[1] else {
        panic!("then the head of the arrow")
    };
    assert_eq!((head.fill, head.stroke), (Some(Color(0xFF85_8689)), None));
    assert!(head.contours[0].is_closed && head.contours[0].points.len() == 3);

    let texts: Vec<_> = drawing
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Text(text) = item {
                Some(text)
            } else {
                None
            }
        })
        .collect();
    let yes = texts[0];
    // The color covers 0.86 of what lies below.
    assert_eq!(
        (
            yes.pieces[0].text.as_str(),
            yes.color,
            yes.pieces[0].face.size
        ),
        ("Yes", Color(0xDB1A_1C1F), 12.0)
    );
    // Its middle is at 288.74 and its letters stand on 31.21.
    let middle = yes.at[0] + width("Yes", yes.pieces[0].face) * 0.78 / 2.0;
    assert!((middle - 288.74 * 0.78).abs() < 1e-3 && (yes.at[1] - 31.21 * 0.78).abs() < 1e-4);
}

#[test]
fn lines_that_belong_together_say_so() {
    let drawing = recorded("phone-break");
    let lines: Vec<_> = drawing
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Text(text) = item {
                Some((text.at[1], text.goes_on))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(lines, [(22.5, false), (40.5, true)]);
    assert_eq!(texts(&drawing), ["First line", "Second line"]);
}

#[test]
fn short_forms_of_signs_are_signs_again() {
    assert_eq!(texts(&recorded("unicode")), ["España & 東京", "İstanbul"]);
    assert_eq!(
        texts(&recorded("pie")),
        ["Time", "32%", "54%", "14%", "Design", "Build", "Test"]
    );
}

/// A title above a drawing moves the rest down, and the rest alone is made smaller.
#[test]
fn what_is_below_a_title_is_moved_and_the_title_isnt() {
    let drawing = recorded("pie");
    let heights: Vec<_> = drawing
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Text(text) = item {
                Some(text.at[1])
            } else {
                None
            }
        })
        .collect();
    assert_eq!(heights[0], 15.0);
    assert!((heights[1] - (70.64 + 32.0)).abs() < 1e-4);
}
