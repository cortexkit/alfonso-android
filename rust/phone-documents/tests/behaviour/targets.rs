//! What a link leads to.

use phone_documents::{Target, links};

fn file(path: &str, line: Option<u64>) -> Target {
    Target::File {
        path: path.into(),
        line,
    }
}

fn web(address: &str) -> Target {
    Target::Web {
        address: address.into(),
        misled: None,
    }
}

/// Where the only link of this text leads.
fn only(text: &str) -> Target {
    let found = links(text);
    assert_eq!(found.len(), 1, "{text}");
    found[0].target.clone()
}

#[test]
fn an_address_alone_says_where_it_leads() {
    let art = "art_12ab34cd";
    for (address, target) in [
        (
            "https://example.com/a?b=c#d",
            web("https://example.com/a?b=c#d"),
        ),
        ("HTTPS://example.com", web("https://example.com")),
        ("http://localhost:8080/", web("http://localhost:8080/")),
        ("/work/plan.md", file("/work/plan.md", None)),
        ("/work/walk.py:21", file("/work/walk.py", Some(21))),
        ("/work/walk.py:21:4", file("/work/walk.py", Some(21))),
        ("/work/walk.py:0", file("/work/walk.py", None)),
        ("/work/a:b.txt", file("/work/a:b.txt", None)),
        ("/work/walk.py:", file("/work/walk.py:", None)),
        (
            "/work/two%20words.rs:12",
            file("/work/two words.rs", Some(12)),
        ),
        ("/work/100%.txt", file("/work/100%.txt", None)),
        ("/work/caf%C3%A9.txt", file("/work/café.txt", None)),
        // More lines than any file has.
        (
            "/work/x.rs:99999999999999999999999",
            file("/work/x.rs", None),
        ),
        (
            art,
            Target::Artifact {
                id: art.into(),
                words: None,
            },
        ),
        ("ask_1234abcd", Target::Question("ask_1234abcd".into())),
    ] {
        assert_eq!(Target::of(address), target, "{address}");
    }
}

#[test]
fn everything_else_leads_nowhere() {
    let long = format!("/{}", "a".repeat(5_000));
    for address in [
        "",
        " ",
        "/",
        "//example.com/x",
        "plan.md",
        "./plan.md",
        "../plan.md",
        "~/plan.md",
        "file:///etc/hosts",
        "javascript:alert(1)",
        "intent://x#Intent;end",
        "content://x/y",
        "data:text/html,x",
        "tel:112",
        "mailto:ada@example.com",
        "market://details?id=x",
        "https:",
        "https://",
        "https:///x",
        "https://:80/",
        "https:example.com",
        "https://ada@/x",
        "https://good.example\\@bad.example/",
        "https://exa mple.com",
        "https://example.com/\u{202E}gpj.exe",
        "https://example.com/\u{200B}",
        "https://example.com/\nx",
        "/work/a%0Ab",
        "/work/a%00b",
        "/work/%FF",
        "art_",
        "art_12",
        "art_XYZ12345",
        "art_12ab34cd/../x",
        "ask_1234abcdx",
        "wrk_12ab34cd",
        &long,
    ] {
        assert_eq!(Target::of(address), Target::Nothing, "{address:?}");
    }
}

/// The path goes to the computer as it was written, whichever slashes it has.
#[test]
fn a_path_of_a_computer_with_windows_leads_to_a_file() {
    for (address, target) in [
        (
            r"C:\Users\zoe\report.txt",
            file(r"C:\Users\zoe\report.txt", None),
        ),
        ("c:/work/app", file("c:/work/app", None)),
        (
            r"C:\Users\zoe\report.txt:12",
            file(r"C:\Users\zoe\report.txt", Some(12)),
        ),
        (
            r"C:\Users\zoe\report.txt:12:4",
            file(r"C:\Users\zoe\report.txt", Some(12)),
        ),
        (r"C:\two%20words.txt", file(r"C:\two words.txt", None)),
        ("C:%5Cwork%5Ca.txt", file(r"C:\work\a.txt", None)),
        // As in the address of a file.
        (
            "/C:/Users/zoe/report.txt:3",
            file("C:/Users/zoe/report.txt", Some(3)),
        ),
        (
            r"\\wsl$\Ubuntu\home\zoe\a.rs:7",
            file(r"\\wsl$\Ubuntu\home\zoe\a.rs", Some(7)),
        ),
        (
            r"\\WSL.localhost\Ubuntu\a.rs",
            file(r"\\WSL.localhost\Ubuntu\a.rs", None),
        ),
    ] {
        assert_eq!(Target::of(address), target, "{address}");
    }
    for address in [
        "C:",
        r"C:\",
        r"C:\:12",
        "/C:/",
        "C:relative.txt",
        "C:relative.txt:12",
        "CD:/work/a.txt",
        r"\work\a.txt",
        r"C:\work\a%0Ab.txt",
        r"\\wsl$\Ubuntu",
    ] {
        assert_eq!(Target::of(address), Target::Nothing, "{address}");
    }
    let link = r"[the report](C:\Users\zoe\report.txt:12)";
    assert_eq!(only(link), file(r"C:\Users\zoe\report.txt", Some(12)));
}

