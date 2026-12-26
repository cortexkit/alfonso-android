//! The last words of a call. They're only in memory, and gone with the call.

use std::fmt;

use crate::events::Side;
use crate::limits::{CUT_WORD, SHOWN_LETTERS};

/// What was said last, and by whom.
///
/// [`Debug`](fmt::Debug) only says how long it is.
#[derive(Clone, PartialEq, Eq)]
pub struct Said {
    /// Who has said it.
    pub side: Side,
    /// The end of it, as much as the page shows.
    pub text: String,
}

impl fmt::Debug for Said {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Said({:?}, {} bytes)", self.side, self.text.len())
    }
}

/// The last words of both sides.
///
/// The provider's pieces don't say where a turn ends, and both sides can speak at once. So each has a text of its own, which the
/// words of the other never cut in two.
#[derive(Default)]
pub(crate) struct Words {
    person: String,
    fonso: String,
    last: Option<Side>,
}

impl fmt::Debug for Words {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Words({:?})", self.last)
    }
}

impl Words {
    pub fn add(&mut self, side: Side, piece: &str) {
        self.last = Some(side);
        let text = match side {
            Side::Person => &mut self.person,
            Side::Fonso => &mut self.fonso,
        };
        text.push_str(piece);
        let cut = text.len() - end_of(text).len();
        text.drain(..cut);
    }

    /// The end of what was said last, beginning with a whole word where there are words.
    pub fn said(&self) -> Option<Said> {
        let side = self.last?;
        let text = match side {
            Side::Person => &self.person,
            Side::Fonso => &self.fonso,
        };
        Some(shown(side, text))
    }
}

/// As much of the end of a text as [`shown`] needs. One letter more than is shown says that there was more.
pub(crate) fn end_of(text: &str) -> &str {
    &text[from_the_end(text, SHOWN_LETTERS + 1).unwrap_or(0)..]
}

/// The end of what somebody has said, as the page shows it.
pub(crate) fn shown(side: Side, text: &str) -> Said {
    let shown = match from_the_end(text, SHOWN_LETTERS) {
        None => text,
        Some(cut) => {
            let end = &text[cut..];
            let blank = (end.char_indices().take(CUT_WORD)).find(|(_, c)| c.is_whitespace());
            match blank {
                Some((at, blank)) => &end[at + blank.len_utf8()..],
                None => end.trim_start_matches(belongs_to_the_one_before),
            }
        }
    };
    Said {
        side,
        text: shown.to_owned(),
    }
}

/// Where the last so many letters begin, if there are more.
fn from_the_end(text: &str, letters: usize) -> Option<usize> {
    let (at, _) = text.char_indices().rev().nth(letters - 1)?;
    (at > 0).then_some(at)
}

/// Accents, signs that join two pictures, and colors of skin: what would stand there alone when the letter before it is cut off.
fn belongs_to_the_one_before(letter: char) -> bool {
    matches!(letter,
        '\u{300}'..='\u{36f}' | '\u{200d}' | '\u{fe00}'..='\u{fe0f}' | '\u{1f3fb}'..='\u{1f3ff}')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(pieces: &[(Side, &str)]) -> (Side, String) {
        let mut words = Words::default();
        for (side, piece) in pieces {
            words.add(*side, piece);
        }
        let said = words.said().expect("somebody has spoken");
        (said.side, said.text)
    }

    #[test]
    fn each_side_has_its_own_text() {
        use Side::{Fonso, Person};
        assert_eq!(Words::default().said(), None);
        let both = [(Fonso, "It's "), (Person, "Wait."), (Fonso, "done.")];
        assert_eq!(said(&both), (Fonso, "It's done.".to_owned()));
        assert_eq!(said(&both[..2]), (Person, "Wait.".to_owned()));
    }

    #[test]
    fn a_long_text_begins_with_a_whole_word() {
        let long = "word ".repeat(100);
        let (_, text) = said(&[(Side::Fonso, &long)]);
        assert!(text.starts_with("word "), "{text}");
        assert!((120..=SHOWN_LETTERS).contains(&text.chars().count()));

        // What is just as long as the page shows isn't cut.
        let fits = "a ".repeat(SHOWN_LETTERS / 2);
        assert_eq!(said(&[(Side::Fonso, &fits)]).1, fits);
    }

    #[test]
    fn a_text_without_blanks_is_cut_between_letters() {
        let long = "字".repeat(500);
        let (_, text) = said(&[(Side::Person, &long)]);
        assert_eq!(text, "字".repeat(SHOWN_LETTERS));

        let accents = "e\u{301}".repeat(200);
        let odd = format!("{accents}x");
        assert!(said(&[(Side::Person, &odd)]).1.starts_with('e'));
    }

    #[test]
    fn piece_by_piece_is_the_same_as_at_once() {
        let long = "One two three, four. ".repeat(60);
        let mut words = Words::default();
        for letter in long.chars() {
            words.add(Side::Fonso, letter.encode_utf8(&mut [0; 4]));
        }
        assert_eq!(words.said().unwrap().text, said(&[(Side::Fonso, &long)]).1);
        assert!(words.fonso.len() <= SHOWN_LETTERS + 1);
    }

    #[test]
    fn a_debug_text_has_no_word() {
        let mut words = Words::default();
        words.add(Side::Person, "secret");
        let text = format!("{words:?} {:?}", words.said());
        assert!(!text.contains("secret"), "{text}");
    }
}
