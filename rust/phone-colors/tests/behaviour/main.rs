//! What the crate promises.

mod inks;
mod languages;
mod limits;
mod pieces;

use std::ops::Range;

use phone_colors::{Code, Language, Part};

fn code(word: &str) -> Code {
    Code::new(Language::of_word(word).unwrap_or_else(|| panic!("no language is called {word}")))
}

/// The kinds of a line, as a person can read them: `keyword "let", number "1"`.
fn said(line: &str, parts: &[Part]) -> String {
    let units: Vec<u16> = line.encode_utf16().collect();
    let part = |part: &Part| {
        let range = part.units.start as usize..part.units.end as usize;
        format!(
            "{} {:?}",
            part.kind.name(),
            String::from_utf16(&units[range]).expect("whole signs")
        )
    };
    parts.iter().map(part).collect::<Vec<_>>().join(", ")
}

/// All kinds of a text whose lines come one by one and are asked for in `windows`.
fn all(word: &str, lines: &[&str], windows: impl Iterator<Item = Range<usize>>) -> Vec<Vec<Part>> {
    let mut code = code(word);
    let mut found = vec![Vec::new(); lines.len()];
    for window in windows {
        while code.count() < window.end {
            code.add(lines[code.count()]);
        }
        for (line, parts) in window.clone().zip(code.parts(window)) {
            found[line] = parts;
        }
    }
    found
}
