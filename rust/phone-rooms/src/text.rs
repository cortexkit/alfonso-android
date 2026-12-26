//! Texts from others. Each has a limit, and names stand on one line and hide nothing.

use std::{fmt, sync::Arc};

/// The most characters of a name, a title or a label.
const NAME: usize = 80;

/// The most characters of a post's beginning, above another one that answers it.
const BEGINNING: usize = 90;

/// The most bytes of a post, of an answer and of any other longer text. The computers take no longer post than a quarter of
/// it, so whoever sends more isn't one of them.
pub(crate) const LONG: usize = 64 * 1024;

/// The words of a post, as its author wrote them.
///
/// When the author has put its own name in front ("WREN → JUNIPER: ..."), the name isn't among them, because it stands above
/// the post. The text is shared, so a copy costs nothing worth counting.
#[derive(Clone)]
pub struct Words {
    all: Arc<str>,
    from: usize,
}

impl Words {
    /// Any words, for the tests of those who only carry them.
    #[doc(hidden)]
    pub fn for_tests(all: impl Into<Arc<str>>) -> Self {
        Self {
            all: all.into(),
            from: 0,
        }
    }

    /// The words.
    pub fn as_str(&self) -> &str {
        &self.all[self.from..]
    }

    /// `all` without the name of its author in front of it, if it begins with one of `names`.
    pub(crate) fn without_name<'a>(
        all: &Arc<str>,
        names: impl IntoIterator<Item = &'a Arc<str>>,
    ) -> Self {
        let from = (names.into_iter())
            .filter_map(|name| {
                let rest = all.strip_prefix(&**name)?;
                let rest = [" → ", " -> "]
                    .iter()
                    .find_map(|sign| rest.strip_prefix(sign))?;
                Some(all.len() - rest.len())
            })
            .next();
        Self {
            all: all.clone(),
            from: from.unwrap_or(0),
        }
    }

    /// The first line with words, without the signs of its formatting, and not longer than one line of a small quote.
    pub(crate) fn beginning(&self) -> Arc<str> {
        let lines = self.as_str().lines().map(str::trim);
        let line = lines
            .filter(|line| !line.is_empty() && !line.starts_with("```"))
            .map(|line| {
                let plain = phone_words::one_line(line, phone_words::Tags::None, &[]).text;
                one_line(plain.trim_start_matches(['#', '>', '-', '*', ' ']))
            })
            .find(|line| !line.is_empty());
        shortened(&line.unwrap_or_default(), BEGINNING).into()
    }
}

impl PartialEq for Words {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Words {}

impl fmt::Debug for Words {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), to)
    }
}

/// A name, title or label from outside, or nothing if nothing of it can be seen.
pub(crate) fn name(text: &str) -> Option<Arc<str>> {
    let line = shortened(&one_line(text), NAME);
    (!line.is_empty()).then(|| line.into())
}

/// A longer text as it came, and whether its end had to be left out.
pub(crate) fn long(text: String) -> (Arc<str>, bool) {
    if text.len() <= LONG {
        return (text.into(), false);
    }
    let end = (0..=LONG).rev().find(|at| text.is_char_boundary(*at));
    (text[..end.unwrap_or(0)].into(), true)
}

/// Breaks become spaces, so that two words don't become one. What only does something, or turns the direction of
/// writing, goes: with it, a name could look like another one.
fn one_line(text: &str) -> String {
    let kept: String = (text.chars())
        .map(|sign| if sign.is_whitespace() { ' ' } else { sign })
        .filter(|sign| !does_something(*sign))
        .collect();
    kept.split(' ')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn does_something(sign: char) -> bool {
    sign.is_control()
        || matches!(sign, '\u{200B}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

/// At most `limit` characters, the last of which says that there was more.
fn shortened(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let kept: String = text.chars().take(limit - 1).collect();
    // The sign that joins two pictures into one would join the last one with nothing.
    format!("{}…", kept.trim_end_matches([' ', '\u{200D}']))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str, names: &[&str]) -> Words {
        let names: Vec<Arc<str>> = names.iter().map(|name| (*name).into()).collect();
        Words::without_name(&text.into(), &names)
    }

    #[test]
    fn only_the_authors_own_name_is_left_out() {
        assert_eq!(
            words("WREN → JUNIPER: Done.", &["WREN"]).as_str(),
            "JUNIPER: Done."
        );
        assert_eq!(words("WREN -> Done.", &["Bo", "WREN"]).as_str(), "Done.");
        for text in [
            "WREN → Done.",
            "Wren → Done.",
            "WRENS → Done.",
            "WREN: Done.",
        ] {
            assert_eq!(words(text, &["JUNIPER"]).as_str(), text);
        }
        assert_eq!(words("WRENS → Done.", &["WREN"]).as_str(), "WRENS → Done.");
    }

    #[test]
    fn a_beginning_is_one_plain_line_of_ninety_characters() {
        let beginning = |text: &str| words(text, &["A"]).beginning().to_string();
        assert_eq!(
            beginning("A → \n```rust\n## **Done**, with `care`\nMore"),
            "Done, with care"
        );
        assert_eq!(beginning("> - quoted"), "quoted");
        assert_eq!(beginning("```\n**\n"), "");
        assert_eq!(beginning(&"é".repeat(90)), "é".repeat(90));
        assert_eq!(beginning(&"é".repeat(91)), format!("{}…", "é".repeat(89)));
    }

    #[test]
    fn a_name_is_one_line_and_hides_nothing() {
        assert_eq!(
            name(" Bo\n\u{202E}the\t\tBuilder\u{0} ").as_deref(),
            Some("Bo the Builder")
        );
        assert_eq!(name("\u{200B} \n"), None);
        assert_eq!(
            name(&"n".repeat(500)).expect("a name").chars().count(),
            NAME
        );
    }

    #[test]
    fn a_long_text_is_cut_between_two_characters() {
        assert!(!long("a".repeat(LONG)).1);
        let (text, is_cut) = long(format!("a{}", "é".repeat(LONG)));
        assert!(is_cut);
        assert_eq!(text.len(), LONG - 1);
    }
}
