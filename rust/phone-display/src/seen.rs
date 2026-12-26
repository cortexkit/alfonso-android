//! Texts of a stranger, made fit for the screen: cut where they are too long, and with every sign that nobody can see written
//! as a code.
//!
//! A template can come from anybody. So nothing in its words may turn the direction of a line, hide a part of it or push the
//! rest of the page away.

use phone_signed::is_hidden;

/// A text of one line. A break in it becomes a space, and a long one is cut at its end.
pub(crate) fn line(text: &str, most: usize) -> String {
    let (text, is_cut) = cut(text, most, true);
    if is_cut { text + "…" } else { text }
}

/// The same, cut in its middle, so that a path keeps its end.
pub(crate) fn line_cut_in_the_middle(text: &str, most: usize) -> String {
    let (whole, is_cut) = cut(text, most, true);
    if !is_cut {
        return whole;
    }
    let half = most / 2;
    let (start, _) = cut(text, most - half, true);
    let signs = text.char_indices().rev();
    let end = signs
        .take(half)
        .filter(|(at, sign)| !sticks(*sign) && !text[..*at].ends_with(JOINER))
        .last();
    let end = end.map_or("", |(at, _)| &text[at..]);
    format!("{start}…{}", cut(end, most, true).0)
}

/// A text of several lines.
pub(crate) fn lines(text: &str, most: usize) -> String {
    let (text, is_cut) = cut(text, most, false);
    if is_cut { text + "…" } else { text }
}

/// One line of a source text with the places in it that are marked. They come as bytes of `text` and go as UTF-16 units of
/// what is shown. One that isn't between two signs is dropped.
pub(crate) fn marked(text: &str, marks: &[(usize, usize)]) -> (String, Vec<(u32, u32)>) {
    let shown = |to: usize| -> Option<u32> {
        let before = text.get(..to)?;
        let units: usize = seen(before, text[to..].chars().next(), true)
            .encode_utf16()
            .count();
        u32::try_from(units).ok()
    };
    let line = line(text, crate::limits::LINE);
    let all = u32::try_from(line.encode_utf16().count()).unwrap_or(u32::MAX);
    let mut marks: Vec<_> = (marks.iter())
        .filter_map(|(from, to)| shown(*from).zip(shown(*to)))
        .map(|(from, to)| (from, to.min(all)))
        .filter(|(from, to)| from < to)
        .collect();
    marks.sort_unstable();
    (line, marks)
}

/// How many columns a text takes, roughly: signs of East Asia and emoji take two.
pub(crate) fn columns(text: &str) -> usize {
    (text.chars())
        .map(|sign| match sign {
            '\t' => 4,
            _ if sticks(sign) => 0,
            '\u{1100}'.. => 2,
            _ => 1,
        })
        .sum()
}

const JOINER: char = '\u{200D}';

/// Whether a sign belongs to the one before it, so that nothing is cut between the two.
fn sticks(sign: char) -> bool {
    matches!(sign, '\u{0300}'..='\u{036F}' | '\u{0483}'..='\u{0489}' | '\u{0591}'..='\u{05BD}'
        | '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{093A}'..='\u{093C}' | '\u{093E}'..='\u{094F}'
        | '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' | '\u{1AB0}'..='\u{1AFF}'
        | '\u{1DC0}'..='\u{1DFF}' | '\u{200C}' | JOINER | '\u{20D0}'..='\u{20FF}'
        | '\u{3099}' | '\u{309A}' | '\u{FE00}'..='\u{FE0F}' | '\u{FE20}'..='\u{FE2F}'
        | '\u{1F3FB}'..='\u{1F3FF}' | '\u{E0020}'..='\u{E007F}')
}

/// The first `most` signs of the text as they are shown, and whether something is missing behind them.
fn cut(text: &str, most: usize, one_line: bool) -> (String, bool) {
    let Some((mut end, mut next)) = text.char_indices().nth(most) else {
        return (seen(text, None, one_line), false);
    };
    while end > 0 && (sticks(next) || text[..end].ends_with(JOINER)) {
        let Some((before, sign)) = text[..end].char_indices().next_back() else {
            break;
        };
        (end, next) = (before, sign);
    }
    if end == 0 {
        // Nothing but signs that stick to each other. Nobody writes that, and it's cut anywhere.
        end = text.char_indices().nth(most).map_or(0, |(at, _)| at);
    }
    (seen(&text[..end], None, one_line), true)
}

