//! Whether a tag of a reply is allowed, and what it says. Chat Views' library decides that from the tag's own source, as in the other
//! apps.

use std::collections::HashMap;
use std::ops::Range;

use cortexkit_rich_ui_syntax::{Expression, Kind, Mode, Node};
use occipital_lang::{
    Catalog, Decimal, LayoutContext, MarkdownKind, Network, Placement, Profile, ReplySession,
    SharedAccount, TreeNode, TreeValue, VersionDescriptor,
};

use crate::block::{Tone, Undrawn};
use crate::limits::{ABOUT, BADGE, TITLE};
use crate::signs::is_control;

/// How the tags in a text are to be read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tags {
    /// The text knows of none, so what looks like one is text.
    #[default]
    None,
    /// They are written by the rules that this app has.
    Ours,
    /// They are written by other rules of the same language. Only their words are shown.
    Others,
}

impl Tags {
    /// What the stamp of a reply says: the language of its tags, and the checksum of the catalog that they follow.
    pub fn of(language: &str, catalog: &str) -> Self {
        let ours = VersionDescriptor::current();
        if language != ours.execution_dialect {
            Self::None
        } else if catalog == ours.catalog.digest
            || ours.catalog.aliases.iter().any(|its| its == catalog)
        {
            Self::Ours
        } else {
            Self::Others
        }
    }
}

/// The tag that can have blocks inside. Every other one is there as a whole or not at all.
pub(crate) const CARD: &str = "Callout";

/// What a tag says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Tag {
    Badge {
        words: String,
        tone: Tone,
    },
    Styled(Tone, String),
    Source,
    Callout {
        tone: Tone,
        title: Option<String>,
        /// Its words, if they are one of its properties. Otherwise they stand inside of it.
        about: Option<String>,
    },
    LinkCard {
        address: String,
        title: String,
        about: Option<String>,
    },
    NotDrawn(Undrawn, Option<String>),
    /// It isn't allowed. What a card has to say in its properties is kept, because the card's words stay when only its look goes.
    Wrong(Vec<String>),
}

/// The tags of a text that were looked at, by their places. The same one is needed again as long as the words behind it are new.
#[derive(Debug, Default)]
pub(crate) struct Checked(HashMap<Range<usize>, Tag>);

impl Checked {
    /// The tag that stands in `source` at `at`, from its first sign to its last.
    pub fn tag(&mut self, source: &str, at: &Range<usize>) -> Tag {
        let whole = || source.get(at.clone()).unwrap_or_default();
        self.0
            .entry(at.clone())
            .or_insert_with(|| check(whole()))
            .clone()
    }

    /// The card that begins at `begins` and has no end yet, by its first tag.
    pub fn open_card(&mut self, source: &str, begins: usize) -> Tag {
        let rest = source.get(begins..).unwrap_or_default();
        let first = opening(rest);
        // The words inside don't matter for it, but a card without any wouldn't be allowed.
        self.0
            .entry(begins..begins + first)
            .or_insert_with(|| check(&format!("{}\n.\n</{CARD}>", &rest[..first])))
            .clone()
    }

    /// The tags stand somewhere else now.
    pub fn forget(&mut self) {
        self.0.clear();
    }
}

/// How long the first tag of this text is. A bracket in one of its texts doesn't end it.
fn opening(text: &str) -> usize {
    let mut quoted = false;
    let mut braces = 0_u32;
    let mut signs = text.char_indices();
    while let Some((at, sign)) = signs.next() {
        match sign {
            '\\' if quoted => {
                signs.next();
            }
            '"' => quoted = !quoted,
            _ if quoted => {}
            '{' => braces += 1,
            '}' => braces = braces.saturating_sub(1),
            '>' if braces == 0 => return at + 1,
            _ => {}
        }
    }
    text.len()
}

fn check(source: &str) -> Tag {
    read(source).unwrap_or_else(|| Tag::Wrong(said_by(source)))
}

