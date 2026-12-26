//! Sources that somebody has written to do harm, or that a Fonso has got wrong. Each ends as a whole drawing or as none.
//!
//! All run on a thread with less room for calls within calls than the app's thread has. If that weren't enough, the whole
//! program would end, and no `catch_unwind` could help.

use alfonso_diagram::{LONGEST_SOURCE, draw};

use crate::kinds::sources;
use crate::{MadeUp, is_whole};

/// The app's thread has 4 MB. Without optimization each call takes far more room, so this is hard enough.
const ROOM: usize = 2 * 1024 * 1024;

fn on_a_small_thread(work: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(ROOM)
        .spawn(work)
        .expect("a thread")
        .join()
        .expect("nothing goes wrong");
}

fn tried(source: &str) -> bool {
    let drawing = draw(source, 346.0, false, MadeUp::default());
    if let Some(drawing) = &drawing {
        is_whole(drawing);
        assert!(drawing.to_bytes().len() < 4 * 1024 * 1024);
    }
    drawing.is_some()
}

struct Chance(u64);

impl Chance {
    fn next(&mut self, below: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % below
    }
}

#[test]
fn a_source_that_ends_anywhere() {
    on_a_small_thread(|| {
        for (_, source) in sources() {
            for (end, _) in source.char_indices() {
                tried(&source[..end]);
            }
        }
    });
}

#[test]
fn a_source_with_wrong_signs() {
    on_a_small_thread(|| {
        let signs: Vec<char> =
            "\"'`<>[](){}|:;,-=~.*&#%@/\\\n \tA9ß日🚢\u{0}\u{7}\u{301}\u{200D}\u{202E}\u{2028}"
                .chars()
                .collect();
        let mut chance = Chance(1);
        for (_, source) in sources() {
            for _ in 0..200 {
                let mut broken: Vec<char> = source.chars().collect();
                for _ in 0..=chance.next(4) {
                    let at = chance.next(broken.len());
                    match chance.next(3) {
                        0 => broken[at] = signs[chance.next(signs.len())],
                        1 => broken.insert(at, signs[chance.next(signs.len())]),
                        _ => drop(broken.remove(at)),
                    }
                }
                tried(&broken.into_iter().collect::<String>());
            }
        }
    });
}

/// Lines of one kind in another, and lines in any order.
#[test]
fn a_source_of_mixed_lines() {
    on_a_small_thread(|| {
        let sources = sources();
        let lines: Vec<&str> = sources
            .iter()
            .flat_map(|(_, source)| source.lines())
            .collect();
        let mut chance = Chance(2);
        for _ in 0..1_500 {
            let head = sources[chance.next(sources.len())]
                .1
                .lines()
                .next()
                .unwrap_or_default();
            let body: Vec<_> = (0..chance.next(25))
                .map(|_| lines[chance.next(lines.len())])
                .collect();
            tried(&format!("{head}\n{}", body.join("\n")));
        }
    });
}

#[test]
fn random_bytes() {
    on_a_small_thread(|| {
        let mut chance = Chance(3);
        for _ in 0..500 {
            let bytes: Vec<u8> = (0..chance.next(400))
                .map(|_| chance.next(256) as u8)
                .collect();
            let text = String::from_utf8_lossy(&bytes);
            tried(&text);
            tried(&format!("flowchart TD\n{text}"));
            tried(&format!("sequenceDiagram\n{text}"));
        }
    });
}

