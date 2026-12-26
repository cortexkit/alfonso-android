//! What kind of thing a document is.

use phone_wire::paths::last_part;
use serde::{Deserialize, Serialize};

use crate::limits::{
    HEAD, HEAD_LINES, LARGEST, MARKDOWN, NO_ZERO, PDF_MARK, PICTURE, PIXELS, SHOWN,
};
use crate::measure::{self, Jpeg};
use crate::package::Packed;

/// What a document is, and so how it's shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A picture that the app shows.
    Picture {
        /// How it's stored.
        format: Format,
        /// Its width in pixels as it's stored. A photo can say that it has to be turned; that isn't in here.
        width: u32,
        /// Its height in pixels as it's stored.
        height: u32,
    },
    /// Markdown, to be drawn like a Fonso's words. It's small enough to be held whole.
    Markdown,
    /// Code or other text, for [`Lines`](crate::Lines).
    Text,
    /// A change: lines with + and −, for [`Lines`](crate::Lines).
    Change,
    /// A PDF, for the app's own page for it.
    Pdf,
    /// A video, for the app's own player.
    Video,
    /// It installs an app. **It's never offered to be opened,** only to be shared.
    AppPackage,
    /// Something that the app doesn't show itself. Another app may.
    Other(Sign),
}

/// How a picture is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// GIF, which can move.
    Gif,
    /// WebP, which can move, too.
    WebP,
}

/// Which sign stands for a document that the app doesn't show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// A picture of another kind, one that is too large to be drawn, or one whose size its first bytes don't say.
    Picture,
    /// A video that the player doesn't know, or that calls itself something else.
    Video,
    /// Music or a voice.
    Sound,
    /// A PDF that calls itself something else.
    Pdf,
    /// Something of the web that the app doesn't show as a page, for example one in an archive of its own.
    Page,
    /// Something of an office program.
    Office,
    /// An archive.
    Archive,
    /// Text that is too large to be shown.
    Text,
    /// Nobody knows.
    Unknown,
}

/// What the bytes themselves are, by the marks at their beginning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Bytes {
    Shown(Format, Option<(u32, u32)>),
    Heic,
    Avif,
    Bmp,
    Tiff,
    Icon,
    Mp4,
    QuickTime,
    WebM,
    Avi,
    Mp3,
    M4a,
    Wav,
    Ogg,
    Flac,
    Pdf,
    Rtf,
    OldOffice,
    Zip,
    Package,
    /// No mark that is known here.
    Plain,
}

/// Everything that the bytes of a document say about it. Its name comes on top, see [`kind`](Self::kind).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facts {
    pub(crate) bytes: Bytes,
    /// All of it is text.
    text: bool,
    /// Its first lines look like a change.
    change: bool,
    /// Its first signs are those of a page of the web.
    page: bool,
    /// The mark of a PDF stands near its beginning.
    pdf: bool,
    /// Nothing more can turn out: all bytes were seen, and an archive has its end.
    settled: bool,
    pub(crate) size: u64,
}

impl Facts {
    /// What these bytes say, if they are the whole document.
    pub fn of(bytes: &[u8]) -> Self {
        let mut looker = Looker::default();
        looker.take(bytes);
        looker.facts(bytes.len() as u64)
    }

