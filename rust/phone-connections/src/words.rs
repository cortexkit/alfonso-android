//! Texts from outside, and how they're cleaned before a person reads them.

use std::{fmt::Write, sync::Arc};

/// Something that a computer, a service or a server wrote: the title of an action, an address, what a tool says about itself.
///
/// It's shown as it stands and never becomes a part of the app's own sentences unmarked. Line ends and characters that turn the
/// direction of the text around are spaces, because with them one action could read as another. A character that nobody can see
/// is written as its code, because with it one address could look like another.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TheirWords(pub(crate) Arc<str>);

impl TheirWords {
    /// Any words, for the tests of those who only carry them.
    #[doc(hidden)]
    pub fn for_tests(words: impl Into<Arc<str>>) -> Self {
        Self(words.into())
    }

    /// The words.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// `None` if there is nothing to read. A cut text says so with its last character.
    pub(crate) fn of(text: &str, most: usize) -> Option<Self> {
        let text = text.trim();
        let mut clean = String::with_capacity(text.len());
        for one in text.chars().take(most) {
            if is_unseen(one) {
                // Writing into a text can't fail.
                let _ = write!(clean, "\\u{{{:x}}}", u32::from(one));
            } else {
                clean.push(if misleads(one) { ' ' } else { one });
            }
        }
        if text.chars().nth(most).is_some() {
            clean.push('…');
        }
        (!clean.trim().is_empty()).then(|| Self(clean.into()))
    }
}

/// Characters that end a line or turn the direction of the text around.
fn misleads(one: char) -> bool {
    one.is_control()
        || matches!(
            one,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(one, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Characters without a width of their own. The joiners stay out, because writings and pictures need them.
fn is_unseen(one: char) -> bool {
    matches!(one, '\u{ad}' | '\u{200b}' | '\u{2060}'..='\u{2064}' | '\u{feff}' | '\u{e0000}'..='\u{e007f}')
}

/// A code of a computer that surely isn't a private text, so that it may go to a record.
pub(crate) fn code(code: &str) -> Option<Arc<str>> {
    let is_code = (1..=64).contains(&code.len())
        && (code.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    is_code.then(|| code.into())
}

/// Whether an account is only the id that the computer's vault has made for a sign-in whose account it doesn't know: the address
/// of the server, "-" and eight hexadecimal digits. It tells a person nothing.
pub(crate) fn is_only_an_id(account: &str) -> bool {
    let Some((server, digits)) = account.rsplit_once('-') else {
        return false;
    };
    let is_part = |part: &str| {
        !part.is_empty()
            && (part.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    digits.len() == 8
        && (digits.bytes()).all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        && server.contains('.')
        && server.split('.').all(is_part)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_of_somebody_else_can_not_look_like_another_one() {
        let read = |text| TheirWords::of(text, 20).map(|words| words.as_str().to_owned());
        assert_eq!(read(" Send mail\n"), Some("Send mail".into()));
        assert_eq!(read("a\u{202e}b\nc"), Some("a b c".into()));
        assert_eq!(
            read("bob\u{200b}@x.test"),
            Some("bob\\u{200b}@x.test".into())
        );
        assert_eq!(read("\u{202e} "), None);
        assert_eq!(read(&"x".repeat(21)), Some(format!("{}…", "x".repeat(20))));
    }

    #[test]
    fn the_id_of_a_server_is_no_account() {
        assert!(is_only_an_id("mcp.example.com-0123abcd"));
        for account in [
            "work",
            "team-a",
            "mila@example.com",
            "mcp.example.com",
            "mcp-0123abcd",
        ] {
            assert!(!is_only_an_id(account), "{account}");
        }
    }
}
