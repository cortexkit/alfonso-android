//! One thing stands there once, and what its row says.

use phone_artifacts::*;

use crate::support::*;

#[test]
fn an_artifact_with_a_review_is_that_review_and_waits_with_its_question() {
    let mut phone = Phone::new();
    let mut asks = review_of("rv_beds", 20, "art_beds");
    asks["askId"] = "ask_wait".into();
    phone.does(Event::Questions(vec![
        "ask_wait".into(),
        "ask_other".into(),
    ]));
    phone.reads(
        &[asks],
        &[artifact("art_beds", 10), artifact("art_pond", 5)],
    );
    // It stands above the list, as a question, and so does the artifact that it's about.
    assert_eq!(phone.keys(), (vec![], vec!["artifact:art_pond"]));
    assert_eq!(phone.page().count, 1);

    phone.does(Event::Questions(vec!["ask_other".into()]));
    let both = vec!["review:rv_beds", "artifact:art_pond"];
    assert_eq!(phone.keys(), (vec![], both));
}

/// The computer shows all copies of a file as one row, under the id of the newest. The person has noted something on an older one.
#[test]
fn a_review_of_an_older_copy_is_a_review_of_the_same_thing() {
    let mut phone = Phone::new();
    let mut newest = artifact("art_new", 30);
    newest["title"] = "Garden.png".into();
    newest["copies"] =
        json!([{"artifactId": "art_new"}, {"artifactId": "art_old", "askId": "ask_1"}]);
    let mut review = review_of("rv_old", 20, "art_old");
    review["title"] = Value::Null;
    phone.reads(&[review], &[newest]);
    assert_eq!(phone.keys(), (vec![], vec!["review:rv_old"]));
    let row = phone.row("review:rv_old");
    assert_eq!((&*row.title, row.kind), ("Garden.png", Kind::Picture));
}

#[test]
fn two_reviews_of_one_artifact_are_two_rows_that_open_their_own_notes() {
    let mut phone = Phone::new();
    let mut second = review_of("rv_2", 30, "art_beds");
    second["subject"]["ask"] = "ask_second".into();
    phone.reads(
        &[second, review_of("rv_1", 20, "art_beds")],
        &[artifact("art_beds", 10)],
    );
    assert_eq!(phone.keys(), (vec![], vec!["review:rv_2", "review:rv_1"]));
    for (review, question) in [("rv_1", "ask_beds"), ("rv_2", "ask_second")] {
        let opens = Opens::Review {
            review: review.into(),
            computer: "studio".into(),
            document: Document::Attachment {
                question: question.into(),
                artifact: "art_beds".to_owned(),
            },
        };
        assert_eq!(phone.row(&format!("review:{review}")).opens, opens);
    }
}

#[test]
fn new_replies_go_first_and_the_newest_of_each_part_is_on_top() {
    let mut phone = Phone::new();
    // Its last change was long after it was begun, and that of the other one when the Fonso answered.
    let mut changed = review("rv_changed", 1);
    changed["updatedAtMs"] = 90.into();
    let rows = [
        answered(review("rv_b", 5), 70),
        answered(review("rv_a", 4), 70),
        answered(review("rv_c", 3), 80),
        changed,
    ];
    phone.reads(&rows, &[artifact("art_2", 95), artifact("art_1", 40)]);
    let new = vec!["review:rv_c", "review:rv_a", "review:rv_b"];
    let recent = vec!["artifact:art_2", "review:rv_changed", "artifact:art_1"];
    assert_eq!(phone.keys(), (new, recent));
    assert_eq!(phone.row("review:rv_changed").at, Some(90));
}

