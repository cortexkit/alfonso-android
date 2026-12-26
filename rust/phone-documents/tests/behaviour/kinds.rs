//! What a document is.

use phone_documents::{Facts, Format, Kind, Sign};

use crate::support::{KIB, MIB, package, png, text, zip};

fn kind(name: &str, bytes: &[u8]) -> Kind {
    Facts::of(bytes).kind(name, None, false)
}

fn jpeg(before: usize, width: u16, height: u16) -> Vec<u8> {
    let mut jpeg = b"\xFF\xD8\xFF\xE0\x00\x10JFIF\0\x01\x02\0\0\x01\0\x01\0\0".to_vec();
    let mut left = before;
    while left > 0 {
        let part = left.min(60_000);
        jpeg.extend(b"\xFF\xE1");
        jpeg.extend((part as u16 + 2).to_be_bytes());
        // Something in it looks like the size.
        jpeg.extend(b"\xFF\xC0\0\x11\x08\0\x01\0\x01".iter().cycle().take(part));
        left -= part;
    }
    jpeg.extend(b"\xFF\xFF\xFF\xC2\0\x11\x08");
    jpeg.extend(height.to_be_bytes());
    jpeg.extend(width.to_be_bytes());
    jpeg.extend(b"\x03\x01\x22\0\x02\x11\x01\x03\x11\x01\xFF\xDA\0\x0C\0\0\0\xFF\xD9");
    jpeg
}

#[test]
fn a_picture_is_known_by_its_first_bytes_and_says_how_large_it_is() {
    let picture = |format, width, height| Kind::Picture {
        format,
        width,
        height,
    };
    let gif = b"GIF89a\x40\x01\xC8\0\xF7\0\0".to_vec();
    let lossy =
        b"RIFF\x24\0\0\0WEBPVP8 \x18\0\0\0\x30\x01\0\x9D\x01\x2A\x40\x01\xC8\x00\x03\0".to_vec();
    let lossless = b"RIFF\x24\0\0\0WEBPVP8L\x18\0\0\0\x2F\x3F\xC1\x31\0\0\0\0\0\0\0\0\0".to_vec();
    let extended = b"RIFF\x24\0\0\0WEBPVP8X\x0A\0\0\0\x10\0\0\0\x3F\x01\0\xC7\0\0".to_vec();
    for (bytes, expected) in [
        (png(320, 200, 100), picture(Format::Png, 320, 200)),
        (jpeg(0, 320, 200), picture(Format::Jpeg, 320, 200)),
        // A photo with a profile and a small picture in front of its size.
        (jpeg(150_000, 320, 200), picture(Format::Jpeg, 320, 200)),
        (gif, picture(Format::Gif, 320, 200)),
        (lossy, picture(Format::WebP, 320, 200)),
        (lossless, picture(Format::WebP, 320, 200)),
        (extended, picture(Format::WebP, 320, 200)),
    ] {
        // The name says something else, and nobody listens.
        assert_eq!(kind("notes.md", &bytes), expected);
        assert_eq!(kind("setup.apk", &bytes), expected);
    }
}

#[test]
fn a_picture_that_nobody_can_draw_goes_to_another_app() {
    let other = Kind::Other(Sign::Picture);
    assert_eq!(
        kind("a.png", &png(10_000, 10_000, 100)),
        Kind::Picture {
            format: Format::Png,
            width: 10_000,
            height: 10_000
        }
    );
    assert_eq!(kind("a.png", &png(10_001, 10_000, 100)), other);
    assert_eq!(kind("a.png", &png(u32::MAX, u32::MAX, 100)), other);
    assert_eq!(kind("a.png", &png(0, 5, 100)), other);
    assert_eq!(kind("a.png", b"\x89PNG\r\n\x1A\n"), other);
    // The picture begins before it has said its size.
    assert_eq!(kind("a.jpg", b"\xFF\xD8\xFF\xDA\0\x0C\0\0"), other);
    assert_eq!(kind("a.heic", b"\0\0\0\x18ftypheic\0\0\0\0mif1heic"), other);
}

