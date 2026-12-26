//! The Fonsos that a card shows. Each is drawn with its creature, so whoever shows the card has to fetch the pictures.

use std::collections::BTreeSet;

use phone_words::{Named, Style};

use crate::card::{Part, Piece, Shows};
use crate::opens::Opens;

/// The ids of all Fonsos that these parts show, each once.
pub fn fonsos_in<'a>(parts: impl IntoIterator<Item = &'a Part>) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    let mut names = |id: &str| {
        // A maker can write anything in the place of a Fonso.
        if id.starts_with("agent_") {
            all.insert(id.to_owned());
        }
    };
    for part in parts {
        if let Some(written) =
            crate::written::source_of(part).and_then(|source| source.written.as_ref())
        {
            let texts = written.blocks.iter().flat_map(|one| one.block.texts());
            for style in texts.flat_map(|text| &text.styles) {
                if let Style::Mention(Named::Fonso(id)) = &style.style {
                    names(id);
                }
            }
        }
        match &part.shows {
            Shows::Fonso { id } => names(id),
            Shows::Parties { from, to, .. } => {
                [from].into_iter().chain(to).for_each(|id| names(id))
            }
            Shows::Words(words) => pieces(&words.pieces, &mut names),
            Shows::Table(table) => {
                let cells = table.rows.iter().flatten();
                cells.for_each(|cell| pieces(cell, &mut names));
            }
            Shows::Opens { opens, .. } => opened(Some(opens), &mut names),
            Shows::Matches(matches) => {
                let groups = matches.groups.iter();
                groups.for_each(|group| opened(group.opens.as_ref(), &mut names));
            }
            Shows::Rows { rows, .. } => {
                let rows = rows.iter();
                rows.for_each(|row| opened(row.opens.as_ref(), &mut names));
            }
            _ => {}
        }
    }
    all
}

fn pieces(pieces: &[Piece], names: &mut impl FnMut(&str)) {
    for piece in pieces {
        match piece {
            Piece::Fonso { id } => names(id),
            Piece::Opens { opens, .. } => opened(Some(opens), names),
            _ => {}
        }
    }
}

/// What a tap leads to can be another Fonso, and then its creature stands there, too.
fn opened(opens: Option<&Opens>, names: &mut impl FnMut(&str)) {
    if let Some(Opens::Fonso(id)) = opens {
        names(id);
    }
}