/// Each piece gets a session of its own. Nothing of the reply around it matters: the phone draws nothing for which it would need the
/// records of what tools have said.
fn read(source: &str) -> Option<Tag> {
    let layout = LayoutContext {
        // Nothing is measured, so any width will do.
        width: Decimal::from_integer(640).ok()?,
        content_size_category: "large".into(),
        network: Network::Unknown,
        placement: Placement::Row,
    };
    let mut session = ReplySession::new(
        Profile::Reply,
        VersionDescriptor::current().execution_dialect,
        Catalog::v1(),
        layout,
        SharedAccount::chat(),
        SharedAccount::app(),
    )
    .ok()?;
    let read = session
        .finish(source.as_bytes(), Default::default(), Vec::new())
        .ok()?;
    let (name, props, children) = only_component(&read.tree.blocks)?;
    let text = |name: &str| {
        let its = props.iter().find(|(key, _)| key.as_str() == name);
        match &its?.1 {
            TreeValue::String(text) => Some(text.as_str().to_owned()),
            _ => None,
        }
    };
    let short = |name: &str, most: usize| {
        text(name)
            .map(|text| shortened(&text, most))
            .filter(|text| !text.is_empty())
    };
    let tone = |usual: Tone| text("tone").map_or(Some(usual), |tone| tone_of(&tone));
    Some(match name {
        "Badge" => Tag::Badge {
            words: shortened(&text("text").unwrap_or_else(|| words(children)), BADGE),
            tone: tone(Tone::Neutral)?,
        },
        "Styled" => Tag::Styled(tone(Tone::Muted)?, words(children)),
        "Citation" => Tag::Source,
        CARD => Tag::Callout {
            tone: tone(Tone::Info)?,
            title: short("title", TITLE),
            about: text("description"),
        },
        "LinkCard" => Tag::LinkCard {
            address: text("href")?,
            title: short("title", TITLE)?,
            about: short("description", ABOUT),
        },
        "Image" => {
            let words = short("caption", ABOUT).or_else(|| short("alt", ABOUT));
            Tag::NotDrawn(Undrawn::Picture, words)
        }
        "ImageGroup" => Tag::NotDrawn(Undrawn::Pictures, short("caption", ABOUT)),
        "Map" => Tag::NotDrawn(Undrawn::Map, short("caption", ABOUT)),
        "Chart" => Tag::NotDrawn(Undrawn::Chart, None),
        _ => return None,
    })
}

type Component<'a> = (
    &'a str,
    &'a [(occipital_lang::DisplayText, TreeValue)],
    &'a [TreeNode],
);

/// The one tag of a text that has nothing else. A tag that the library doesn't allow is text to it.
fn only_component(nodes: &[TreeNode]) -> Option<Component<'_>> {
    match nodes {
        [
            TreeNode::Component {
                name,
                props,
                children,
                ..
            },
        ] => Some((name.as_str(), props, children)),
        [
            TreeNode::Markdown {
                kind: MarkdownKind::Paragraph,
                children,
            },
        ] => only_component(children),
        _ => None,
    }
}

fn words(nodes: &[TreeNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            TreeNode::Text(text) => out.push_str(text.as_str()),
            TreeNode::Markdown { kind, children } => match kind {
                MarkdownKind::Code(text) => out.push_str(text.as_str()),
                MarkdownKind::SoftBreak | MarkdownKind::HardBreak => out.push(' '),
                _ => out.push_str(&words(children)),
            },
            TreeNode::Component { children, .. } => out.push_str(&words(children)),
            _ => {}
        }
    }
    out
}

fn tone_of(name: &str) -> Option<Tone> {
    Some(match name {
        "neutral" => Tone::Neutral,
        "info" => Tone::Info,
        "success" => Tone::Success,
        "warning" => Tone::Warning,
        "danger" => Tone::Danger,
        "muted" => Tone::Muted,
        _ => return None,
    })
}

fn shortened(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((at, _)) => format!("{}\u{2026}", text[..at].trim_end()),
        None => text.to_owned(),
    }
}

/// What a card that isn't allowed says in its properties: its title, and its words.
fn said_by(source: &str) -> Vec<String> {
    fn tag(nodes: &[Node]) -> Option<&Node> {
        nodes.iter().find_map(|node| match &node.kind {
            Kind::Tag { .. } => Some(node),
            _ => tag(&node.children),
        })
    }
    let read = cortexkit_rich_ui_syntax::parse(source, Mode::Reply);
    let Some(Kind::Tag { name, props, .. }) = tag(&read.nodes).map(|node| &node.kind) else {
        return Vec::new();
    };
    if name != CARD {
        return Vec::new();
    }
    let said = ["title", "description"].into_iter().filter_map(|name| {
        let prop = props.iter().find(|prop| prop.name == name)?;
        match &prop.value.kind {
            Kind::Expression(Expression::String(text)) => Some(clean(text)),
            _ => None,
        }
    });
    said.filter(|words| !words.trim().is_empty()).collect()
}

/// Without signs that do something instead of being written.
pub(crate) fn clean(text: &str) -> String {
    let signs = text.chars().map(|sign| match sign {
        '\n' | '\t' => sign,
        sign if is_control(sign) => '\u{fffd}',
        sign => sign,
    });
    signs.collect()
}