#[test]
fn the_name_decides_only_between_kinds_of_text() {
    let words = b"# A walk\n\nIt takes an hour.\n";
    assert_eq!(kind("walk.md", words), Kind::Markdown);
    assert_eq!(kind("WALK.MARKDOWN", words), Kind::Markdown);
    assert_eq!(kind("walk.txt", words), Kind::Text);
    assert_eq!(kind("walk.py", words), Kind::Text);
    assert_eq!(kind("walk", words), Kind::Text);
    // It only calls itself something else.
    assert_eq!(kind("walk.pdf", words), Kind::Text);
    assert_eq!(kind("walk.apk", words), Kind::Text);
    assert_eq!(kind("empty.txt", b""), Kind::Text);
    let facts = Facts::of(words);
    assert_eq!(facts.kind("walk.md", None, true), Kind::Text);
    assert_eq!(
        facts.kind("The walk", Some("text/markdown; charset=utf-8"), false),
        Kind::Markdown
    );
    assert_eq!(
        facts.kind("The walk", Some("text/x-diff"), false),
        Kind::Change
    );
    // Markdown is held whole while it's drawn.
    assert_eq!(kind("long.md", &text(1, 512 * KIB)), Kind::Markdown);
    assert_eq!(kind("long.md", &text(1, 512 * KIB + 1)), Kind::Text);
}

#[test]
fn text_is_whole_letters_and_no_zero_at_its_beginning() {
    let unknown = Kind::Other(Sign::Unknown);
    let mut zero = text(1, 20_000);
    zero[8_191] = 0;
    assert_eq!(kind("a.txt", &zero), unknown);
    let mut later = text(1, 20_000);
    later[8_192] = 0;
    assert_eq!(kind("a.txt", &later), Kind::Text);
    let mut broken = text(1, 200_000);
    broken[199_990] = 0xFF;
    assert_eq!(kind("a.txt", &broken), unknown);
    assert_eq!(kind("a.txt", "Grüße 👍".as_bytes()), Kind::Text);
    assert_eq!(kind("a.txt", &"Grüße 👍".as_bytes()[..11]), unknown);
    assert_eq!(
        kind("a.txt", &text(1, 8 * MIB + 1)),
        Kind::Other(Sign::Text)
    );
}

#[test]
fn a_change_is_known_by_its_first_forty_lines() {
    let change = "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -1,2 +1,2 @@\n-a\n+b\n";
    assert_eq!(kind("x", change.as_bytes()), Kind::Change);
    assert_eq!(kind("x.patch", b"anything"), Kind::Change);
    assert_eq!(kind("x", b"@@ -7,3 +7,4 @@ fn walk()\n"), Kind::Change);
    assert_eq!(kind("x", b"--- a/x\n+++ b/x\n"), Kind::Change);
    let late = format!("{}{change}", "a line\n".repeat(40));
    assert_eq!(kind("x", late.as_bytes()), Kind::Text);
    // Neither a line between two parts nor a macro is one.
    assert_eq!(kind("x", b"--- a part\nwords\n"), Kind::Text);
    assert_eq!(kind("x.ex", b"@@ deprecated\n"), Kind::Text);
    // A page that talks about a change stays a page.
    assert_eq!(kind("review.md", change.as_bytes()), Kind::Markdown);
}

#[test]
fn a_page_of_the_web_goes_to_another_app_unless_its_text_is_meant() {
    let page = b"  <!DOCTYPE html><script>alert(1)</script>";
    let other = Kind::Other(Sign::Page);
    assert_eq!(kind("report", page), other);
    assert_eq!(kind("report.html", b"<p>words</p>"), other);
    assert_eq!(
        Facts::of(b"<p>words</p>").kind("report", Some("text/html"), false),
        other
    );
    assert_eq!(Facts::of(page).kind("report.html", None, true), Kind::Text);
    assert_eq!(kind("drawing.svg", b"<svg xmlns=\"x\"/>"), Kind::Text);
}

#[test]
fn everything_else_has_a_sign() {
    let old = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1\0\0";
    let notes = zip(&[("notes.txt", b"words")]);
    for (bytes, name, sign) in [
        (&b"%PDF-1.7\n"[..], "x", Sign::Pdf),
        (b"RIFF\0\0\0\0AVI LIST", "x", Sign::Video),
        (b"\0\0\0\x18ftypcrx \0\0\0\x01", "x", Sign::Unknown),
        (b"\0\0\0\x20ftypM4A \0\0\x02\0", "x", Sign::Sound),
        (b"ID3\x04\0", "x", Sign::Sound),
        (b"RIFF\0\0\0\0WAVEfmt ", "x", Sign::Sound),
        (old, "x", Sign::Office),
        (b"{\\rtf1 words}", "x", Sign::Office),
        (&notes, "x.zip", Sign::Archive),
        (&notes, "x.docx", Sign::Office),
        (b"\x7FELF\x02\x01\x01\0", "x", Sign::Unknown),
    ] {
        assert_eq!(kind(name, bytes), Kind::Other(sign), "{name} {bytes:?}");
    }
}