#[test]
fn each_row_says_what_it_is_and_what_opens() {
    let mut phone = Phone::new();
    let mut code = review("rv_code", 9);
    code["subject"] =
        json!({"kind": "diff", "repository": "/work/garden/", "base": "a", "head": "b"});
    code["title"] = Value::Null;
    let mut loose = review_of("rv_loose", 8, "art_far");
    loose["subject"] =
        json!({"kind": "artifact", "artifact": "art_far", "mime": "application/pdf"});
    loose["title"] = "Plan".into();
    let mut strange = review("rv_strange", 7);
    strange["subject"] = json!({"kind": "dream"});
    strange["title"] = " \u{202E} ".into();
    let mut file = review("rv_file", 6);
    file["title"] = Value::Null;

    let mut page = artifact("art_page", 5);
    (page["mime"], page["title"]) = ("text/html; charset=utf-8".into(), "Report".into());
    let mut unfinished = page.clone();
    (unfinished["artifact_id"], unfinished["sealed"]) = ("art_half".into(), false.into());
    unfinished["byte_count"] = Value::Null;
    let mut link = artifact("art_link", 4);
    (link["kind"], link["mime"]) = ("link".into(), "text/html".into());
    link["url"] = "https://shop.example.com/seeds?q=1".into();
    let mut script = link.clone();
    (script["artifact_id"], script["url"]) = ("art_script".into(), "javascript:alert(1)".into());
    // What the computer has made for its own use is left out by itself, and a word that nobody knows here is listed.
    let mut unknown = artifact("art_far_away", 3);
    unknown["origin"] = "from_the_moon".into();
    phone.reads(
        &[code, loose, strange, file],
        &[page, unfinished, link, script, unknown],
    );

    let notes = About::Notes { open: 1, all: 2 };
    let of = |key: &str| {
        let row = phone.row(key);
        (&*row.title, row.kind, row.about.clone(), row.without_notes)
    };
    let no_notes = Some(WithoutNotes::CodeChange);
    assert_eq!(
        of("review:rv_code"),
        ("garden", Kind::CodeChange, notes.clone(), no_notes)
    );
    let no_notes = Some(WithoutNotes::NoQuestion);
    assert_eq!(
        of("review:rv_loose"),
        ("Plan", Kind::Pdf, notes.clone(), no_notes)
    );
    let no_notes = Some(WithoutNotes::Unknown);
    assert_eq!(
        of("review:rv_strange"),
        ("rv_strange", Kind::Other, notes.clone(), no_notes)
    );
    assert_eq!(
        of("review:rv_file"),
        ("rv_file.md", Kind::Markdown, notes, None)
    );
    let html = |bytes| About::File {
        short: ShortType::Named("HTML".into()),
        bytes,
    };
    assert_eq!(
        of("artifact:art_page"),
        ("Report", Kind::Text, html(Some(412_000)), None)
    );
    assert_eq!(
        of("artifact:art_half"),
        ("Report", Kind::Text, html(None), None)
    );
    let host = About::Link(Some("shop.example.com".into()));
    assert_eq!(
        of("artifact:art_link"),
        ("art_link.png", Kind::Link, host, None)
    );
    assert_eq!(of("artifact:art_script").2, About::Link(None));
    phone.row("artifact:art_far_away");

    let opens = |key: &str| &phone.row(key).opens;
    assert_eq!(opens("review:rv_code"), &Opens::Nothing);
    assert_eq!(opens("review:rv_strange"), &Opens::Nothing);
    assert!(
        matches!(opens("review:rv_loose"), Opens::Artifact(its) if its.mime.as_deref() == Some("application/pdf"))
    );
    assert!(
        matches!(opens("review:rv_file"), Opens::Review { document: Document::File { path, .. }, .. } if path == "/garden/rv_file.md")
    );
    assert!(
        matches!(opens("artifact:art_page"), Opens::WebPage(its) if its.artifact_is_page == Some(true))
    );
    assert!(
        matches!(opens("artifact:art_half"), Opens::Artifact(its) if its.artifact_is_page == Some(false))
    );
    let web = Opens::Web {
        address: "https://shop.example.com/seeds?q=1".into(),
        misled: None,
    };
    assert_eq!(opens("artifact:art_link"), &web);
    assert_eq!(opens("artifact:art_script"), &Opens::Nothing);
    let listed = |id| phone.rules.listed_artifact_is_page(&"studio".into(), id);
    assert_eq!(listed("art_page"), Some(true));
    assert_eq!(listed("art_half"), Some(false));
    assert_eq!(listed("not-listed"), None);
    assert_eq!(
        phone
            .rules
            .listed_artifact_is_page(&"another".into(), "art_page"),
        None
    );
}

#[test]
fn a_link_artifact_checks_the_title_shown_on_its_row() {
    let mut phone = Phone::new();
    let artifacts = ["example.com", "example.org", "The run"].map(|title| {
        let mut row = artifact(title, 1);
        row["title"] = title.into();
        row["kind"] = "link".into();
        row["url"] = "https://example.org/run".into();
        row
    });
    phone.reads(&[], &artifacts);
    let Opens::Web {
        address,
        misled: Some(warning),
    } = &phone.row("artifact:example.com").opens
    else {
        panic!("title names another site")
    };
    assert_eq!(
        (&**address, &*warning.says, &*warning.leads),
        ("https://example.org/run", "example.com", "example.org")
    );
    for key in ["artifact:example.org", "artifact:The run"] {
        assert!(matches!(
            phone.row(key).opens,
            Opens::Web { misled: None, .. }
        ));
    }
}
