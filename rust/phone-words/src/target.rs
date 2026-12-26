//! What a link in a text leads to.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;

use phone_wire::paths;
use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};

use crate::signs::{is_control, is_invisible};

/// The longest path or address that counts, in bytes. A computer that can't take one would refuse the others beside it, too.
pub const ADDRESS: usize = 4_096;

/// Where a link leads, by its address alone. What its words say decides nothing.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    /// A page on the web. The address begins with `https://` or `http://`. It's what a long press shows, because the words
    /// of the link can name another one.
    Web(Arc<str>),
    /// A file on the computer of the chat.
    File {
        /// Its path as somebody has written it on the computer: `/…`, `C:\…` or `C:/…`. Never one on a server.
        path: Arc<str>,
        /// The line that the link points at, counted from one.
        line: Option<u64>,
    },
    /// Something that a Fonso has made and saved.
    Artifact(Arc<str>),
    /// A question to the person.
    Question(Arc<str>),
    /// Nothing that a phone can open: a relative path, another kind of address, or no address at all. It's plain text.
    Nothing,
}

/// A link in a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// Where it stands in the text, in bytes, from its first bracket to its last.
    pub at: Range<usize>,
    /// Where it leads.
    pub target: Target,
}

impl Target {
    /// Where this address leads. It's the address of a link as Markdown has it, without the angle brackets around it.
    ///
    /// ```
    /// use phone_words::Target;
    ///
    /// let line = Target::File { path: "/home/ada/a b.rs".into(), line: Some(12) };
    /// assert_eq!(Target::of("/home/ada/a%20b.rs:12"), line);
    /// assert_eq!(Target::of("javascript:alert(1)"), Target::Nothing);
    /// ```
    pub fn of(address: &str) -> Self {
        let address = address.trim();
        if address.is_empty() || address.len() > ADDRESS {
            return Self::Nothing;
        }
        if let Some(scheme) = scheme(address) {
            return web(address, scheme).map_or(Self::Nothing, Self::Web);
        }
        if is_id(address, "art_") {
            return Self::Artifact(address.into());
        }
        if is_id(address, "ask_") {
            return Self::Question(address.into());
        }
        file(address).unwrap_or(Self::Nothing)
    }
}

/// All links of a text in Markdown, in their order, also those that lead nowhere.
///
/// It reads the text as the shared chat language does, so what looks like a link inside of code is none. A picture
/// (`![…](…)`) counts as a link, and nothing is loaded for it by itself. An address without any marks around it is none.
///
/// ```
/// use phone_words::{Target, links};
///
/// let text = "See [example.com](https://example.org/plan) and `[no](/link)`.";
/// let [link] = &links(text)[..] else { panic!("one link") };
/// assert_eq!(&text[link.at.clone()], "[example.com](https://example.org/plan)");
/// assert_eq!(link.target, Target::Web("https://example.org/plan".into()));
/// ```
pub fn links(text: &str) -> Vec<Link> {
    let text = without_tags(text);
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut found = Vec::new();
    // A picture inside of a link belongs to the link.
    let mut inside = 0_usize;
    for (event, at) in Parser::new_ext(&text, options).into_offset_iter() {
        match event {
            Event::Start(
                Tag::Link {
                    link_type,
                    dest_url,
                    ..
                }
                | Tag::Image {
                    link_type,
                    dest_url,
                    ..
                },
            ) => {
                if inside == 0 {
                    let target = match link_type {
                        LinkType::Email => Target::Nothing,
                        _ => Target::of(&dest_url),
                    };
                    found.push(Link { at, target });
                }
                inside += 1;
            }
            Event::End(TagEnd::Link | TagEnd::Image) => inside -= 1,
            _ => {}
        }
    }
    found
}

/// The text with the display tags of the chat language taken for words, byte for byte as long as before.
///
/// To Markdown, a tag such as `<Card>` at the beginning of a line starts HTML, and every link up to the next empty line
/// would be lost with it. Only a tag that begins its line does that. Real HTML has small letters and stays what it is.
fn without_tags(text: &str) -> Cow<'_, str> {
    let mut masked: Option<String> = None;
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        // Behind marks of lists and quotes, too.
        let mark = line.find(|c: char| {
            !(c == ' ' || c == '\t' || c == '>' || c == '-' || c == '*' || c == '+')
        });
        if let Some(mark) = mark
            && is_tag(&line[mark..])
        {
            let at = start + mark;
            let masked = masked.get_or_insert_with(|| text.to_owned());
            masked.replace_range(at..=at, "x");
        }
        start += line.len();
    }
    masked.map_or(Cow::Borrowed(text), Cow::Owned)
}