/// The text with codes in the place of what nobody can see. `after` is the sign that follows the text.
fn seen(text: &str, after: Option<char>, one_line: bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut before = None;
    let mut signs = text.chars().peekable();
    while let Some(sign) = signs.next() {
        let next = signs.peek().copied().or(after);
        match sign {
            '\r' if next == Some('\n') => {}
            '\n' | '\t' if !one_line => out.push(sign),
            '\n' | '\t' | '\r' => out.push(' '),
            _ if !is_hidden(sign) || is_needed(sign, before, next) => out.push(sign),
            _ => out.push_str(&format!("⟨U+{:04X}⟩", u32::from(sign))),
        }
        before = Some(sign);
    }
    out
}

/// Whether a sign without a look of its own changes how its neighbors look, as emoji and some scripts need it: a joiner
/// between two signs, and a choice of the form behind one that has several.
fn is_needed(sign: char, before: Option<char>, next: Option<char>) -> bool {
    let is_shown = |sign: Option<char>| sign.is_some_and(|sign| !is_hidden(sign) && sign != ' ');
    match sign {
        '\u{200C}' | JOINER => {
            // An emoji can end with a choice of its form, and the joiner comes behind that.
            (is_shown(before) || before == Some('\u{FE0F}')) && is_shown(next)
        }
        '\u{FE0E}' | '\u{FE0F}' => before.is_some_and(has_forms),
        _ => false,
    }
}

/// Whether a sign can be drawn as an emoji and as an ordinary sign.
fn has_forms(sign: char) -> bool {
    matches!(sign, '#' | '*' | '0'..='9' | '©' | '®' | '\u{203C}'..='\u{3299}' | '\u{1F000}'..='\u{1FAFF}')
        && !is_hidden(sign)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_nobody_sees_is_written_as_a_code() {
        assert_eq!(line("rm\u{202E} -f\u{200B}", 200), "rm⟨U+202E⟩ -f⟨U+200B⟩");
        assert_eq!(lines("a\u{2028}b\n\tc\r\nd", 200), "a⟨U+2028⟩b\n\tc\nd");
        assert_eq!(line("a\nb\tc\r\nd", 200), "a b c d");
        // Emoji and Persian need these.
        for whole in ["👩‍💻 ✔️ 1️⃣ 🏳️‍🌈", "می‌خواهم"] {
            assert_eq!(line(whole, 200), whole);
        }
        // The same signs where they do nothing that could be seen.
        assert_eq!(line("a\u{FE0F} \u{200D}b", 200), "a⟨U+FE0F⟩ ⟨U+200D⟩b");
    }

    #[test]
    fn a_long_text_is_cut_between_two_letters() {
        assert_eq!(line("abcdef", 6), "abcdef");
        assert_eq!(line("abcdefg", 6), "abcdef…");
        assert_eq!(line("abcde\u{301}f", 5), "abcd…");
        assert_eq!(line("ab👩‍💻", 3), "ab…");
        assert_eq!(
            line_cut_in_the_middle("/a/long/path/name.rs", 10),
            "/a/lo…me.rs"
        );
        assert_eq!(line_cut_in_the_middle("/a/b.rs", 10), "/a/b.rs");
        assert_eq!(line(&"\u{301}".repeat(9), 3).chars().count(), 4);
    }

    #[test]
    fn marks_stay_on_their_words() {
        let (text, marks) = marked(
            "a\u{200B}b é😀x",
            &[(4, 5), (6, 8), (12, 13), (0, 99), (7, 8)],
        );
        assert_eq!(text, "a⟨U+200B⟩b é😀x");
        let units: Vec<u16> = text.encode_utf16().collect();
        let words: Vec<String> = (marks.iter())
            .map(|(from, to)| String::from_utf16_lossy(&units[*from as usize..*to as usize]))
            .collect();
        assert_eq!(words, ["b", "é", "x"]);
    }
}
