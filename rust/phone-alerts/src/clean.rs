//! Makes a text from outside fit for a notification: one line, nothing that hides or turns it, and not too long.

/// The most characters of a name.
pub(crate) const NAME: usize = 64;
/// The most characters of a question and of any other single line.
pub(crate) const LINE: usize = 150;

/// The text on one line and cut to `limit` characters, or nothing if nothing is left.
pub(crate) fn line(text: &str, limit: usize) -> Option<String> {
    let kept: String = text.chars().filter(|c| !is_unwanted(*c)).collect();
    let cut = cut(kept.trim(), limit);
    (!cut.is_empty()).then(|| cut.to_owned())
}

/// The text with its line breaks, without everything else that [`line`] takes out.
pub(crate) fn lines(text: &str) -> Option<String> {
    // Windows writes two characters for one line break. The first one goes with the control characters.
    let kept: String = (text.chars())
        .filter(|c| *c == '\n' || !is_unwanted(*c))
        .collect();
    let kept = kept.trim();
    (!kept.is_empty()).then(|| kept.to_owned())
}

/// The words of the text with one space between them, so that a line break doesn't join two of them.
pub(crate) fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether a character ends a line, does something instead of showing something, or turns the direction of writing. The
/// last ones could make "gnp.exe" out of a file's name.
fn is_unwanted(c: char) -> bool {
    c.is_control()
        || is_line_break(c)
        || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

pub(crate) fn is_line_break(c: char) -> bool {
    matches!(c, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// Whether a character has no picture of its own and only changes how others are shown. A name can hide something with
/// them. This is Unicode's category "Format".
pub(crate) fn is_format(c: char) -> bool {
    matches!(c,
        '\u{AD}' | '\u{600}'..='\u{605}' | '\u{61C}' | '\u{6DD}' | '\u{70F}' | '\u{890}'..='\u{891}' | '\u{8E2}'
        | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}'
        | '\u{2066}'..='\u{206F}' | '\u{FEFF}' | '\u{FFF9}'..='\u{FFFB}' | '\u{110BD}' | '\u{110CD}'
        | '\u{13430}'..='\u{1343F}' | '\u{1BCA0}'..='\u{1BCA3}' | '\u{1D173}'..='\u{1D17A}' | '\u{E0001}'
        | '\u{E0020}'..='\u{E007F}')
}

/// The beginning of a text with at most `limit` characters as a person counts them. A letter with its accents is one, and
/// so is a family of four or a flag.
pub(crate) fn cut(text: &str, limit: usize) -> &str {
    let mut count = 0;
    let mut now = Character::default();
    for (at, c) in text.char_indices() {
        if now.goes_on_with(c) {
            continue;
        }
        if count == limit {
            return &text[..at];
        }
        count += 1;
    }
    text
}

/// The character that is being read, as far as the next part needs it.
#[derive(Default)]
struct Character {
    last: Option<char>,
    parts: usize,
    /// How many of the letters that flags are made of stand here in a row.
    of_flags: usize,
}

impl Character {
    /// More than the longest emoji has. Without a limit, a name could grow over the whole screen by its accents.
    const PARTS: usize = 16;

    /// Takes the next part, and says whether it still belongs to the same character.
    fn goes_on_with(&mut self, c: char) -> bool {
        let is_flag = matches!(c, '\u{1F1E6}'..='\u{1F1FF}');
        let belongs = self.last.is_some_and(|last| {
            self.parts < Self::PARTS
                && (changes_the_one_before(c)
                    || (last == '\u{200D}' && is_picture(c))
                    || (is_flag && self.of_flags == 1)
                    || (joins_the_next(last) && c.is_alphabetic()))
        });
        self.parts = if belongs { self.parts + 1 } else { 1 };
        self.of_flags = match (is_flag, belongs) {
            (true, true) => self.of_flags + 1,
            (true, false) => 1,
            _ => 0,
        };
        self.last = Some(c);
        belongs
    }
}

fn is_picture(c: char) -> bool {
    matches!(c, '\u{2190}'..='\u{2BFF}' | '\u{1F000}'..='\u{1FAFF}')
}

/// Accents, signs of vowels, the colour of a skin and the like.
fn changes_the_one_before(c: char) -> bool {
    if c.is_ascii() {
        return false;
    }
    // Rust knows the characters that extend others, but tells it only here: it writes them as a number. It does the same
    // with those that have no picture, and for them it does no harm.
    let is_extending = c.escape_debug().len() > 1;
    let is_colour = matches!(c, '\u{1F3FB}'..='\u{1F3FF}');
    is_extending || is_colour || is_vowel_sign(c)
}

/// The signs of the scripts of India and its neighbours that take room of their own, and the vowels of Hangul's old
/// letters. Rust's list doesn't have them.
fn is_vowel_sign(c: char) -> bool {
    let c = u32::from(c);
    match c {
        // Unicode has nine scripts here, each with the same signs in the same places.
        0x0B83 => false,
        0x0900..=0x0D7F => matches!(c % 0x80, 0x01..=0x03 | 0x3E..=0x4D),
        0x0D82..=0x0D83 | 0x0DCF..=0x0DDF | 0x0DF2..=0x0DF3 => true,
        0x0E33 | 0x0EB3 | 0x1031 | 0x103B..=0x103C | 0x17B6..=0x17C8 => true,
        0x1160..=0x11FF | 0xD7B0..=0xD7FB => true,
        _ => false,
    }
}

/// The sign that makes one letter out of two.
fn joins_the_next(c: char) -> bool {
    matches!(
        c,
        '\u{94D}' | '\u{9CD}' | '\u{ACD}' | '\u{B4D}' | '\u{C4D}' | '\u{D4D}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_has_no_breaks_no_controls_and_no_turns() {
        assert_eq!(line(" a\nb\r\u{0}\u{85}\u{2028}c ", 9), Some("abc".into()));
        assert_eq!(
            line("gnp\u{202E}exe\u{2066}.\u{2069}", 9),
            Some("gnpexe.".into())
        );
        assert_eq!(line(" \n\u{7}\u{2029} ", 9), None);
        assert_eq!(lines("a\r\n\tb\u{202A}\n"), Some("a\nb".into()));
        assert_eq!(words(" a\n b\tc "), "a b c");
    }

    #[test]
    fn a_cut_never_goes_through_a_character() {
        for one in [
            "a",
            "ß",
            "界",
            "e\u{301}",
            "👨‍👩‍👧‍👦",
            "👍🏽",
            "❤️",
            "🇩🇪",
            "1️⃣",
            "🏴󠁧󠁢󠁥󠁮󠁧󠁿",
            "नि",
            "क्ष",
            "கோ",
            "ก็",
            "각",
        ] {
            let text = one.repeat(5);
            assert_eq!(cut(&text, 3), one.repeat(3), "{one}");
            assert_eq!(cut(&text, 5), text);
            assert_eq!(cut(&text, 0), "");
        }
        assert_eq!(cut("👩 👩", 1), "👩");
    }

    #[test]
    fn a_character_cant_grow_without_an_end() {
        let tower = format!("a{}", "\u{301}".repeat(500));
        assert_eq!(cut(&tower, 2).chars().count(), 32);
    }
}
