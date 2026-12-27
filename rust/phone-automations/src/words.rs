//! Texts: how they're cleaned before a person reads them, how they're compared, and where a found word stands in them.

use std::ops::Range;

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Characters that turn the direction of the text around. With them, one text could read as another one.
fn turns(one: char) -> bool {
    matches!(
        one,
        '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

fn ends_line(one: char) -> bool {
    matches!(one, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// A text for one line, with a space for each character that would mislead. `None` if there is nothing to read. A cut text
/// says so with its last character.
pub(crate) fn readable(text: &str, most: usize) -> Option<String> {
    clean(text, most, |one| {
        if one.is_control() || ends_line(one) || turns(one) {
            ' '
        } else {
            one
        }
    })
}

/// The same for a text of several lines, which stay.
pub(crate) fn prose(text: &str, most: usize) -> Option<String> {
    clean(text, most, |one| match one {
        '\n' | '\t' => one,
        _ if one.is_control() || turns(one) => ' ',
        _ => one,
    })
}

fn clean(text: &str, most: usize, change: impl Fn(char) -> char) -> Option<String> {
    let text = text.trim();
    let mut clean: String = text.chars().take(most).map(change).collect();
    if text.chars().nth(most).is_some() {
        clean.push('…');
    }
    (!clean.trim().is_empty()).then_some(clean)
}

/// Whether a word that this version doesn't know may be handed on as a code, for example into the app's record. Anything that
/// isn't made like a code could be a sentence with somebody's name in it.
pub(crate) fn is_code(code: &str) -> bool {
    (1..=64).contains(&code.len())
        && (code.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Whether a text among the parameters of a copy is something that somebody has written, and not a word of a choice, an id or
/// a moment. Japanese and Chinese have no spaces, so a letter outside ASCII says it as well.
pub(crate) fn is_written(text: &str) -> bool {
    let is_wide = |one: char| !one.is_ascii() && one.is_alphabetic();
    let text = text.trim();
    let may_be = text.contains(char::is_whitespace) || text.contains(is_wide);
    may_be && !is_time(text)
}

/// Whether it's a moment in one of the usual spellings, such as `2026-05-01 00:30:00 UTC`.
fn is_time(text: &str) -> bool {
    text.contains(|one: char| one.is_ascii_digit())
        && text
            .chars()
            .all(|one| one.is_ascii_digit() || " -:./+,TZUCGM".contains(one))
}

fn folded_char(one: char) -> impl Iterator<Item = char> {
    std::iter::once(one)
        .nfd()
        .filter(|part| !is_combining_mark(*part))
        .flat_map(char::to_lowercase)
}

/// How a text is compared in a search and in an order: without capitals and accents.
pub(crate) fn folded(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.chars().flat_map(folded_char).collect()
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Repetition {
    Same,
    Shortened,
    Different,
}

/// A reminder's shortened name is recognizable by the ellipsis and by ending at a word boundary in the note.
pub(crate) fn note_repetition(name: &str, note: &str) -> Repetition {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let note = note.split_whitespace().collect::<Vec<_>>().join(" ");
    if name == note {
        return Repetition::Same;
    }
    if let Some(prefix) = name
        .strip_suffix('…')
        .map(str::trim_end)
        .filter(|prefix| !prefix.is_empty())
        && let Some(rest) = note.strip_prefix(prefix)
        && rest
            .chars()
            .next()
            .is_none_or(|next| !next.is_alphanumeric() && !is_combining_mark(next) && next != '_')
    {
        return Repetition::Shortened;
    }
    Repetition::Different
}

#[test]
fn note_repetition_matches_whole_words() {
    use Repetition::*;
    assert_eq!(
        note_repetition("İpek'i öğlen ara", "İpek'i\n öğlen\tara"),
        Same
    );
    assert_eq!(
        note_repetition("İpek'i öğlen…", "İpek'i \n öğlen ara"),
        Shortened
    );
    assert_eq!(note_repetition("İpek'i öğlen", "Ipek'i öğlen"), Different);
    assert_eq!(note_repetition("Call", "Calling Mum"), Different);
    assert_eq!(note_repetition("Call…", "Calling Mum"), Different);
    assert_eq!(note_repetition("Call…", "Call Mum"), Shortened);
}

/// Where these folded words stand in the text, in the units of UTF-16, in order and without overlaps: the screen counts a
/// text like that. No word may be empty.
pub(crate) fn places(text: &str, words: &[&str]) -> Vec<Range<u32>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    let mut find = |folded: &str| {
        for word in words {
            let hits = folded.match_indices(word);
            found.extend(hits.map(|(at, hit)| at..at + hit.len()));
        }
    };
    let number = |at: usize| u32::try_from(at).unwrap_or(u32::MAX);
    let ranges: Vec<Range<u32>> = if text.is_ascii() {
        find(&text.to_ascii_lowercase());
        (found.into_iter())
            .map(|one| number(one.start)..number(one.end))
            .collect()
    } else {
        // A folded text can be longer or shorter, so each of its bytes remembers the letter that it comes from.
        let mut plain = String::new();
        let mut from: Vec<Range<u32>> = Vec::new();
        let mut at = 0;
        for one in text.chars() {
            let next = at + u32::try_from(one.len_utf16()).unwrap_or(1);
            let before = plain.len();
            plain.extend(folded_char(one));
            if plain.len() == before
                && let Some(last) = from.last_mut()
            {
                // An accent of its own belongs to the letter before it.
                last.end = next;
            }
            from.resize(plain.len(), at..next);
            at = next;
        }
        find(&plain);
        (found.into_iter())
            .map(|one| from[one.start].start..from[one.end - 1].end)
            .collect()
    };
    joined(ranges)
}

fn joined(mut ranges: Vec<Range<u32>>) -> Vec<Range<u32>> {
    ranges.sort_by_key(|one| (one.start, one.end));
    let mut all: Vec<Range<u32>> = Vec::with_capacity(ranges.len());
    for one in ranges {
        match all.last_mut() {
            Some(last) if one.start <= last.end => last.end = last.end.max(one.end),
            _ => all.push(one),
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str, words: &[&str]) -> Vec<(u32, u32)> {
        let places = places(text, words).into_iter();
        places.map(|one| (one.start, one.end)).collect()
    }

    #[test]
    fn a_found_word_is_marked_where_the_screen_counts_it() {
        assert_eq!(
            found("Remind the reminder", &["remind"]),
            [(0, 6), (11, 17)]
        );
        assert_eq!(found("Zoë and ZOE", &["zoe"]), [(0, 3), (8, 11)]);
        // The accent is a character of its own here.
        assert_eq!(found("Zoe\u{308}!", &["zoe"]), [(0, 4)]);
        // A picture takes two units.
        assert_eq!(found("🚀 ship", &["ship"]), [(3, 7)]);
        assert_eq!(found("abcd", &["bc", "abc"]), [(0, 3)]);
        assert_eq!(found("İstanbul", &["istanbul"]), [(0, 8)]);
    }

    #[test]
    fn what_somebody_has_written_is_told_from_ids_words_and_times() {
        for text in [
            "Call the printer",
            "印刷所に電話する",
            "Überweisung",
            "at 9",
        ] {
            assert!(is_written(text), "{text}");
        }
        for text in [
            "",
            "short",
            "agent_0123456789abcdef",
            "2026-05-01T00:30:00Z",
            "2026-05-01 00:30:00 UTC",
            "10:30 11:30",
        ] {
            assert!(!is_written(text), "{text}");
        }
    }
}
