//! The list above the field: when it's open, and in which order it stands.

use crate::page::ListRow;
use crate::wire::Command;

/// The commands for what stands in the field. Only a `/` as the first sign opens the list, and only as long as the text is one line.
/// Everything else is a text, also one that begins with `/` and fits no command.
///
/// A match in a title comes before one in what a command does. Within a title, the beginning of a word comes before its middle. In a
/// longer text the middle of a word would match nearly everything, so it doesn't count there.
pub(crate) fn matching(text: &str, commands: &[Command]) -> Vec<ListRow> {
    let Some(wanted) = wanted(text) else {
        return Vec::new();
    };
    let rank = |command: &Command| {
        let title = command.title.to_lowercase();
        if begins_a_word(&title, &wanted) {
            Some(0)
        } else if title.contains(&wanted) {
            Some(1)
        } else {
            begins_a_word(&command.summary.to_lowercase(), &wanted).then_some(2)
        }
    };
    let ranked = commands
        .iter()
        .filter_map(|command| Some((rank(command)?, command)));
    let mut ranked: Vec<_> = ranked.collect();
    // The services have an order of their own, and it stays within a rank.
    ranked.sort_by_key(|(rank, _)| *rank);
    let row = |(_, command): (u8, &Command)| ListRow {
        key: command.key.clone(),
        title: command.title.clone(),
        summary: command.summary.clone(),
    };
    ranked.into_iter().map(row).collect()
}

/// What is looked for, in small letters. `None` if the text asks for no command.
pub(crate) fn wanted(text: &str) -> Option<String> {
    let rest = text.strip_prefix('/')?;
    (!rest.contains('\n')).then(|| rest.trim().to_lowercase())
}

fn begins_a_word(text: &str, wanted: &str) -> bool {
    let mut places = text.match_indices(wanted);
    places.any(|(place, _)| !text[..place].ends_with(char::is_alphanumeric))
}
