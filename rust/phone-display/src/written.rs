//! The finished Markdown of the sources that the page actually shows.

use std::collections::HashMap;
use std::sync::Arc;

use phone_words::{Alone, Around, Block, Named, Numbered, Tags, Written, whole_reply};

use crate::card::{PageCard, Part, Shows, Source, SourceKind};

/// What a name or project reference means in the chat at the time the page is made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WordContext {
    /// The chat's resolved names, in lower case. A name without a resolution is only text.
    pub names: Arc<HashMap<String, Option<String>>>,
    /// The chat's repository: host, owner and name.
    pub repository: Option<(String, String, String)>,
}

impl Around for WordContext {
    fn who(&self, name: &str) -> Option<Named> {
        self.names
            .get(&name.to_lowercase())?
            .clone()
            .map(Named::Fonso)
    }

    fn repository(&self) -> Option<(&str, &str, &str)> {
        let (host, owner, name) = self.repository.as_ref()?;
        Some((host, owner, name))
    }

    fn links_ids(&self) -> bool {
        false
    }
}

/// Finishes Markdown after the page applies its text limits. `before` is a page under the same context; a source with
/// unchanged text and kind can keep its finished words.
pub(crate) fn finish(parts: &mut [Part], context: Option<&WordContext>, before: Option<&PageCard>) {
    let around = context.map_or(&Alone as &dyn Around, |context| context);
    let previous = before
        .into_iter()
        .flat_map(|card| &card.parts)
        .filter_map(source_of);
    for part in parts {
        let one = match &mut part.shows {
            Shows::Source(one) => one,
            Shows::Text(text) => &mut text.source,
            _ => continue,
        };
        if !matches!(one.kind, SourceKind::Markdown | SourceKind::Inline) {
            continue;
        }
        if let Some(old) = previous
            .clone()
            .find(|old| old.kind == one.kind && old.text == one.text)
        {
            one.written.clone_from(&old.written);
            continue;
        }
        // A tool can show arbitrary text. As in a question, tags such as <Badge> remain text, not controls.
        // The text is already bounded by the tool page. There's no separate place to open the rest of a block.
        let blocks = whole_reply(&one.text, Tags::None, around);
        let is_inline = matches!(&blocks[..], [Block::Paragraph(_)]);
        if one.kind == SourceKind::Markdown || is_inline {
            let blocks = (1..)
                .zip(blocks)
                .map(|(number, block)| Numbered { number, block })
                .collect();
            let written = Written { blocks, of: None };
            one.written = Some(Arc::new(written));
        }
    }
}

pub(crate) fn source_of(part: &Part) -> Option<&Source> {
    match &part.shows {
        Shows::Source(source) => Some(source),
        Shows::Text(text) => Some(&text.source),
        _ => None,
    }
}
