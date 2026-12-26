//! Every kind of diagram that Rune knows, once.

use std::fmt::Write as _;
use std::path::PathBuf;

use alfonso_diagram::{Contour, Drawing, Item};

use crate::{drawn, is_whole, texts};

const KINDS: [&str; 17] = [
    "block",
    "c4",
    "class",
    "er",
    "flowchart",
    "gantt",
    "git",
    "journey",
    "mindmap",
    "pie",
    "quadrant",
    "requirement",
    "sankey",
    "sequence",
    "state",
    "timeline",
    "xychart",
];

fn file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/kinds")
        .join(name)
}

pub(crate) fn source(kind: &str) -> String {
    std::fs::read_to_string(file(&format!("{kind}.mmd"))).expect("a source")
}

pub(crate) fn sources() -> Vec<(&'static str, String)> {
    KINDS.map(|kind| (kind, source(kind))).into()
}

/// The drawing as text, with long lines cut short: how many points they have, from where to where, and within which box.
fn picture(drawing: &Drawing) -> String {
    let mut short = drawing.clone();
    let mut boxes = Vec::new();
    for item in &mut short.items {
        let mut found = String::new();
        if let Item::Shape(shape) = item {
            for Contour { points, .. } in &mut shape.contours {
                if points.len() > 8 {
                    let side = |axis: usize, pick: fn(f32, f32) -> f32| {
                        points
                            .iter()
                            .map(|point| point[axis])
                            .reduce(pick)
                            .expect("a point")
                    };
                    let sides = [
                        side(0, f32::min),
                        side(1, f32::min),
                        side(0, f32::max),
                        side(1, f32::max),
                    ];
                    write!(found, " ({} points within {sides:?})", points.len())
                        .expect("a text takes it");
                    *points = vec![points[0], points[points.len() - 1]];
                }
            }
        }
        boxes.push(found);
    }
    let all = short.to_string();
    let mut lines = all.lines();
    let mut picture = format!("{}\n", lines.next().unwrap_or_default());
    for (line, found) in lines.zip(boxes) {
        picture += &format!("{line}{found}\n");
    }
    picture
}

/// The layout with made-up widths. A newer version of Rune that moves something shows it here. Then somebody looks at the
/// drawings before the files are written anew: with `WRITE_PICTURES=1`, and on a build server they have to be asked for.
#[test]
fn each_kind_looks_as_it_was_written_down() {
    let mut others = Vec::new();
    for (kind, source) in sources() {
        let drawing = drawn(&source);
        is_whole(&drawing);
        let now = picture(&drawing);
        let place = file(&format!("{kind}.txt"));
        if std::env::var_os("WRITE_PICTURES").is_some() {
            std::fs::write(&place, &now).expect("it's written");
        }
        if std::fs::read_to_string(place).unwrap_or_default() != now {
            others.push(kind);
        }
    }
    assert!(others.is_empty(), "these look different now: {others:?}");
}

/// Rune skips a line that it can't read. These sources have none, so all their words have to be there.
#[test]
fn no_word_of_a_source_is_missing() {
    let words: [(&str, &[&str]); 17] = [
        ("block", &["Gate", "b", "Buoy", "d", "e", "go", "calls"]),
        (
            "c4",
            &[
                "The harbour",
                "Ada",
                "Has a boat",
                "Office",
                "Places",
                "Knows what is free",
                "Tide tables",
                "Asks",
                "[Radio]",
                "Reads",
            ],
        ),
        (
            "class",
            &[
                "Boat",
                "«interface»",
                "+String name",
                "+sail(days) bool",
                "Ferry",
                "is a",
                "Harbour",
                "1 · holds · many",
            ],
        ),
        (
            "er",
            &[
                "HARBOUR",
                "BOAT",
                "string",
                "name",
                "PK",
                "its name",
                "int",
                "length",
                "SAILOR",
                "is sailed by",
                "holds",
            ],
        ),
        (
            "flowchart",
            &[
                "Boat arrives",
                "Is there room?",
                "Yes",
                "No",
                "Give it a place",
                "Waiting list",
                "Pier 4",
                "Done",
                "pier.assign(boat)",
            ],
        ),
        (
            "gantt",
            &[
                "Repairs", "Hull", "Scrape", "Paint", "Rig", "New mast", "Launch",
            ],
        ),
        ("git", &["keel", "sails", "mast", "v1", "main"]),
        (
            "journey",
            &[
                "A day at sea",
                "Morning",
                "Coffee",
                "Cast off",
                "Evening",
                "Find a place",
                "Ada",
                "Moss",
            ],
        ),
        (
            "mindmap",
            &[
                "Harbour",
                "Boats",
                "Ferries",
                "Fishing",
                "People",
                "Harbour master",
                "Sailors",
                "Storm",
                "Weather",
                "Tides",
            ],
        ),
        (
            "pie",
            &[
                "Boats in the harbour",
                "Sailing",
                "42",
                "Fishing",
                "30.5",
                "Ferries",
                "8",
            ],
        ),
        (
            "quadrant",
            &[
                "Boats", "Slow", "Fast", "Small", "Large", "Ferries", "Freight", "Rowing",
                "Racing", "Heron", "Swift",
            ],
        ),
        (
            "requirement",
            &[
                "lights",
                "ID: 1",
                "Text: Every boat has lights.",
                "Risk: High",
                "ferry",
                "Type: boat",
                "«satisfies»",
            ],
        ),
        (
            "sankey",
            &[
                "Sea 30",
                "River 12",
                "Harbour 42",
                "Market 25",
                "Storage 17",
            ],
        ),
        (
            "sequence",
            &[
                "Ada",
                "Harbour office",
                "May I come in?",
                "Looks for a free place, which can",
                "take a while",
                "Place 12",
                "Come back tomorrow",
                "Clean the deck",
            ],
        ),
        (
            "state",
            &[
                "Outside",
                "Moored",
                "place given",
                "Unloading",
                "Empty",
                "Lights",
                "Dark",
                "waits for a signal",
            ],
        ),
        (
            "timeline",
            &[
                "A year at the pier",
                "First half",
                "March",
                "Repairs",
                "Paint",
                "May",
                "First guests",
                "Second half",
                "August",
                "Regatta",
                "October",
                "Last ferry",
            ],
        ),
        (
            "xychart",
            &["Guests", "Mar", "Apr", "May", "Jun", "Per day", "80"],
        ),
    ];
    assert_eq!(words.map(|(kind, _)| kind), KINDS);
    let mut missing = Vec::new();
    for (kind, words) in words {
        let found = texts(&drawn(&source(kind)));
        for word in words {
            if !found.iter().any(|text| text == word) {
                missing.push(format!("{kind}: {word:?} isn't in {found:?}"));
            }
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}
