//! A few words that a Fonso has written into a field of its own, such as a step on its board.

use crate::block::{Block, Styled, StyledText, units};
use crate::{Alone, Growing, Tags};

/// It stands before each line while that is read. No block of Markdown begins with it, and to the marks behind it it's the same as the
/// beginning of a line.
const SHIELD: char = '(';

/// Reads links, bold and slanted words, code and what is struck through, and nothing else. What means something only at the beginning
/// of a line stays as it is written: "> 5 ms is too slow" is no quote in such a field, and "1. " no list. The iPhone does the same.
///
/// Each line is read by itself and stays a line. A link that leads nowhere is only words.
///
/// ```
/// use phone_words::{Style, Target, among_words};
///
/// let step = among_words("Read [the draft](/home/ada/draft.md:12) **today**");
/// assert_eq!(step.text, "Read the draft today");
/// let target = Target::File { path: "/home/ada/draft.md".into(), line: Some(12) };
/// assert_eq!(step.styles[0].letters, 5..14);
/// assert_eq!(step.styles[0].style, Style::Link { target, bare: false });
/// ```
pub fn among_words(source: &str) -> StyledText {
    let mut out = StyledText::default();
    let mut before = 0;
    for (nth, line) in source.lines().enumerate() {
        if nth > 0 {
            out.text.push('\n');
            before += 1;
        }
        let words = line.trim_start();
        let blanks = &line[..line.len() - words.len()];
        out.text.push_str(blanks);
        before += units(blanks);
        let read = read(words);
        out.text.push_str(&read.text);
        out.styles.extend(read.styles.into_iter().map(|its| Styled {
            letters: its.letters.start + before..its.letters.end + before,
            ..its
        }));
        before += units(&read.text);
    }
    out
}

fn read(words: &str) -> StyledText {
    // Most have no mark at all, and a board has hundreds of them.
    let is_plain = !words.contains(['*', '_', '~', '`', '[', '<', '&', '\\', '#'])
        && !words.contains("://")
        && !words.contains("www.");
    if is_plain {
        return StyledText::plain(words);
    }
    let shielded = format!("{SHIELD}{words}");
    let written = Growing::stored(&shielded, Tags::None, &Alone).into_written();
    let mut blocks = written.blocks.into_iter().map(|its| its.block);
    let (Some(Block::Paragraph(text)), None) = (blocks.next(), blocks.next()) else {
        return StyledText::plain(words);
    };
    let Some(rest) = text.text.strip_prefix(SHIELD) else {
        return StyledText::plain(words);
    };
    let styles = text.styles.into_iter().map(|its| Styled {
        letters: its.letters.start.saturating_sub(1)..its.letters.end.saturating_sub(1),
        ..its
    });
    StyledText {
        styles: styles.collect(),
        text: rest.to_owned(),
    }
}
