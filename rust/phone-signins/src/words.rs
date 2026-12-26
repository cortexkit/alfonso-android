//! Texts: how they're cleaned before a person reads them, and how they're compared.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Characters that end a line or turn the direction of the text around. With them, a sign-in could read as another one.
fn misleads(one: char) -> bool {
    one.is_control()
        || matches!(
            one,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(one, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A text for the person, with a space for each character that would mislead them. `None` if there is nothing to read. A
/// cut text says so with its last character.
pub(crate) fn readable(text: &str, most: usize) -> Option<String> {
    let mut clean: String = text
        .trim()
        .chars()
        .take(most)
        .map(|one| if misleads(one) { ' ' } else { one })
        .collect();
    if text.trim().chars().nth(most).is_some() {
        clean.push('…');
    }
    (!clean.trim().is_empty()).then_some(clean)
}

/// How a text is compared in a search: without capitals and accents.
pub(crate) fn folded(text: &str) -> String {
    if text.is_ascii() {
        return text.to_ascii_lowercase();
    }
    text.nfd()
        .filter(|one| !is_combining_mark(*one))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether it's the id by which the vaults call a computer: `fed-computer:` and 32 digits.
pub(crate) fn is_member(id: &str) -> bool {
    let digits = id.strip_prefix("fed-computer:").unwrap_or_default();
    let is_digit = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    digits.len() == 32 && digits.bytes().all(is_digit)
}

/// Whether it's a page that may be opened. A name before an `@` could make another address look like the provider's.
pub(crate) fn is_page(link: &str) -> bool {
    let Some(rest) = link.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let is_plain = |one: char| !one.is_whitespace() && !misleads(one) && one != '\\';
    !host.is_empty() && !host.contains('@') && link.chars().all(is_plain)
}

/// Only something that surely isn't a private text may go to a record.
pub(crate) fn is_code(code: &str) -> bool {
    (1..=64).contains(&code.len())
        && (code.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
