//! The name for another app.

use phone_documents::Kind;

use crate::support::{Random, package, png, text, zip};
use crate::world::World;

/// The name, the type, and whether it may be opened.
fn handed_over(title: &str, bytes: &[u8]) -> (String, &'static str, bool) {
    let mut world = World::new(1);
    world.has_artifact(0, "art_00000001", title, bytes);
    let view = world.open_artifact(0, "art_00000001");
    world.all_ends();
    let other = world.documents.hand_over(view).expect("it's ready");
    (other.name, other.mime, other.may_be_opened)
}

fn name(title: &str, bytes: &[u8]) -> String {
    handed_over(title, bytes).0
}

const PDF: &[u8] = b"%PDF-1.7\n";

#[test]
fn a_good_name_stays_as_it_is() {
    for (title, bytes) in [
        ("rules.pdf", PDF),
        ("Two words.PDF", PDF),
        ("walk.py", b"words"),
        ("naïve – 漢字.txt", b"words"),
        ("family 👨‍👩‍👧.txt", b"words"),
        ("data.sqlite", b"SQLite format 3\0"),
        ("table.xlsx", &zip(&[("xl/workbook.xml", b"x")])),
    ] {
        let expected = title.replace(".PDF", ".pdf");
        assert_eq!(name(title, bytes), expected);
    }
}

#[test]
fn no_name_leads_out_of_its_folder_or_looks_like_another() {
    for (title, expected) in [
        ("../../etc/passwd", "passwd.pdf"),
        ("..\\..\\system.ini", "system.ini.pdf"),
        ("..", "file.pdf"),
        ("...", "file.pdf"),
        ("", "file.pdf"),
        ("/", "file.pdf"),
        (".hidden", "hidden.pdf"),
        ("a\nb\tc\u{0}d\u{2028}e.pdf", "a b c d e.pdf"),
        // On the screen it reads `invoice_exe.pdf` otherwise.
        ("invoice_\u{202E}fdp.exe", "invoice_fdp.exe.pdf"),
        ("a\u{200B}\u{2066}b\u{FEFF}.pdf", "ab.pdf"),
        ("what? \"this\": <a|b>*.pdf", "what_ _this__ _a_b__.pdf"),
        ("con.pdf", "_con.pdf"),
        ("COM1.old.pdf", "_COM1.old.pdf"),
        ("contents.pdf", "contents.pdf"),
        ("ends with points. . ..pdf", "ends with points.pdf"),
    ] {
        assert_eq!(name(title, PDF), expected, "{title:?}");
    }
}

#[test]
fn the_ending_says_what_the_bytes_are() {
    for (title, bytes, expected) in [
        ("rules", PDF, "rules.pdf"),
        ("rules.apk", PDF, "rules.pdf"),
        ("rules.v2", PDF, "rules.v2.pdf"),
        ("holiday.pdf", &png(4, 4, 40), "holiday.png"),
        ("notes.apk", b"words", "notes.txt"),
        ("notes.png", b"words", "notes.txt"),
        ("Makefile", b"words", "Makefile.txt"),
        ("a page", b"<html></html>", "a page.html"),
        ("a change", b"@@ -1 +1 @@\n", "a change.diff"),
        ("setup.apk", b"\x7FELF\0", "setup.bin"),
        ("report.pdf", b"\x7FELF\0", "report.bin"),
        ("x.docx", b"\x7FELF\0", "x.bin"),
        ("game", &package(10), "game.apk"),
        ("game.png", &package(10), "game.apk"),
        ("game.xapk", &package(10), "game.xapk"),
    ] {
        assert_eq!(name(title, bytes), expected, "{title}");
    }
}

#[test]
fn an_app_package_is_only_shared() {
    for title in ["game.apk", "holiday.jpg", "notes"] {
        let (_, mime, may_be_opened) = handed_over(title, &package(100_000));
        assert_eq!((mime, may_be_opened), ("application/octet-stream", false));
    }
    assert_eq!(
        handed_over("rules.pdf", PDF),
        ("rules.pdf".into(), "application/pdf", true)
    );
}