    /// What it is.
    ///
    /// The bytes decide wherever they can. The name decides between kinds of text, and so does `mime`, the type that
    /// whoever has made it gave it. `at_a_line` says that the link points at a line: then a person wants to see the text
    /// itself, and neither what Markdown nor what a page of the web makes of it.
    ///
    /// ```
    /// use phone_documents::{Facts, Kind, Sign};
    ///
    /// let facts = Facts::of(b"# Notes\n");
    /// assert_eq!(facts.kind("notes.md", None, false), Kind::Markdown);
    /// assert_eq!(facts.kind("notes.md", None, true), Kind::Text);
    /// assert_eq!(Facts::of(b"%PDF-1.7\n").kind("notes.pdf", None, false), Kind::Pdf);
    /// assert_eq!(facts.kind("notes.pdf", Some("application/pdf"), false), Kind::Text);
    /// ```
    pub fn kind(&self, name: &str, mime: Option<&str>, at_a_line: bool) -> Kind {
        if self.bytes != Bytes::Package {
            let mime = mime.map(bare).unwrap_or_default();
            let is_named = says_nothing(&mime) && ending(name) == "pdf";
            if self.pdf && (mime == "application/pdf" || is_named) {
                return Kind::Pdf;
            }
            let is_film = matches!(self.bytes, Bytes::Mp4 | Bytes::QuickTime | Bytes::WebM);
            // A film that is only called one: nothing about its bytes says that it's something else.
            let may_be_one = is_film
                || matches!(self.bytes, Bytes::Avi | Bytes::Ogg | Bytes::M4a)
                || (self.bytes == Bytes::Plain && !self.text);
            if (is_film && says_nothing(&mime)) || (may_be_one && mime.starts_with("video/")) {
                return Kind::Video;
            }
        }
        let sign = match self.bytes {
            Bytes::Package => return Kind::AppPackage,
            Bytes::Shown(format, Some((width, height)))
                if self.size <= PICTURE && u64::from(width) * u64::from(height) <= PIXELS =>
            {
                return Kind::Picture {
                    format,
                    width,
                    height,
                };
            }
            Bytes::Shown(..)
            | Bytes::Heic
            | Bytes::Avif
            | Bytes::Bmp
            | Bytes::Tiff
            | Bytes::Icon => Sign::Picture,
            Bytes::Mp4 | Bytes::QuickTime | Bytes::WebM | Bytes::Avi => Sign::Video,
            Bytes::Mp3 | Bytes::M4a | Bytes::Wav | Bytes::Ogg | Bytes::Flac => Sign::Sound,
            Bytes::Pdf => Sign::Pdf,
            Bytes::Rtf | Bytes::OldOffice => Sign::Office,
            Bytes::Zip if OFFICE.contains(&&*ending(name)) => Sign::Office,
            Bytes::Zip => Sign::Archive,
            Bytes::Plain if self.text => return self.text(name, mime, at_a_line),
            Bytes::Plain => Sign::Unknown,
        };
        Kind::Other(sign)
    }

    fn text(&self, name: &str, mime: Option<&str>, at_a_line: bool) -> Kind {
        let ending = ending(name);
        let mime = mime.map(bare).unwrap_or_default();
        let is = |endings: &[&str], types: &[&str]| {
            endings.contains(&&*ending) || types.contains(&&*mime)
        };
        if !at_a_line
            && (self.page || is(&["html", "htm", "xhtml", "mht", "mhtml"], &["text/html"]))
        {
            return Kind::Other(Sign::Page);
        }
        if self.size > SHOWN {
            return Kind::Other(Sign::Text);
        }
        if is(&["md", "markdown"], &["text/markdown", "text/x-markdown"]) {
            // One that shows a change among its first lines is still the page that talks about it.
            let is_drawn = !at_a_line && self.size <= MARKDOWN;
            return if is_drawn { Kind::Markdown } else { Kind::Text };
        }
        if self.change || is(&["diff", "patch"], &["text/x-diff", "text/x-patch"]) {
            return Kind::Change;
        }
        Kind::Text
    }

    /// The largest size at which the app loads it by itself, because it shows it. `kind` is what it is by now.
    pub(crate) fn largest_shown(&self, kind: Kind) -> u64 {
        match (kind, self.bytes) {
            // The tap on it was the one that wanted all of it.
            (Kind::Pdf | Kind::Video, _) => LARGEST,
            // Its size in pixels can come later.
            (_, Bytes::Shown(..)) => PICTURE,
            _ => SHOWN,
        }
    }

    /// Whether another app may get it to open. An archive that isn't whole can still turn out to be an app package.
    pub fn may_be_opened(&self) -> bool {
        self.bytes != Bytes::Package && (self.settled || self.bytes != Bytes::Zip)
    }
}

