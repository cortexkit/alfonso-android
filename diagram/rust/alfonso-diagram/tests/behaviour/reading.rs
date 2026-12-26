//! An SVG with anything in it that Rune doesn't write is refused as a whole.

use alfonso_diagram::{Color, Item, MOST_SHAPES, MOST_TEXTS, read};

use crate::{MadeUp, texts};

const UNICODE: &str = include_str!("../../fixtures/recorded/unicode.svg");
const SMALLER: &str = include_str!("../../fixtures/recorded/sequence-dark.svg");
const TITLED: &str = include_str!("../../fixtures/recorded/pie.svg");
const LINES: &str = include_str!("../../fixtures/recorded/phone-break.svg");

fn changed(svg: &str, from: &str, to: &str) -> String {
    assert!(svg.contains(from), "{from} isn't in it");
    svg.replacen(from, to, 1)
}

fn is_refused(svg: &str) -> bool {
    read(svg, MadeUp::default()).is_none()
}

#[test]
fn what_rune_doesnt_write_is_refused() {
    let changes = [
        ("<path", "<circle"),
        ("<path", "<path opacity=\"1\""),
        ("L57.81 76.6", "C57.81 60 57.81 70 57.81 76.6"),
        ("L57.81 76.6", "l0 39.1"),
        ("L57.81 76.6", "L57.81"),
        ("L57.81 76.6", "L57.81 76.6,"),
        ("M57.81 37.5", "L57.81 37.5"),
        ("M57.81 37.5", "MNaN 37.5"),
        ("M57.81 37.5", "M1e60 37.5"),
        ("M57.81 37.5", "M- 37.5"),
        ("stroke=\"#858689\"", "stroke=\"red\""),
        ("stroke=\"#858689\"", "stroke=\"#+58689\""),
        (
            "stroke=\"#858689\"",
            "stroke=\"#858689\" stroke=\"#858689\"",
        ),
        ("stroke=\"#858689\"", "stroke=\"#858689\"fill-x=\"1\""),
        (
            "stroke-width=\"1.5\"",
            "stroke-width=\"1.5\" stroke-opacity=\"1.01\"",
        ),
        (
            "stroke-width=\"1.5\"",
            "stroke-width=\"1.5\" fill-opacity=\"-1\"",
        ),
        ("stroke-width=\"1.5\"", "stroke-width=\"1e999\""),
        ("stroke-width=\"1.5\"", "stroke-width=\"-1\""),
        ("stroke-width=\"1.5\"", "stroke-width=\"1.5px\""),
        ("stroke-linecap=\"round\"", "stroke-linecap=\"soft\""),
        ("stroke-linejoin=\"round\"", "stroke-linejoin=\"arcs\""),
        ("&amp;", "<g/>&amp;"),
        ("&amp;", "&secret;"),
        ("&amp;", "&"),
        ("&amp;", "&#0;"),
        ("&amp;", "&#+38;"),
        ("&amp;", "&#xD800;"),
        ("&amp;", "\u{1}"),
        ("&amp;", "]]>"),
        ("&amp;", "<![CDATA[&]]>"),
        ("</svg>", "</sv"),
        ("</svg>", ""),
        ("</svg>", "</svg><svg/>"),
        ("</svg>", "</svg>more"),
        ("</g>", "</svg>"),
        ("</g>", "words</g>"),
        ("viewBox=\"0 0", "viewBox=\"0 1"),
        ("viewBox=\"0 0 115.63", "viewBox=\"0 0 115.64"),
        ("viewBox=\"0 0 115.63 119\"", ""),
        (
            "height=\"119\" viewBox=\"0 0 115.63 119\"",
            "height=\"4097\" viewBox=\"0 0 115.63 4097\"",
        ),
        (
            "height=\"119\" viewBox=\"0 0 115.63 119\"",
            "height=\"0\" viewBox=\"0 0 115.63 0\"",
        ),
        ("http://www.w3.org/2000/svg", "urn:not-svg"),
        ("<g>", "<g xmlns=\"http://www.w3.org/2000/svg\">"),
        ("<g>", "<g><!-- remark -->"),
        ("<g>", "<g><?do something?>"),
        ("<path", "<p:path xmlns:p=\"http://www.w3.org/2000/svg\""),
        ("<svg", "<!DOCTYPE svg><svg"),
        ("<svg", "words<svg"),
        ("font-size=\"13\"", "font-size=\"0\""),
        ("font-size=\"13\"", "font-size=\"13\" font-weight=\"950\""),
        ("font-size=\"13\"", "font-size=\"13\" font-weight=\"+40\""),
        (
            "font-size=\"13\"",
            "font-size=\"13\" font-style=\"oblique\"",
        ),
        ("font-size=\"13\"", "font-size=\"13\" fill-opacity=\"1.01\""),
        ("font-family=\"system-ui", "font-family=\"Comic Sans"),
        ("text-anchor=\"middle\"", "text-anchor=\"center\""),
    ];
    assert!(!is_refused(UNICODE));
    for (from, to) in changes {
        assert!(
            is_refused(&changed(UNICODE, from, to)),
            "{from} became {to}"
        );
    }
    for svg in ["", " ", "<", "<svg", "<svg>", "<svg/>", "&", "</svg>"] {
        assert!(is_refused(svg), "{svg}");
    }
}