fn is_tag(line: &str) -> bool {
    let Some(rest) = line.strip_prefix('<') else {
        return false;
    };
    let name = rest.strip_prefix('/').unwrap_or(rest);
    let end = name.find(|c: char| !(c.is_ascii_alphanumeric() || c == '.'));
    let after = end.map_or("", |end| &name[end..]);
    let has_an_end = if rest.len() == name.len() {
        after.is_empty() || after.starts_with([' ', '\t', '\n', '\r', '/', '>'])
    } else {
        after.trim_start().starts_with('>')
    };
    name.starts_with(|c: char| c.is_ascii_uppercase()) && has_an_end
}

/// The part before the colon, if the address begins as one with a kind does. A path never does: it begins with a slash or
/// with the letter of a drive, and no kind has only one letter.
fn scheme(address: &str) -> Option<&str> {
    let (scheme, _) = address.split_once(':')?;
    let mut signs = scheme.chars();
    let begins = signs.next().is_some_and(|c| c.is_ascii_alphabetic());
    let goes_on = signs.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    (begins && goes_on && scheme.len() > 1).then_some(scheme)
}

/// The address of a page on the web, with its kind in small letters, because Android finds no browser for `HTTPS://`.
///
/// One with signs that can't be seen is none: a long press shows the address, and it has to be the one that opens. A
/// backslash is a slash to a browser and to nobody else, so it hides where the name of the computer ends.
fn web(address: &str, scheme: &str) -> Option<Arc<str>> {
    let small = scheme.to_ascii_lowercase();
    if small != "http" && small != "https" {
        return None;
    }
    let rest = address[scheme.len()..].strip_prefix("://")?;
    let is_strange = |c: char| c.is_whitespace() || is_control(c) || is_invisible(c) || c == '\\';
    if rest.contains(is_strange) {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.rsplit('@').next()?;
    (!host.is_empty() && !host.starts_with(':')).then(|| format!("{small}://{rest}").into())
}

/// Whether this is an id with this beginning, and nothing else.
pub fn is_id(text: &str, beginning: &str) -> bool {
    (text.strip_prefix(beginning)).is_some_and(|id| {
        id.len() >= 8 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

fn file(address: &str) -> Option<Target> {
    let path = decoded(address)?;
    // An address of a file has a slash in front of the drive.
    let on_a_drive = path
        .strip_prefix('/')
        .filter(|rest| !rest.starts_with(['/', '\\']) && paths::is_absolute(rest));
    let path = on_a_drive.unwrap_or(&path);
    // Looked at after the decoding, because what is on a server can be hidden by it. Two slashes at the beginning are a page
    // on the web to a browser, and a server to Windows.
    if !paths::may_be_opened(path) || path.contains(is_control) {
        return None;
    }
    let (path, line) = at_line(path);
    if paths::is_root(path) {
        return None;
    }
    Some(Target::File {
        path: path.into(),
        line,
    })
}

/// `file.rs:12` names a line, and `file.rs:12:4` a column, too, which nobody needs here.
fn at_line(path: &str) -> (&str, Option<u64>) {
    let number = |path: &str| {
        let (before, digits) = path.rsplit_once(':')?;
        let is_one = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
        // The slash alone is no file.
        (is_one && before.len() > 1).then(|| (before.len(), digits.parse::<u64>().ok()))
    };
    let Some((end, last)) = number(path) else {
        return (path, None);
    };
    let (end, line) = number(&path[..end]).unwrap_or((end, last));
    (&path[..end], line.filter(|line| *line > 0))
}

/// The address with `%20` and its like as what they stand for. A percent sign that begins nothing stays one. `None` if
/// the bytes are no text.
fn decoded(address: &str) -> Option<String> {
    let bytes = address.as_bytes();
    let digit = |at: usize| bytes.get(at).and_then(|b| char::from(*b).to_digit(16));
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%'
            && let (Some(high), Some(low)) = (digit(at + 1), digit(at + 2))
        {
            out.push((high * 16 + low) as u8);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}
