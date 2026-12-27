//! The recorded replies as the screen gets them, in a file for the tests of `written/`. So those draw what the real reader has made, and
//! compare their own words for copying with these.

use std::path::Path;

use phone_words::{
    Block, Growing, ListItem, Named, Numbered, Place, Style, StyledText, Tags, Target, Written,
    apply, marked,
};
use serde_json::{Value, json};

use crate::recorded::{fixture, replies};
use crate::screen::{Dice, Fonsos};

const SAMPLES: [&str; 7] = [
    "192-table-and-badges",
    "193-code-and-callout",
    "194-diagram-and-card",
    "195-marked-words",
    "inside-of-each-other",
    "from-right-to-left",
    "other-scripts",
];

fn text(text: &StyledText) -> Value {
    let styles = text.styles.iter().map(|its| {
        let mut out = vec![json!(its.letters.start), json!(its.letters.end)];
        match &its.style {
            Style::Link { target, bare } => {
                out.extend([json!("Link"), self::target(target), json!(bare)]);
            }
            Style::Mention(Named::Fonso(id)) => out.extend([json!("Mention"), json!(id)]),
            Style::Mention(named) => out.extend([json!(format!("{named:?}"))]),
            Style::Badge { words, tone } => {
                out.extend([json!("Badge"), json!(words), json!(format!("{tone:?}"))]);
            }
            Style::Toned(tone) => out.extend([json!("Toned"), json!(format!("{tone:?}"))]),
            Style::Ink(ink) => out.extend([json!("Ink"), json!(format!("{ink:?}"))]),
            plain => out.push(json!(format!("{plain:?}"))),
        }
        Value::Array(out)
    });
    json!([text.text, styles.collect::<Vec<_>>()])
}

pub(crate) fn misled_json(its: &Option<phone_words::Misled>) -> Value {
    match its {
        Some(its) => json!([&*its.says, &*its.leads, &*its.address]),
        None => Value::Null,
    }
}

fn target(target: &Target) -> Value {
    match target {
        Target::Web { address, misled } => json!(["Web", &**address, misled_json(misled)]),
        Target::File { path, line } => json!(["File", &**path, line]),
        Target::Artifact { id, .. } => json!(["Artifact", &**id]),
        Target::Question(id) => json!(["Question", &**id]),
        Target::Nothing => json!(["Nothing"]),
    }
}

fn texts(all: &[StyledText]) -> Vec<Value> {
    all.iter().map(text).collect()
}

fn blocks(all: &[Block]) -> Vec<Value> {
    all.iter().map(block).collect()
}

fn block(block: &Block) -> Value {
    match block {
        Block::Paragraph(its) => json!(["Paragraph", text(its)]),
        Block::Heading { level, text: its } => json!(["Heading", level, text(its)]),
        Block::Code {
            language,
            text: its,
            of,
        } => json!(["Code", language, text(its), of]),
        Block::List { start, items } => {
            let item = |its: &ListItem| json!([its.task, blocks(&its.blocks)]);
            json!(["List", start, items.iter().map(item).collect::<Vec<_>>()])
        }
        Block::Quote(its) => json!(["Quote", blocks(its)]),
        Block::Table {
            columns,
            head,
            rows,
            of,
        } => {
            let columns: Vec<_> = columns.iter().map(|its| format!("{its:?}")).collect();
            let rows: Vec<_> = rows.iter().map(|its| texts(&its.cells)).collect();
            json!(["Table", columns, texts(head), rows, of])
        }
        Block::Rule => json!(["Rule"]),
        Block::Callout {
            tone,
            title,
            blocks: its,
        } => {
            json!([
                "Callout",
                format!("{tone:?}"),
                title.as_ref().map(text),
                blocks(its)
            ])
        }
        Block::LinkCard {
            address,
            host,
            title,
            about,
            misled,
        } => {
            json!([
                "LinkCard",
                address,
                host,
                text(title),
                about.as_ref().map(text),
                misled_json(misled)
            ])
        }
        Block::NotDrawn { what, words } => {
            json!(["NotDrawn", format!("{what:?}"), words.as_ref().map(text)])
        }
        Block::Other(its) => json!(["Other", texts(its)]),
    }
}

fn numbered(its: &Numbered) -> Value {
    json!([its.number, block(&its.block)])
}

/// Some places between which words are copied, and what they are.
fn copies(written: &Written, dice: &mut Dice) -> Vec<Value> {
    let mut places = Vec::new();
    for its in &written.blocks {
        for (nth, text) in its.block.texts().iter().enumerate() {
            let mut unit = 0;
            for sign in text.text.chars() {
                places.push((its.number, nth as u32, unit));
                unit += sign.len_utf16() as u32;
            }
            places.push((its.number, nth as u32, unit));
        }
    }
    let mut out = Vec::new();
    for _ in 0..4 {
        if places.is_empty() {
            break;
        }
        let mut pick = || places[dice.roll(places.len())];
        let (one, other) = (pick(), pick());
        let (from, to) = (one.min(other), one.max(other));
        let place = |(block, text, letter)| Place {
            block,
            text,
            letter,
        };
        out.push(json!([
            [from.0, from.1, from.2],
            [to.0, to.1, to.2],
            marked(written, place(from), place(to))
        ]));
    }
    out
}

/// The same text while it's being written, one word after the other. A block in which nothing is new is the same entry as before.
fn growing(source: &str) -> Value {
    let mut text = Growing::new(Tags::Ours);
    let mut screen = Written::default();
    let mut seen: Vec<Numbered> = Vec::new();
    let mut states: Vec<Vec<usize>> = Vec::new();
    let mut keep = |screen: &Written| {
        let state = screen.blocks.iter().map(|its| {
            seen.iter().rposition(|old| old == its).unwrap_or_else(|| {
                seen.push(its.clone());
                seen.len() - 1
            })
        });
        let state: Vec<usize> = state.collect();
        if states.last() != Some(&state) {
            states.push(state);
        }
    };
    for piece in source.split_inclusive(' ') {
        apply(&mut screen, &text.push(piece.as_bytes(), &Fonsos)).unwrap();
        keep(&screen);
    }
    apply(&mut screen, &text.is_stored(source, &Fonsos)).unwrap();
    keep(&screen);
    json!({"blocks": seen.iter().map(numbered).collect::<Vec<_>>(), "states": states})
}

/// `ALFONSO_WRITE=1 cargo test -p phone-words for_kotlin` writes the file anew.
#[test]
fn the_file_for_kotlin_has_what_the_screen_gets() {
    let samples = SAMPLES.map(|name| {
        (
            name.to_owned(),
            fixture(&format!("for-the-screen/{name}.md")),
        )
    });
    let mut dice = Dice(0x2545_f491_4f6c_dd1d);
    let mut lines = Vec::new();
    for (nth, (name, source)) in samples.iter().cloned().chain(replies()).enumerate() {
        let written = Growing::stored(&source, Tags::Ours, &Fonsos)
            .written()
            .clone();
        let its: Vec<_> = written.blocks.iter().map(numbered).collect();
        let mut out = json!({
            "name": name, "blocks": its, "of": written.of, "plain": written.plain(), "marked": copies(&written, &mut dice)
        });
        if nth < SAMPLES.len() {
            out["growing"] = growing(&source);
        }
        lines.push(out.to_string());
    }
    let text = format!("[\n{}\n]\n", lines.join(",\n"));
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../written/src/test/resources/replies.json");
    if std::env::var_os("ALFONSO_WRITE").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        kept == text,
        "written/src/test/resources/replies.json is another one: ALFONSO_WRITE=1 makes it anew"
    );
}