#[test]
fn only_moving_down_and_making_smaller_is_known() {
    assert!(!is_refused(SMALLER));
    for other in [
        "rotate(10)",
        "scale(0.92 0.9)",
        "scale(0.92,0.92)",
        "scale(-1)",
        "scale(0)",
        "scale(NaN)",
        "scale(1e999)",
        "scale(1.01)",
        "scale(0.92) translate(0 1)",
        "translate(1)",
        "translate(1,,2)",
        "translate(1 2 3)",
        "translate(1 2)scale",
        "translate(1 2) ",
        "scale(0.9) scale(0.9)",
        "",
    ] {
        assert!(
            is_refused(&changed(SMALLER, "scale(0.92)", other)),
            "{other}"
        );
    }
    assert_eq!(
        read(
            &changed(TITLED, "translate(0 32)", "translate(0,32)"),
            MadeUp::default()
        ),
        read(TITLED, MadeUp::default())
    );
}

/// Rune writes both for a diagram with a title that had to be made smaller.
#[test]
fn a_part_can_be_made_smaller_and_moved() {
    let both = read(
        &changed(TITLED, "translate(0 32)", "translate(4 32) scale(0.5)"),
        MadeUp::default(),
    )
    .expect("a drawing");
    let one = read(TITLED, MadeUp::default()).expect("a drawing");
    let (Item::Shape(both), Item::Shape(one)) = (&both.items[1], &one.items[1]) else {
        panic!("shapes")
    };
    for (both, one) in both.contours[0].points.iter().zip(&one.contours[0].points) {
        let expected = [one[0] / 2.0 + 4.0, (one[1] - 32.0) / 2.0 + 32.0];
        assert!((both[0] - expected[0]).abs() < 1e-3 && (both[1] - expected[1]).abs() < 1e-3);
    }
}