/// A file of this form names its kind in the four letters behind `ftyp`. These are how the kinds of films begin.
const FILMS: [&[u8]; 12] = [
    b"iso", b"mp4", b"mp71", b"avc", b"hvc", b"av01", b"M4V", b"3gp", b"3g2", b"MSNV", b"dash",
    b"f4v",
];

/// The endings of today's office programs, whose files are archives.
const OFFICE: [&str; 6] = ["docx", "xlsx", "pptx", "odt", "ods", "odp"];

/// The part of a name behind its last point, in small letters. Empty if there's none.
pub(crate) fn ending(name: &str) -> String {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending);
    ending.unwrap_or_default().to_ascii_lowercase()
}

/// A type without what stands behind it: `text/html; charset=utf-8`.
fn bare(mime: &str) -> String {
    let bare = mime.split(';').next().unwrap_or_default();
    bare.trim().to_ascii_lowercase()
}

/// Whether something with this name or this type is a page of the web that the app can show as one.
pub(crate) fn is_a_page(name: &str, mime: Option<&str>) -> bool {
    // A name that is nothing but an ending has none.
    let name = last_part(name);
    let is_named = !name.starts_with('.') || name[1..].contains('.');
    let mime = mime.map(bare).unwrap_or_default();
    (is_named && matches!(&*ending(name), "html" | "htm"))
        || matches!(&*mime, "text/html" | "application/xhtml+xml")
}

/// Whether a type leaves open what something is. Whoever doesn't know it says the second one.
pub(crate) fn says_nothing(bare: &str) -> bool {
    matches!(bare, "" | "application/octet-stream")
}

/// Whether something with this type can turn out to be a video.
pub(crate) fn may_be_a_video(mime: Option<&str>) -> bool {
    let mime = mime.map(bare).unwrap_or_default();
    says_nothing(&mime) || mime.starts_with("video/")
}

/// Whether this type says that it's a video.
pub(crate) fn says_video(mime: Option<&str>) -> bool {
    mime.map(bare)
        .is_some_and(|mime| mime.starts_with("video/"))
}

/// Looks at a document while it comes, piece by piece and in order.
#[derive(Clone, Debug, Default)]
pub(crate) struct Looker {
    head: Vec<u8>,
    seen: u64,
    letters: Letters,
    packed: Packed,
    jpeg: Jpeg,
}

impl Looker {
    pub fn take(&mut self, bytes: &[u8]) {
        self.seen += bytes.len() as u64;
        let missing = (HEAD - self.head.len()).min(bytes.len());
        self.head.extend_from_slice(&bytes[..missing]);
        self.letters.take(bytes);
        self.packed.take(bytes);
        self.jpeg.take(bytes);
    }

    /// What is known by now of a document that has `size` bytes.
    pub fn facts(&self, size: u64) -> Facts {
        let whole = self.seen >= size;
        let head = &self.head[..];
        let has_a_zero = head[..head.len().min(NO_ZERO)].contains(&0);
        let bytes = if self.packed.is_package {
            Bytes::Package
        } else {
            self.by_the_marks()
        };
        // What was seen of a document can end in the middle of a letter, but the document itself doesn't.
        let text = !has_a_zero && self.letters.are_good(whole);
        let first = String::from_utf8_lossy(head);
        Facts {
            bytes,
            text,
            change: text && looks_like_a_change(&first),
            page: text && looks_like_a_page(&first),
            pdf: memchr::memmem::find(&head[..head.len().min(PDF_MARK)], b"%PDF-").is_some(),
            settled: whole && (bytes != Bytes::Zip || self.packed.has_end),
            size,
        }
    }

