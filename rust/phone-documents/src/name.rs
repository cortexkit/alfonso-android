//! The name under which another app gets a document.

use phone_wire::paths::last_part;
use phone_words::signs::{belongs_to_the_last, is_control, plain};

use crate::kind::{Bytes, Facts, Format, Kind, ending};
use crate::limits::{NAME_BYTES, NAME_SIGNS};
use crate::package::PACKAGES;

/// A sort of file: the endings that fit it, the usual one first, each with the type that Android knows it by.
type Endings = &'static [(&'static str, &'static str)];

fn endings(bytes: Bytes) -> Endings {
    match bytes {
        Bytes::Shown(Format::Png, _) => &[("png", "image/png")],
        Bytes::Shown(Format::Jpeg, _) => &[("jpg", "image/jpeg"), ("jpeg", "image/jpeg")],
        Bytes::Shown(Format::Gif, _) => &[("gif", "image/gif")],
        Bytes::Shown(Format::WebP, _) => &[("webp", "image/webp")],
        Bytes::Heic => &[("heic", "image/heic"), ("heif", "image/heif")],
        Bytes::Avif => &[("avif", "image/avif")],
        Bytes::Bmp => &[("bmp", "image/bmp")],
        Bytes::Tiff => &[
            ("tif", "image/tiff"),
            ("tiff", "image/tiff"),
            ("dng", "image/x-adobe-dng"),
        ],
        Bytes::Icon => &[("ico", "image/x-icon")],
        Bytes::Mp4 => &[
            ("mp4", "video/mp4"),
            ("m4v", "video/mp4"),
            ("mov", "video/quicktime"),
            ("m4a", "audio/mp4"),
            ("3gp", "video/3gpp"),
        ],
        Bytes::QuickTime => &[("mov", "video/quicktime")],
        Bytes::WebM => &[("webm", "video/webm"), ("mkv", "video/x-matroska")],
        Bytes::Avi => &[("avi", "video/x-msvideo")],
        Bytes::Mp3 => &[("mp3", "audio/mpeg")],
        Bytes::M4a => &[("m4a", "audio/mp4"), ("m4b", "audio/mp4")],
        Bytes::Wav => &[("wav", "audio/x-wav")],
        Bytes::Ogg => &[
            ("ogg", "audio/ogg"),
            ("oga", "audio/ogg"),
            ("opus", "audio/ogg"),
            ("ogv", "video/ogg"),
        ],
        Bytes::Flac => &[("flac", "audio/flac")],
        Bytes::Pdf => &[("pdf", "application/pdf")],
        Bytes::Rtf => &[("rtf", "text/rtf")],
        Bytes::OldOffice => &[
            ("doc", "application/msword"),
            ("xls", "application/vnd.ms-excel"),
            ("ppt", "application/vnd.ms-powerpoint"),
            ("msg", "application/vnd.ms-outlook"),
        ],
        Bytes::Zip => &[
            ("zip", "application/zip"),
            (
                "docx",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            ),
            (
                "xlsx",
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            ),
            (
                "pptx",
                "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            ),
            ("odt", "application/vnd.oasis.opendocument.text"),
            ("ods", "application/vnd.oasis.opendocument.spreadsheet"),
            ("odp", "application/vnd.oasis.opendocument.presentation"),
            ("epub", "application/epub+zip"),
            ("jar", ANY),
            ("kmz", ANY),
        ],
        // Never the type that starts Android's installer, also when it's only shared.
        Bytes::Package => &[
            ("apk", ANY),
            ("apks", ANY),
            ("apkm", ANY),
            ("xapk", ANY),
            ("aab", ANY),
            ("apex", ANY),
        ],
        Bytes::Plain => &[],
    }
}

/// The type of something that nobody knows.
const ANY: &str = "application/octet-stream";

/// Endings of text that Android has a type for. Any other text is `text/plain`, whatever its ending.
const TEXTS: Endings = &[
    ("txt", "text/plain"),
    ("csv", "text/csv"),
    ("htm", "text/html"),
    ("html", "text/html"),
    ("json", "application/json"),
    ("svg", "image/svg+xml"),
    ("xml", "text/xml"),
];

/// Everything that has marks of its own. A file that has the ending and not the marks isn't one.
const MARKED: [Bytes; 21] = [
    Bytes::Shown(Format::Png, None),
    Bytes::Shown(Format::Jpeg, None),
    Bytes::Shown(Format::Gif, None),
    Bytes::Shown(Format::WebP, None),
    Bytes::Heic,
    Bytes::Avif,
    Bytes::Bmp,
    Bytes::Tiff,
    Bytes::Icon,
    Bytes::Mp4,
    Bytes::QuickTime,
    Bytes::WebM,
    Bytes::Avi,
    Bytes::Wav,
    Bytes::Ogg,
    Bytes::Flac,
    Bytes::Pdf,
    Bytes::Rtf,
    Bytes::OldOffice,
    Bytes::Zip,
    Bytes::Package,
];

/// Names that Windows keeps for devices.
const DEVICES: [&str; 6] = ["con", "prn", "aux", "nul", "com", "lpt"];

/// The name for this document, and its type.
///
/// The name can come from anywhere. What comes out is one harmless name for every file system: no folder, no sign that
/// ends a line or turns the writing direction, not too long, and with an ending that says what the bytes are. An app that
/// opens a file by its ending is told nothing wrong then, and a file that only calls itself a picture isn't sent on as one.
pub(crate) fn for_another_app(name: &str, facts: &Facts, kind: Kind) -> (String, &'static str) {
    let name = plain(name);
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let is_bad = |c: char| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') || is_control(c);
    let name = name.replace(is_bad, "_");
    let name = name.trim_matches([' ', '.']);

    let last = ending(name);
    let is_text = matches!(kind, Kind::Text | Kind::Markdown | Kind::Change)
        || matches!(kind, Kind::Other(crate::Sign::Text | crate::Sign::Page));
    let fitting = if is_text { TEXTS } else { endings(facts.bytes) };
    let of_another = PACKAGES.contains(&&*last)
        || MARKED
            .iter()
            .any(|bytes| has(endings(*bytes), &last).is_some());
    let usual = match kind {
        Kind::Markdown => ("md", "text/plain"),
        Kind::Change => ("diff", "text/plain"),
        Kind::Other(crate::Sign::Page) => ("html", "text/html"),
        _ if is_text => ("txt", "text/plain"),
        _ => fitting.first().copied().unwrap_or(("bin", ANY)),
    };
    let short = last.len() <= 12 && last.bytes().all(|b| b.is_ascii_alphanumeric());
    let (stem, (ending, mime)) = if let Some(mime) = has(fitting, &last) {
        (without_ending(name), (&*last, mime))
    } else if of_another {
        (without_ending(name), usual)
    } else if !last.is_empty() && short && facts.bytes == Bytes::Plain {
        // `.rs`, `.log`, `.sqlite`: nothing here knows better.
        let mime = if is_text { "text/plain" } else { ANY };
        (without_ending(name), (&*last, mime))
    } else {
        (name, usual)
    };
    let stem = stem.trim_end_matches([' ', '.']);
    let stem = short_enough(stem, ending.len() + 1);
    let device = stem.split('.').next().unwrap_or_default().trim_end();
    let device = device.trim_end_matches(|c: char| c.is_ascii_digit());
    let is_device = DEVICES.contains(&&*device.to_ascii_lowercase());
    let stem = match stem {
        "" => "file".to_owned(),
        _ if is_device => format!("_{stem}"),
        _ => stem.to_owned(),
    };
    (format!("{stem}.{ending}"), mime)
}

fn has(endings: Endings, ending: &str) -> Option<&'static str> {
    let found = endings.iter().find(|(one, _)| *one == ending);
    found.map(|(_, mime)| *mime)
}

fn without_ending(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// As much of it as fits, with whole letters.
fn short_enough(stem: &str, others: usize) -> &str {
    let mut end = 0;
    for (count, (at, c)) in stem.char_indices().enumerate() {
        if count >= NAME_SIGNS - others || at + c.len_utf8() > NAME_BYTES - others {
            let mut last = &stem[..end];
            // The rest of the letter doesn't fit, so its beginning goes, too.
            if belongs_to_the_last(c) {
                last = last.trim_end_matches(belongs_to_the_last);
                let whole = last.char_indices().next_back().map_or(0, |(at, _)| at);
                last = &last[..whole];
            }
            return last.trim_end_matches([' ', '.']);
        }
        end = at + c.len_utf8();
    }
    stem
}

/// The name of a file as a title: the last part of its path, for the screen.
pub(crate) fn title(path: &str) -> String {
    plain(last_part(path))
}