#[test]
fn lines_of_a_text_have_to_be_as_rune_writes_them() {
    let changes = [
        ("First line", "<tspan x=\"50.79\" y=\"22.5\">inside</tspan>"),
        ("<tspan x=", "<tspan style=\"color:red\" x="),
        ("><tspan", ">outside<tspan"),
        ("</tspan><tspan", "</tspan>outside<tspan"),
        ("</tspan></text>", "</tspan>outside</text>"),
        ("</g>", "<tspan x=\"50.79\" y=\"22.5\">outside</tspan></g>"),
        (
            "<tspan x=\"50.79\" y=\"22.5\">First line</tspan>",
            "<span x=\"50.79\" y=\"22.5\">First line</span>",
        ),
        (" y=\"22.5\"", ""),
        ("y=\"22.5\"", "dy=\"1em\""),
        ("y=\"22.5\"", "y=\"22.5 40.5\""),
        ("<text x=\"50.79\"", "<text x=\"50.79\" y=\"22.5\""),
        (
            "<tspan x=\"50.79\" y=\"22.5\">First line</tspan><tspan x=\"50.79\" y=\"40.5\">Second line</tspan>",
            " ",
        ),
        // Code in code.
        (
            "First",
            "<tspan font-family=\"ui-monospace\" font-size=\"12\"><tspan font-family=\"ui-monospace\" font-size=\"12\">First</tspan></tspan>",
        ),
    ];
    assert!(!is_refused(LINES));
    assert!(!is_refused(&changed(
        LINES,
        "First",
        "<tspan font-family=\"ui-monospace\" font-size=\"12\">First</tspan>"
    )));
    for (from, to) in changes {
        assert!(is_refused(&changed(LINES, from, to)), "{from} became {to}");
    }
    assert!(!is_refused(&changed(
        LINES,
        "</tspan><tspan",
        "</tspan> \n\t <tspan"
    )));
}

#[test]
fn signs_can_be_written_by_their_number() {
    let svg = changed(UNICODE, "&amp;", "&amp; &lt;&gt;&quot;&apos; &#38; &#x26;");
    assert_eq!(
        texts(&read(&svg, MadeUp::default()).expect("a drawing"))[0],
        "España & <>\"' & & 東京"
    );
}

#[test]
fn too_many_things_are_refused() {
    let line = "<path d=\"M1 1 L2 2\" stroke=\"#858689\"/>";
    let svg = |count: usize| changed(UNICODE, "</g>", &(line.repeat(count) + "</g>"));
    assert!(!is_refused(&svg(MOST_SHAPES - 6)));
    assert!(is_refused(&svg(MOST_SHAPES - 5)));
    let word = "<text x=\"9\" y=\"9\" font-size=\"13\">a</text>";
    let svg = |count: usize| changed(UNICODE, "</g>", &(word.repeat(count) + "</g>"));
    assert!(!is_refused(&svg(MOST_TEXTS - 2)));
    assert!(is_refused(&svg(MOST_TEXTS - 1)));
    assert!(is_refused(&changed(
        UNICODE,
        "</svg>",
        &(" ".repeat(2 * 1024 * 1024) + "</svg>")
    )));
}

/// For Android a line of the width 0 is a thin line, and for an SVG it's none.
#[test]
fn what_nobody_would_see_isnt_there() {
    let count = |svg: &str| read(svg, MadeUp::default()).expect("a drawing").items.len();
    let all = count(UNICODE);
    assert_eq!(
        count(&changed(
            UNICODE,
            "stroke-width=\"1.5\"",
            "stroke-width=\"0\""
        )),
        all - 1
    );
    assert_eq!(
        count(&changed(UNICODE, "stroke=\"#858689\"", "stroke=\"none\"")),
        all - 1
    );
    assert_eq!(count(&changed(UNICODE, "España &amp; 東京", " ")), all - 1);
    assert_eq!(
        count(&changed(
            UNICODE,
            "font-size=\"13\"",
            "font-size=\"13\" fill-opacity=\"0\""
        )),
        all - 1
    );
}

/// Rune writes such a color for the ground of a group.
#[test]
fn a_color_can_let_something_through() {
    let svg = changed(
        UNICODE,
        "stroke=\"#858689\"",
        "stroke=\"#858689\" stroke-opacity=\"0.2\"",
    );
    let drawing = read(&svg, MadeUp::default()).expect("a drawing");
    let Item::Shape(shape) = &drawing.items[0] else {
        panic!("a shape")
    };
    assert_eq!(
        shape.stroke.map(|stroke| stroke.color),
        Some(Color(0x3385_8689))
    );
}
