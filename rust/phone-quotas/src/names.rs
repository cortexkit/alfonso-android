//! Names of providers, plans and accounts. They're names and not sentences, so they're the same in every language.

use std::sync::Arc;

/// "claude-console" is "Claude Console". Usage Limits' own program names the providers the same way.
pub(crate) fn of_provider(id: &str) -> String {
    let words = id.split('-').filter(|word| !word.is_empty());
    words.map(of_plan).collect::<Vec<_>>().join(" ")
}

/// "pro" is "Pro".
pub(crate) fn of_plan(plan: &str) -> String {
    let mut letters = plan.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters.clone()).collect()
}

/// What the person knows an account by: its address, else its organisation, else its id. One of the ids that nobody can read is cut to
/// its first eight characters.
pub(crate) fn of_account(
    email: Option<&str>,
    organisation: Option<&str>,
    id: Option<&str>,
) -> Option<String> {
    let known = [email, organisation].into_iter().flatten().find_map(text);
    known.map(ToOwned::to_owned).or_else(|| {
        let id = text(id?)?;
        Some(if is_a_uuid(id) { &id[..8] } else { id }.to_owned())
    })
}

/// The text without the space around it, if there is one.
pub(crate) fn text(text: &str) -> Option<&str> {
    Some(text.trim()).filter(|text| !text.is_empty())
}

/// At most so many characters of a text. A cut one says so with its last character.
pub(crate) fn cut(text: &str, most: usize) -> Arc<str> {
    match text.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &text[..end]).into(),
        None => text.into(),
    }
}

fn is_a_uuid(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(at, byte)| match at {
            8 | 13 | 18 | 23 => byte == b'-',
            _ => byte.is_ascii_hexdigit(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_read_as_a_person_knows_them() {
        assert_eq!(of_provider("kimi-for-coding"), "Kimi For Coding");
        assert_eq!(of_provider("claude"), "Claude");
        assert_eq!(of_plan("élan"), "Élan");
        let id = Some("819c167d-1ebc-4f00-9a00-7197a98a207e");
        assert_eq!(
            of_account(Some(" a@b.c "), Some("Org"), id),
            Some("a@b.c".into())
        );
        assert_eq!(of_account(Some(" "), Some("Org"), id), Some("Org".into()));
        assert_eq!(of_account(None, None, id), Some("819c167d".into()));
        assert_eq!(
            of_account(None, None, Some("user_01M0")),
            Some("user_01M0".into())
        );
        assert_eq!(of_account(None, None, Some("")), None);
    }
}
