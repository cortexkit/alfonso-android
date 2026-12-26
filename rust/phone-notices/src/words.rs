//! How texts from outside are cleaned before a person reads them.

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

/// A text for one line, with a space for each character that would mislead. `None` if there is nothing to read. A cut text says so with
/// its last character.
pub(crate) fn line(text: &str, most: usize) -> Option<String> {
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
    clean(&text.replace("\r\n", "\n"), most, |one| match one {
        '\t' => one,
        _ if ends_line(one) => '\n',
        _ if one.is_control() || turns(one) => ' ',
        _ => one,
    })
}

/// The beginning of a text of several lines as one paragraph. Its line breaks become blanks, and several of them only one.
pub(crate) fn paragraph(text: &str, most: usize) -> Option<String> {
    let mut whole = String::new();
    for part in text.split(ends_line).map(str::trim) {
        if part.is_empty() {
            continue;
        }
        if !whole.is_empty() {
            whole.push(' ');
        }
        whole.push_str(part);
        // No character has more than four bytes, so this is enough, and the rest of a long text isn't copied.
        if whole.len() > 4 * most {
            break;
        }
    }
    line(&whole, most)
}

fn clean(text: &str, most: usize, change: impl Fn(char) -> char) -> Option<String> {
    let text = text.trim();
    let clean: String = text.chars().take(most).map(change).collect();
    let clean = clean.trim();
    if clean.is_empty() {
        return None;
    }
    let is_cut = text.chars().nth(most).is_some();
    Some(if is_cut {
        format!("{clean}…")
    } else {
        clean.to_owned()
    })
}
