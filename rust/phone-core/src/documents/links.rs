//! What the links in rows have in common, whether the rows are those of a chat or of a room.
//!
//! The documents are asked about a row with all of its links, and they answer in the same order. The screen looks up each answer by the
//! whole target rather than by its position, because two links to one artifact can say different things.

use std::ops::Range;

use phone_documents::{Link, Opens, Target};

/// `known` and those of `targets` that somebody has to ask about, each once.
pub(crate) fn to_ask<'a>(
    targets: impl IntoIterator<Item = &'a Target>,
    known: &[Link],
) -> Vec<Link> {
    let mut found = known.to_vec();
    for target in targets {
        let is_asked_about = matches!(
            target,
            Target::File { .. } | Target::Artifact { .. } | Target::Question(_)
        );
        if is_asked_about && found.iter().all(|link| link.target != *target) {
            found.push(Link {
                at: 0..0,
                target: target.clone(),
            });
        }
    }
    found
}

/// What each link of a row opens. `said` is what the documents have said about all that were `asked`.
pub(crate) fn opened(
    asked: &[Link],
    said: Vec<(Range<usize>, Opens)>,
) -> impl Iterator<Item = (Target, Opens)> {
    let said = said.into_iter().map(|(_, opens)| opens);
    asked.iter().map(|link| link.target.clone()).zip(said)
}