#[test]
fn a_long_name_is_cut_between_letters() {
    for title in [
        "a".repeat(300),
        "漢".repeat(300),
        "👍🏽".repeat(300),
        "e\u{301}".repeat(300),
    ] {
        let name = name(&format!("{title}.txt"), b"words");
        assert!(name.chars().count() <= 100 && name.len() <= 200, "{name}");
        let stem = name.strip_suffix(".txt").expect("the ending stays");
        assert!(title.starts_with(stem) && !stem.is_empty());
        assert!(!stem.ends_with('👍') && !stem.ends_with('e'), "{stem}");
    }
}

/// Whatever the title, the name is one harmless part of a path.
#[test]
fn any_title_gives_a_harmless_name() {
    const PARTS: [&str; 20] = [
        "../",
        "..",
        ".",
        "/",
        "\\",
        "\n",
        "\0",
        "\u{202E}",
        "\u{2067}",
        ":",
        "*",
        " ",
        "nul",
        "com1",
        ".apk",
        ".txt",
        "é",
        "👍",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "\u{200B}",
    ];
    let mut random = Random::new(3);
    for turn in 0..1_500 {
        let title: String = (0..random.below(12))
            .map(|_| random.one_of(&PARTS))
            .collect();
        let bytes = [PDF, b"words", b"\x7FELF\0"][turn % 3];
        let (name, mime, _) = handed_over(&title, bytes);
        let is_bad = |c: char| c.is_control() || "/\\:*?\"<>|\u{202E}\u{2067}\u{200B}".contains(c);
        assert!(!name.contains(is_bad), "{title:?}: {name:?}");
        assert!(
            !name.starts_with(['.', ' ']) && !name.ends_with(['.', ' ']),
            "{title:?}: {name:?}"
        );
        let first = name.split('.').next().expect("a part").to_lowercase();
        assert!(!["nul", "com1"].contains(&&*first), "{title:?}: {name:?}");
        assert!(name.len() <= 201 && !name.ends_with(".apk") && !mime.contains("package"));
    }
}

#[test]
fn a_file_is_called_by_its_name_and_never_by_its_path() {
    let mut world = World::new(1);
    world.has(0, "/home/ada/harbour walk/walk.py", text(1, 50));
    let view = world.open_file(0, "/home/ada/harbour walk/walk.py");
    assert_eq!(world.page(view).name.as_deref(), Some("walk.py"));
    world.has_artifact(0, "art_00000001", "/home/ada/report.txt", text(1, 50));
    let view = world.open_artifact(0, "art_00000001");
    world.all_ends();
    assert_eq!(world.page(view).name.as_deref(), Some("report.txt"));
    assert!(matches!(
        world.page(view).state,
        phone_documents::State::Ready {
            kind: Kind::Text,
            ..
        }
    ));
}

#[test]
fn a_title_with_a_path_of_windows_is_called_by_its_last_part_too() {
    for (title, name) in [
        (r"C:\Users\zoe\report.txt", "report.txt"),
        ("c:/work/notes.txt", "notes.txt"),
        (r"\\server\share\folder\a.txt", "a.txt"),
        // These aren't paths, or not whole ones.
        ("C:relative.txt", "C:relative.txt"),
        (r"this\that.txt", r"this\that.txt"),
    ] {
        let mut world = World::new(1);
        world.has_artifact(0, "art_00000001", title, text(1, 50));
        let view = world.open_artifact(0, "art_00000001");
        world.all_ends();
        assert_eq!(world.page(view).name.as_deref(), Some(name), "{title}");
    }
    let path = r"C:\Users\zoe\report.txt";
    let mut world = World::new(1);
    world.has(0, path, text(1, 50));
    let view = world.open_file(0, path);
    assert_eq!(world.page(view).name.as_deref(), Some("report.txt"));
}