#[test]
fn deep_nesting() {
    on_a_small_thread(|| {
        for depth in [1, 7, 8, 9, 100, 1_000] {
            let nested = |head: &str, begin: &str, middle: &str, end: &str| {
                let source = format!(
                    "{head}\n{}{middle}\n{}",
                    begin.repeat(depth),
                    end.repeat(depth)
                );
                let is_drawn = tried(&source[..source.len().min(LONGEST_SOURCE)]);
                assert!(!is_drawn || depth <= 9, "{head} at {depth}");
            };
            nested("flowchart TD", "subgraph s\n", "A-->B", "end\n");
            nested("sequenceDiagram", "loop x\n", "A->>B: hi", "end\n");
            nested("stateDiagram-v2", "state s {\n", "A --> B", "}\n");
            nested("block-beta", "block\n", "a", "end\n");
            nested(
                "C4Context",
                "Boundary(b, \"b\") {\n",
                "Person(a, \"a\")",
                "}\n",
            );
            tried(&format!(
                "mindmap\n{}",
                (0..depth)
                    .map(|deep| format!("{}n\n", " ".repeat(deep.min(100))))
                    .collect::<String>()
            ));
            tried(&format!(
                "flowchart TD\nA{}x{}",
                "[".repeat(depth),
                "]".repeat(depth)
            ));
            tried(&format!(
                "flowchart TD\nA[{}x{}]",
                "(".repeat(depth),
                ")".repeat(depth)
            ));
            tried(&format!("classDiagram\nclass A{}", "~T".repeat(depth)));
        }
    });
}

/// The largest that fit into a source and into the 400 things that Rune reads, and some beyond that.
pub(crate) fn huge() -> Vec<(&'static str, String)> {
    let lines = |head: &str, most: usize, line: &dyn Fn(usize) -> String| {
        let mut source = format!("{head}\n");
        for number in 0.. {
            let line = line(number);
            if source.len() + line.len() + 1 > LONGEST_SOURCE || number == most {
                break;
            }
            source += &line;
            source.push('\n');
        }
        source
    };
    vec![
        ("a star", lines("flowchart TD", 199, &|number| format!("N0 --> N{}", number % 199 + 1))),
        ("a chain", lines("flowchart LR", 199, &|number| format!("N{} --> N{}", number % 199, number % 199 + 1))),
        ("a tangle", lines("flowchart TD", 150, &|number| format!("N{} --> N{}", number * 7 % 60, number * 13 % 61))),
        ("a tangle of names", lines("flowchart TD", 200, &|number| format!("N{} -->|a name {number}| N{}", number * 7 % 40, number * 13 % 41))),
        ("long chords", lines("flowchart TD", 160, &|number| if number < 120 { format!("N{number} --> N{}", number + 1) } else { format!("N{} --> N{}", number % 10, 25 + number % 9) })),
        ("a square of arrows", "flowchart TD\nA & B & C & D & E & F & G & H & I & J & K & L --> a & b & c & d & e & f & g & h & i & j & k & l".into()),
        ("many states", lines("stateDiagram-v2", 200, &|number| format!("s{} --> s{}", number * 3 % 80, number * 11 % 83))),
        ("many classes", lines("classDiagram", 200, &|number| format!("C{} <|-- C{} : is", number * 3 % 70, number * 11 % 73))),
        ("many entities", lines("erDiagram", 200, &|number| format!("E{} ||--o{{ E{} : has", number * 3 % 70, number * 11 % 73))),
        ("many messages", lines("sequenceDiagram", 398, &|number| format!("P{}->>P{}: message {number}", number % 9, (number + 4) % 9))),
        ("many people", lines("sequenceDiagram", 300, &|number| format!("P{}-->>P{}: hi", number % 60, (number * 7) % 60))),
        ("many tasks", lines("gantt\ndateFormat YYYY-MM-DD", 398, &|number| format!("Task {number} : t{number}, 2026-01-01, {}d", number + 1))),
        ("a gantt of centuries", "gantt\ndateFormat YYYY-MM-DD\ntickInterval 1day\nexcludes weekends\nA : a, 0001-01-01, 9999-12-31\nB : b, after a, 99999w".into()),
        ("many slices", lines("pie", 398, &|number| format!("\"s{number}\" : {}", number + 1))),
        ("a mindmap", lines("mindmap\nroot", 398, &|number| format!("{}n{number}", " ".repeat(1 + number % 6)))),
        ("a timeline", lines("timeline", 199, &|number| format!("{number} : event {number}"))),
        ("a journey", lines("journey", 398, &|number| format!("task {number}: 3: Me{}", number % 30))),
        ("many commits", lines("gitGraph", 398, &|number| if number % 5 == 0 { format!("branch b{number}") } else { "commit".into() })),
        ("many points", lines("quadrantChart", 398, &|number| format!("p{number}: [0.{number}, 0.5]"))),
        ("many bars", format!("xychart-beta\nbar [{}]", (0..398).map(|number| number.to_string()).collect::<Vec<_>>().join(","))),
        ("extreme bars", "xychart-beta\ny-axis 0 --> 1e38\nbar [1e38, -1e38, 1e-38, 0]\nline [1e38, 3]".into()),
        ("a sankey", lines("sankey-beta", 200, &|number| format!("a{},b{},{}", number % 40, number * 7 % 41, number + 1))),
        ("a sankey in a circle", lines("sankey-beta", 100, &|number| format!("a{},a{},1", number % 50, (number * 7 + 1) % 50))),
        ("many blocks", lines("block-beta\ncolumns 7", 398, &|number| format!("b{number}"))),
        ("a wide block", "block-beta\ncolumns 99999999\na:99999999 b".into()),
        ("many requirements", lines("requirementDiagram", 398, &|number| format!("element e{number} {{\ntype: t\n}}"))),
        ("many systems", lines("C4Context", 398, &|number| format!("System(s{number}, \"System {number}\", \"words about it\")"))),
        ("one long word", format!("flowchart TD\nA[{}]", "a".repeat(LONGEST_SOURCE - 20))),
        ("many short words", format!("flowchart TD\nA[{}]", "a ".repeat((LONGEST_SOURCE - 20) / 2))),
        ("a long name on each arrow", lines("flowchart TD", 200, &|number| format!("A-->|{} {number}|B", "word ".repeat(10)))),
        ("a very long arrow", format!("flowchart TD\nA {}> B", "-".repeat(10_000))),
        ("brackets", format!("flowchart TD\nA{}", "[(".repeat(8_000))),
        ("signs of XML", format!("flowchart TD\nA[\"{}\"]", "&lt;&amp;'".repeat(500))),
        ("empty lines", format!("flowchart TD\nA[a{}b]", "<br>".repeat(3_000))),
    ]
}