/// Wherever in the file it says so, and whatever the file is called.
#[test]
fn an_app_package_is_known_by_its_bytes() {
    for name in ["game.apk", "holiday.jpg", "notes.pdf", "x", "report.zip"] {
        for before in [0, 10, 8 * KIB, 65_500, 3 * MIB] {
            let facts = Facts::of(&package(before));
            assert_eq!(
                facts.kind(name, Some("application/pdf"), false),
                Kind::AppPackage
            );
            assert!(!facts.may_be_opened());
        }
    }
    let bundle = zip(&[("manifest.json", b"{}"), ("BASE.APK", b"PK")]);
    assert_eq!(kind("bundle.zip", &bundle), Kind::AppPackage);
    // One that begins as a picture is still one.
    let both = [png(4, 4, 100), package(0)].concat();
    assert_eq!(kind("both.png", &both), Kind::AppPackage);
}

#[test]
fn an_archive_with_the_source_of_an_app_is_none() {
    let source = zip(&[
        ("app/src/main/AndroidManifest.xml", b"<manifest/>"),
        ("notes about AndroidManifest.xml", b"AndroidManifest.xml"),
    ]);
    assert_eq!(kind("source.zip", &source), Kind::Other(Sign::Archive));
    assert!(Facts::of(&source).may_be_opened());
    assert_eq!(kind("notes.txt", b"PK AndroidManifest.xml"), Kind::Text);
    // One whose end is missing says nothing about what else is in it.
    assert!(!Facts::of(&source[..60]).may_be_opened());
}

#[test]
fn a_pdf_says_so_twice() {
    let kind =
        |bytes: &[u8], name: &str, mime: Option<&str>| Facts::of(bytes).kind(name, mime, false);
    let (pdf, other) = (b"%PDF-1.7\n\0", Kind::Other(Sign::Pdf));
    for (name, mime) in [
        ("rules", Some("application/pdf")),
        ("rules", Some("Application/PDF; version=1.7")),
        ("rules.pdf", None),
        ("Rules.PDF", Some("application/octet-stream")),
        ("rules.pdf", Some("")),
    ] {
        assert_eq!(kind(pdf, name, mime), Kind::Pdf, "{name} {mime:?}");
        // Its bytes don't say so.
        assert_eq!(kind(b"words", name, mime), Kind::Text);
        assert_eq!(kind(&package(0), name, mime), Kind::AppPackage);
        let late = [&b"\n".repeat(1_019)[..], b"%PDF-1.7\n"].concat();
        assert_eq!(kind(&late, name, mime), Kind::Pdf);
        assert_eq!(kind(&late[..1_023], name, mime), Kind::Text);
    }
    for (name, mime) in [
        ("rules", None),
        ("rules.txt", None),
        ("rules.pdf", Some("text/plain")),
    ] {
        assert_eq!(kind(pdf, name, mime), other, "{name} {mime:?}");
    }
}

#[test]
fn a_video_says_so_or_nobody_says_anything_else() {
    let kind = |bytes: &[u8], mime: Option<&str>| Facts::of(bytes).kind("x", mime, false);
    let films: [&[u8]; 5] = [
        b"\0\0\0\x20ftypisom\0\0\x02\0",
        b"\0\0\0\x20ftypmp42\0\0\x02\0",
        b"\0\0\0\x20ftypqt  \0\0\x02\0",
        b"\0\0\0\x20ftyp3gp5\0\0\x02\0",
        b"\x1A\x45\xDF\xA3\0",
    ];
    for film in films {
        for mime in [
            None,
            Some("application/octet-stream"),
            Some("video/mp4"),
            Some("VIDEO/webm; codecs=vp9"),
        ] {
            assert_eq!(kind(film, mime), Kind::Video, "{film:?} {mime:?}");
        }
        assert_eq!(kind(film, Some("image/png")), Kind::Other(Sign::Video));
    }
    // The player may know what isn't known here.
    let video = Some("video/x-unknown");
    assert_eq!(kind(b"\0\x01\x02", video), Kind::Video);
    assert_eq!(kind(b"\0\x01\x02", None), Kind::Other(Sign::Unknown));
    // Something else that only calls itself one is what it is.
    assert_eq!(kind(b"words", video), Kind::Text);
    assert_eq!(kind(b"%PDF-1.7", video), Kind::Other(Sign::Pdf));
    assert!(matches!(kind(&png(4, 4, 40), video), Kind::Picture { .. }));
    assert_eq!(kind(&package(9), video), Kind::AppPackage);
}
