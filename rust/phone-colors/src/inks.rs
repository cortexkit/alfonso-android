//! From the 73 kinds of Rune to the sixteen meanings that have a color, and from lines to a whole text.

use std::ops::Range;
use std::sync::OnceLock;

use phone_words::{Ink, Style, Styled};

use crate::{Code, Kind, Language, Part};

/// A text gets at most about so many parts. A screen measures and draws each of them by itself, and a page of ordinary code has a few
/// hundred. Only a program that a machine has written has more, and what comes behind them stays without colors.
pub const MOST_PARTS: usize = 5_000;

/// The same table as on the computers (`rune-kit`, `syntax.rs`), which follows the theme of OpenCode's desktop app. A name that isn't here
/// takes the meaning of the name without its last word: `keyword.control` is a `keyword`. In the order of the alphabet.
///
/// `None` is drawn as the text itself, and so are two kinds that have a name of their own on the computer: a variable, which is hardly
/// brighter than the text there, and a parameter, which has just its color.
const INKS: &[(&str, Option<Ink>)] = &[
    ("attribute", Some(Ink::Attribute)),
    ("boolean", Some(Ink::Number)),
    ("comment", Some(Ink::Comment)),
    ("constant", Some(Ink::Number)),
    ("constructor", Some(Ink::Type)),
    ("diff.minus", Some(Ink::Deleted)),
    ("diff.plus", Some(Ink::Inserted)),
    ("embedded", None),
    ("emphasis", None),
    ("enum", Some(Ink::Type)),
    ("function", Some(Ink::Function)),
    ("hint", Some(Ink::Comment)),
    ("keyword", Some(Ink::Keyword)),
    ("keyword.operator", Some(Ink::Operator)),
    ("label", Some(Ink::Number)),
    ("link_text", Some(Ink::Link)),
    ("link_uri", Some(Ink::Keyword)),
    ("namespace", Some(Ink::Number)),
    ("number", Some(Ink::Number)),
    ("operator", Some(Ink::Operator)),
    ("predictive", Some(Ink::Comment)),
    ("preproc", Some(Ink::Keyword)),
    ("primary", Some(Ink::Link)),
    ("property", Some(Ink::Property)),
    ("punctuation", Some(Ink::Punctuation)),
    ("punctuation.special", Some(Ink::Keyword)),
    ("selector", Some(Ink::Keyword)),
    ("selector.class", Some(Ink::Attribute)),
    ("selector.id", Some(Ink::Function)),
    ("selector.pseudo", Some(Ink::Operator)),
    ("string", Some(Ink::String)),
    ("string.escape", Some(Ink::Number)),
    ("string.regex", Some(Ink::Regex)),
    ("string.special", Some(Ink::Number)),
    ("tag", Some(Ink::Keyword)),
    ("tag.component.jsx", Some(Ink::Type)),
    ("text", None),
    ("text.literal", Some(Ink::String)),
    ("title", Some(Ink::Heading)),
    ("type", Some(Ink::Type)),
    ("variable", None),
    ("variable.parameter", None),
    ("variable.special", Some(Ink::Number)),
    ("variant", Some(Ink::Number)),
];

impl Kind {
    /// What it means for its color. `None` for what looks like the text.
    pub fn ink(self) -> Option<Ink> {
        static TABLE: OnceLock<Vec<Option<Ink>>> = OnceLock::new();
        let table = TABLE.get_or_init(|| Kind::all().map(|kind| of_name(kind.name())).collect());
        table.get(usize::from(self.number())).copied().flatten()
    }
}

fn of_name(mut name: &str) -> Option<Ink> {
    loop {
        if let Some((_, ink)) = INKS.iter().find(|(its, _)| *its == name) {
            return *ink;
        }
        name = &name[..name.rfind('.')?];
    }
}

/// The parts of a piece of code of several lines, by their places in the whole text. Neighbors that mean the same are one part, also over
/// blanks and over the end of a line.
pub fn inks(language: Language, text: &str) -> Vec<Styled> {
    let mut code = Code::new(language);
    text.split('\n').for_each(|line| code.add(line));
    let mut out = Joined::default();
    for (line, parts) in text.split('\n').zip(code.parts(0..code.count())) {
        let before = (out.all.len(), out.all.last().map(|last| last.letters.end));
        out.takes(line, &parts);
        out.at += 1;
        if out.all.len() > MOST_PARTS {
            // The line at which it's too much gets nothing, so that no line has colors in its first half only.
            out.all.truncate(before.0);
            if let (Some(last), Some(end)) = (out.all.last_mut(), before.1) {
                last.letters.end = end;
            }
            break;
        }
    }
    out.all
}

impl Code {
    /// The same for single lines, counted from zero, each with places of its own. There's an entry for each line that was added.
    pub fn inks(&mut self, lines: Range<usize>) -> Vec<Vec<Styled>> {
        let start = lines.start.min(self.count());
        let parts = self.parts(lines).into_iter().enumerate();
        let inks = parts.map(|(nth, parts)| {
            let mut out = Joined::default();
            if !parts.is_empty() {
                out.takes(self.line(start + nth), &parts);
            }
            out.all
        });
        inks.collect()
    }
}

#[derive(Default)]
struct Joined {
    all: Vec<Styled>,
    /// So many units stand before the next line.
    at: u32,
    /// Nothing but blanks has come since the last part.
    is_blank: bool,
}

impl Joined {
    fn takes(&mut self, line: &str, parts: &[Part]) {
        let mut letters = line.chars();
        let mut unit = 0;
        // Goes on to this place and says whether only blanks stood before it.
        let mut goes_to = |to: u32| {
            let mut is_blank = true;
            while unit < to
                && let Some(letter) = letters.next()
            {
                unit += letter.len_utf16() as u32;
                is_blank &= letter.is_whitespace();
            }
            is_blank
        };
        for part in parts {
            self.is_blank &= goes_to(part.units.start);
            let is_blank = goes_to(part.units.end);
            let Some(ink) = part.kind.ink() else {
                self.is_blank &= is_blank;
                continue;
            };
            let end = self.at + part.units.end;
            match self.all.last_mut() {
                Some(last) if self.is_blank && last.style == Style::Ink(ink) => {
                    last.letters.end = end;
                }
                _ => self.all.push(Styled {
                    letters: self.at + part.units.start..end,
                    style: Style::Ink(ink),
                }),
            }
            self.is_blank = true;
        }
        self.is_blank &= goes_to(u32::MAX);
        self.at += unit;
    }
}