/// Windows signs the person in at the server whose file somebody opens. The phone asks about links by itself, so a word in a
/// chat would be enough to have that done at a stranger's server.
#[test]
fn nothing_on_a_server_is_a_link() {
    for address in [
        r"\\server\share\folder\a.txt",
        r"\\server\share\folder\a.txt:12",
        r"\\192.0.2.7\share\a.txt",
        r"\\server@80\share\a.txt",
        r"\\?\C:\work\a.txt",
        r"\\?\UNC\server\share\a.txt",
        r"\\.\UNC\server\share\a.txt",
        r"\??\UNC\server\share\a.txt",
        "/??/UNC/server/share/a.txt",
        r"\\wsl$.example.com\share\a.txt",
        r"\\wsl$\..\server\share\a.txt",
        "//server/share/a.txt",
        r"/\server\share\a.txt",
        r"\/server/share/a.txt",
        // Only the decoding brings them out.
        "%5C%5Cserver%5Cshare%5Ca.txt",
        r"%5c\server\share\a.txt",
        "/%2Fserver/share/a.txt",
        "/%5Cserver/share/a.txt",
        "%2F%2Fserver/share/a.txt",
        "/%2F/server/share/a.txt",
        // Addresses of files, with a host and without.
        "file://server/share/a.txt",
        "file:////server/share/a.txt",
        "file:///C:/work/a.txt",
    ] {
        assert_eq!(Target::of(address), Target::Nothing, "{address}");
    }
    assert_eq!(only(r"[a](\\\\server\\share\\a.txt)"), Target::Nothing);
    assert_eq!(only(r"[a](\\server\share\a.txt)"), Target::Nothing);
}

/// The words never change where a link leads. They only add what to say before opening when they name another site.
#[test]
fn the_words_of_a_link_decide_nothing_about_where_it_leads() {
    let Target::Web { address, misled } = only("[https://good.example](https://bad.example/x)")
    else {
        panic!("a web link")
    };
    assert_eq!(&*address, "https://bad.example/x");
    assert!(misled.is_some(), "the words name another site");
    assert_eq!(
        only("[/etc/passwd](https://example.com)"),
        web("https://example.com")
    );
    assert_eq!(only("[https://example.com](relative/x)"), Target::Nothing);
}

#[test]
fn links_are_found_where_markdown_has_them() {
    assert_eq!(
        only("a [**plan**](/w/plan.md:3), done"),
        file("/w/plan.md", Some(3))
    );
    assert_eq!(
        only("[two words](</w/two words.md:3>)"),
        file("/w/two words.md", Some(3))
    );
    assert_eq!(
        only("[x](/w/a_(b).md \"a title\")"),
        file("/w/a_(b).md", None)
    );
    assert_eq!(
        only("<https://example.com/x>"),
        web("https://example.com/x")
    );
    assert_eq!(
        only("[the plan][p]\n\n[p]: /w/plan.md"),
        file("/w/plan.md", None)
    );
    assert_eq!(only("![a chart](/w/chart.png)"), file("/w/chart.png", None));
    assert_eq!(
        only("[![a chart](/w/chart.png)](https://example.com)"),
        web("https://example.com")
    );
    assert_eq!(
        only("| a | b |\n|---|---|\n| [x](/w/x) | 2 |"),
        file("/w/x", None)
    );
    assert_eq!(only("- one\n- > [x](/w/x)"), file("/w/x", None));
    assert_eq!(only("<ada@example.com>"), Target::Nothing);
    for none in [
        "`[x](/w/x)`",
        "```\n[x](/w/x)\n```",
        "    [x](/w/x)",
        "[x] (/w/x)",
        "[x](/w/two words)",
        "\\[x](/w/x)",
        "/w/x and https://example.com",
    ] {
        assert_eq!(links(none), [], "{none}");
    }
}

/// A display tag would be the beginning of HTML to Markdown, and the links behind it would be lost.
#[test]
fn display_tags_hide_no_links() {
    for text in [
        "<Card title=\"Plan\">\n[x](/w/x)\n</Card>",
        "<Card>\n- [x](/w/x)\n</Card>",
        "- <Badge tone=\"success\">done</Badge> [x](/w/x)",
        "</Card>\n[x](/w/x)",
        "Passed. <Badge>1</Badge> [x](/w/x)",
    ] {
        assert_eq!(only(text), file("/w/x", None), "{text}");
    }
    // What only begins like one is left alone.
    assert_eq!(
        only("<HTTPS://example.com/X>"),
        web("https://example.com/X")
    );
    assert_eq!(
        only("[x](\n</Users/ada/a b.md>)"),
        file("/Users/ada/a b.md", None)
    );
    assert_eq!(links("```\n<Card>\n[x](/w/x)\n```"), []);
}

#[test]
fn the_place_of_a_link_is_the_one_in_the_text() {
    let text = "<Card>\n„Grüße“ [ä](/w/ä) und [b](/w/b)\n</Card>";
    let found = links(text);
    let parts: Vec<_> = found.iter().map(|link| &text[link.at.clone()]).collect();
    assert_eq!(parts, ["[ä](/w/ä)", "[b](/w/b)"]);
}

#[test]
fn five_hundred_paths_are_five_hundred_links() {
    let text: String = (0..500)
        .map(|n| format!("[f{n}](/w/f{n}.rs:{n}) "))
        .collect();
    let found = links(&text);
    assert_eq!(found.len(), 500);
    assert_eq!(found[499].target, file("/w/f499.rs", Some(499)));
}

/// Whatever a text holds, reading it ends, and each place is one in the text.
#[test]
fn any_text_can_be_read() {
    const PARTS: [&str; 18] = [
        "[",
        "](",
        ")",
        "<",
        ">",
        "![",
        "/w/ä",
        "art_12ab34cd",
        "`",
        "\n",
        "\n\n",
        "- ",
        "<Card>",
        "</Card>",
        "%20",
        "https://a.b",
        "[a]: ",
        "é",
    ];
    let mut random = crate::support::Random::new(5);
    for _ in 0..3_000 {
        let text: String = (0..30).map(|_| random.one_of(&PARTS)).collect();
        for link in links(&text) {
            assert!(text.get(link.at.clone()).is_some(), "{text:?}");
        }
    }
    for part in PARTS {
        links(&part.repeat(3_000));
    }
}