    fn by_the_marks(&self) -> Bytes {
        let head = &self.head[..];
        let has = |at: usize, mark: &[u8]| head.get(at..at + mark.len()) == Some(mark);
        if has(0, b"\x89PNG\r\n\x1A\n") {
            Bytes::Shown(Format::Png, measure::png(head))
        } else if has(0, b"\xFF\xD8\xFF") {
            Bytes::Shown(Format::Jpeg, self.jpeg.size)
        } else if has(0, b"GIF87a") || has(0, b"GIF89a") {
            Bytes::Shown(Format::Gif, measure::gif(head))
        } else if has(0, b"RIFF") && has(8, b"WEBP") {
            Bytes::Shown(Format::WebP, measure::webp(head))
        } else if has(0, b"RIFF") && has(8, b"WAVE") {
            Bytes::Wav
        } else if has(0, b"RIFF") && has(8, b"AVI ") {
            Bytes::Avi
        } else if has(4, b"ftyp") {
            match head.get(8..12).unwrap_or_default() {
                b"heic" | b"heix" | b"hevc" | b"heim" | b"heis" | b"mif1" | b"msf1" => Bytes::Heic,
                b"avif" | b"avis" => Bytes::Avif,
                b"qt  " => Bytes::QuickTime,
                b"M4A " | b"M4B " => Bytes::M4a,
                brand if FILMS.iter().any(|film| brand.starts_with(film)) => Bytes::Mp4,
                // The same form holds photos of cameras and other things.
                _ => Bytes::Plain,
            }
        } else if has(0, b"PK\x03\x04") || has(0, b"PK\x05\x06") || self.packed.has_end {
            Bytes::Zip
        } else if has(0, b"%PDF-") {
            Bytes::Pdf
        } else if has(0, b"\x1A\x45\xDF\xA3") {
            Bytes::WebM
        } else if has(0, b"OggS") {
            Bytes::Ogg
        } else if has(0, b"fLaC") {
            Bytes::Flac
        } else if has(0, b"ID3")
            || (has(0, b"\xFF") && matches!(head.get(1), Some(0xF2 | 0xF3 | 0xFA | 0xFB)))
        {
            Bytes::Mp3
        } else if has(0, b"II*\0") || has(0, b"MM\0*") {
            Bytes::Tiff
        } else if has(0, b"\0\0\x01\0") {
            Bytes::Icon
        } else if has(0, b"BM") && has(6, &[0; 4]) {
            Bytes::Bmp
        } else if has(0, b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1") {
            Bytes::OldOffice
        } else if has(0, b"{\\rtf") {
            Bytes::Rtf
        } else {
            Bytes::Plain
        }
    }
}

/// The signs of a unified diff. An @@ alone isn't enough: other languages have it, too.
fn looks_like_a_change(first: &str) -> bool {
    let lines = || first.lines().take(HEAD_LINES);
    let is_a_place = |line: &str| {
        let rest = line.strip_prefix("@@ -");
        rest.is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
    };
    lines().any(|line| line.starts_with("diff --git ") || is_a_place(line))
        || (lines().any(|line| line.starts_with("--- "))
            && lines().any(|line| line.starts_with("+++ ")))
}

fn looks_like_a_page(first: &str) -> bool {
    let first = first.trim_start_matches('\u{FEFF}').trim_start();
    let begins = |mark: &str| {
        let beginning = first.get(..mark.len());
        beginning.is_some_and(|beginning| beginning.eq_ignore_ascii_case(mark))
    };
    begins("<!doctype html") || begins("<html")
}

/// Whether bytes that come in pieces are text in UTF-8.
#[derive(Clone, Debug, Default)]
struct Letters {
    /// The beginning of a letter whose end hasn't come.
    half: Vec<u8>,
    are_broken: bool,
}

impl Letters {
    fn take(&mut self, mut bytes: &[u8]) {
        while !self.are_broken && !self.half.is_empty() && !bytes.is_empty() {
            self.half.push(bytes[0]);
            bytes = &bytes[1..];
            match std::str::from_utf8(&self.half) {
                Ok(_) => self.half.clear(),
                Err(error) => self.are_broken = error.error_len().is_some(),
            }
        }
        if self.are_broken || bytes.is_empty() {
            return;
        }
        if let Err(error) = std::str::from_utf8(bytes) {
            match error.error_len() {
                None => self.half = bytes[error.valid_up_to()..].to_vec(),
                Some(_) => self.are_broken = true,
            }
        }
    }

    fn are_good(&self, whole: bool) -> bool {
        !self.are_broken && (self.half.is_empty() || !whole)
    }
}
