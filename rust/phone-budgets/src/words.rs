//! Texts: how they're cleaned before a person reads them, and how they're put in order.

use std::sync::Arc;

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::limits;

/// Characters that end a line or turn the direction of the text around.
fn misleads(one: char) -> bool {
    one.is_control()
        || matches!(
            one,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
        )
        || matches!(one, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A name for the person, with a space for each character that would mislead them. `None` if there is nothing to read.
pub(crate) fn readable(text: &str) -> Option<Arc<str>> {
    let mut all = text.trim().chars();
    let mut clean: String = (all.by_ref().take(limits::NAME))
        .map(|one| if misleads(one) { ' ' } else { one })
        .collect();
    if all.next().is_some() {
        clean.push('…');
    }
    (!clean.trim().is_empty()).then(|| clean.into())
}

/// A name that says something. The id in its place says nothing to anybody, and some lists send it when they have no name.
pub(crate) fn name(text: &str, id: &str) -> Option<Arc<str>> {
    readable(text).filter(|_| text.trim() != id)
}

/// How a name is compared in an order: without capitals and accents.
pub(crate) fn folded(text: &str) -> String {
    text.nfd()
        .filter(|one| !is_combining_mark(*one))
        .flat_map(char::to_lowercase)
        .collect()
}