#[test]
fn huge_sources() {
    on_a_small_thread(|| {
        let mut drawn = 0;
        for (name, source) in huge() {
            assert!(
                source.len() <= LONGEST_SOURCE,
                "{name} has {} bytes",
                source.len()
            );
            drawn += usize::from(tried(&source));
        }
        // Else the test would show nothing.
        assert!(drawn >= 10, "only {drawn} are drawn");
    });
}

#[test]
fn a_source_or_a_width_beyond_the_limits() {
    let flow = "flowchart TD\n A --> B";
    let padded = |length: usize| flow.to_owned() + &" ".repeat(length - flow.len());
    assert!(tried(&padded(LONGEST_SOURCE)));
    assert!(!tried(&padded(LONGEST_SOURCE + 1)));
    assert!(!tried(""));
    for width in [
        159.0,
        2_049.0,
        0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ] {
        assert_eq!(draw(flow, width, false, MadeUp::default()), None, "{width}");
    }
    for width in [160.0, 2_048.0] {
        assert!(
            draw(flow, width, true, MadeUp::default()).is_some(),
            "{width}"
        );
    }
}

/// Says how long the largest sources take, for a person who wants to know. Nothing is compared, because a time says more about
/// the computer than about the program: `cargo test --release -- --ignored --nocapture times`.
#[test]
#[ignore = "only prints"]
fn times_of_huge_sources() {
    let mut times: Vec<_> = huge()
        .into_iter()
        .map(|(name, source)| {
            let begins = std::time::Instant::now();
            let drawing = draw(&source, 346.0, false, MadeUp::default());
            (
                begins.elapsed(),
                name,
                drawing.map(|drawing| (drawing.items.len(), drawing.to_bytes().len())),
            )
        })
        .collect();
    times.sort();
    for (time, name, drawing) in times.iter().rev() {
        println!("{:>9.2} ms  {name}: {drawing:?}", time.as_secs_f64() * 1e3);
    }
}
