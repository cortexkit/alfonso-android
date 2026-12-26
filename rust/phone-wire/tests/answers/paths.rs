use phone_wire::paths::{is_absolute, is_root, last_part, may_be_opened};

/// A path, its last part, and whether the phone opens it.
const ABSOLUTE: [(&str, &str, bool); 24] = [
    ("/work/app", "app", true),
    ("/work/app//", "app", true),
    // To a Mac a backslash is a sign like any other.
    (r"/work/a\b.txt", r"a\b.txt", true),
    (r"C:\Users\zoe\report.txt", "report.txt", true),
    ("c:/work/app", "app", true),
    (r"z:/work\app\/", "app", true),
    (r"C:\a.txt", "a.txt", true),
    (r"C:\Users\zoe\report.txt:12", "report.txt:12", true),
    // On a server: a path with a name, and nothing for the phone.
    (r"\\server\share\folder\a.txt", "a.txt", false),
    (r"\\server\share/folder/a.txt/", "a.txt", false),
    (r"\\wsl$.example.com\share\a.txt", "a.txt", false),
    (r"\\wsl\share\a.txt", "a.txt", false),
    (r"\\wsl$@80\share\a.txt", "a.txt", false),
    (r"\\?\UNC\server\share\a.txt", "a.txt", false),
    (r"\\?\C:\work\a.txt", "a.txt", false),
    (r"\\.\pipe\a", "a", false),
    ("//server/share/a.txt", "a.txt", false),
    (r"/\server\share\a.txt", r"\server\share\a.txt", false),
    ("/??/UNC/server/share/a.txt", "a.txt", false),
    // The computer's own Linux.
    (r"\\wsl$\Ubuntu\home\zoe\a.txt", "a.txt", true),
    (r"\\WSL.LocalHost\Ubuntu\home\zoe\a.txt", "a.txt", true),
    (r"\\wsl$\Ubuntu/home/zoe/a.txt", "a.txt", true),
    (r"\\wsl$\..\..\server\share\a.txt", "a.txt", false),
    ("//wsl$/Ubuntu/a.txt", "a.txt", false),
];

#[test]
fn a_path_says_its_name_and_whether_the_phone_opens_it() {
    for (path, last, opens) in ABSOLUTE {
        assert!(is_absolute(path) && !is_root(path), "{path}");
        assert_eq!(last_part(path), last, "{path}");
        assert_eq!(may_be_opened(path), opens, "{path}");
    }
}

#[test]
fn a_root_is_its_own_name() {
    for root in [
        "/",
        "///",
        r"C:\",
        "c:/",
        r"C:\\",
        r"\\server\share",
        r"\\server\share\",
    ] {
        assert!(is_absolute(root) && is_root(root), "{root}");
        assert_eq!(last_part(root), root);
    }
}

#[test]
fn everything_else_needs_a_folder_to_begin_from() {
    for path in [
        "",
        "report.txt",
        "work/app",
        r"work\app",
        "~/work",
        "C:",
        "C:relative.txt",
        r"C:relative\a.txt",
        r"CD:\work",
        r"1:\work",
        r"é:\work",
        r" C:\work",
        r"\work\app",
        r"\/server/share",
        r"\\",
        r"\\server",
        r"\\server\",
        r"\\\share\a.txt",
        r"\\server\\a.txt",
        r"\??\C:\work",
    ] {
        assert!(
            !is_absolute(path) && !is_root(path) && !may_be_opened(path),
            "{path}"
        );
    }
    assert_eq!(last_part("work/app"), "app");
    assert_eq!(last_part(""), "");
}
