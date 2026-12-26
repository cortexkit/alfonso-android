//! What a computer sends, also when it's broken, too long, or from a newer version.

use phone_notices::{LeadsTo, Who};

use crate::support::*;

fn shown(row: Value) -> Row {
    let phone = Phone::with_pages(&[page(&[row], None)]);
    Row::clone(&phone.page().rows[0])
}

#[test]
fn a_row_that_lacks_something_is_left_out_and_the_others_stand() {
    let without = |name: &str| {
        let mut row = notice(5);
        row.as_object_mut().unwrap().remove(name);
        row
    };
    let rows = [
        notice(9),
        without("id"),
        without("title"),
        without("state"),
        without("updatedAt"),
        json!("no object"),
        with(notice(4), json!({"title": "  "})),
        with(
            notice(3),
            json!({"senderKind": null, "severity": 5, "new": {"a": 1}, "body": 7}),
        ),
        // The same one twice.
        notice(9),
    ];
    let phone = Phone::with_pages(&[page(&rows, None)]);
    assert_eq!(phone.rows(), [(0, 9), (0, 3)]);
}

#[test]
fn what_is_no_page_is_a_failure_and_the_last_one_stays() {
    let mut phone = Phone::with_pages(&[page_of(&[1], None)]);
    for body in [
        "",
        "[]",
        "{}",
        r#"{"notices": 5}"#,
        r#"{"result": {"ok": true}}"#,
    ] {
        phone.waits(60 * SECOND);
        let id = phone.takes(0, &json!({}));
        let unexpected = phone
            .notices
            .heard(id, Came::Answer(body.as_bytes()), phone.now);
        phone.goes_on();
        assert!(unexpected.is_some(), "{body}");
        assert_eq!(phone.rows(), [(0, 1)]);
        assert_eq!(phone.page().unread_from.len(), 1);
        phone.waits(5 * SECOND);
        phone.reads(0, &page_of(&[1], None));
    }
}

#[test]
fn texts_are_cut_and_never_dropped() {
    let row = with(
        notice(1),
        json!({"title": "é".repeat(1_500), "body": "ä".repeat(30_000), "attachments": vec![json!({"path": "a.md"}); 30]}),
    );
    let mut phone = Phone::with_pages(&[page(&[row], None)]);
    phone.does(Does::Open(one(0, 1)));
    let Some(Opened::Here(full)) = phone.page().open else {
        panic!("it's open");
    };
    let count = |text: &Option<std::sync::Arc<str>>| text.as_ref().unwrap().chars().count();
    // The last one says that something is missing.
    assert_eq!((count(&full.row.title), count(&full.body)), (1_001, 20_001));
    assert_eq!(full.row.attachments.len(), 20);
    let rows: Vec<Value> = (1..=250).rev().map(notice).collect();
    let phone = Phone::with_pages(&[page(&rows, None)]);
    assert_eq!(phone.rows().len(), 200);
}

#[test]
fn the_list_has_the_body_as_one_paragraph_and_the_open_notice_all_of_it() {
    let row = with(
        notice(1),
        json!({"body": "One.\r\n\r\n  Two.\nThree.\u{202e}"}),
    );
    assert_eq!(shown(row.clone()).text.as_deref(), Some("One. Two. Three."));
    let mut phone = Phone::with_pages(&[page(&[row], None)]);
    phone.does(Does::Open(one(0, 1)));
    let Some(Opened::Here(full)) = phone.page().open else {
        panic!("it's open");
    };
    assert_eq!(full.body.as_deref(), Some("One.\n\n  Two.\nThree."));
}

#[test]
fn a_sentence_that_was_said_has_no_title_beside_its_body() {
    let said = json!({"message": {"callKey": "a"}, "body": "The review is done."});
    let row = shown(with(notice(1), said));
    assert_eq!((row.title, row.is_said), (None, true));
    let row = shown(with(notice(1), json!({"message": {}})));
    assert_eq!(row.title.as_deref(), Some("notice 1"));
}

#[test]
fn a_notice_says_who_has_sent_it() {
    let who = |more: Value| shown(with(notice(1), more)).who;
    let name = || "Moss".into();
    let fonso = Who::Fonso {
        id: "moss".into(),
        name: name(),
    };
    assert_eq!(who(json!({})), fonso);
    let about = |about: Option<&str>| Who::Automation {
        name: name(),
        about: about.map(Into::into),
    };
    assert_eq!(who(json!({"senderKind": "flow"})), about(None));
    assert_eq!(
        who(json!({"senderKind": "flow", "subjectAgentId": "ivy"})),
        about(Some("ivy"))
    );
    assert_eq!(
        who(json!({"senderKind": "system", "senderName": "system"})),
        Who::App
    );
    for kind in ["module", "something new"] {
        assert_eq!(
            who(json!({ "senderKind": kind })),
            Who::Other { name: name() }
        );
    }
}

#[test]
fn an_attachment_has_a_title_that_a_person_can_read() {
    let table = [
        (
            json!({"url": "https://example.com/a", "title": "The plan"}),
            Some("The plan"),
        ),
        (
            json!({"url": "https://example.com/a", "title": "https://example.com/a"}),
            Some("example.com"),
        ),
        (
            json!({"url": "https://example.com/a", "title": " "}),
            Some("example.com"),
        ),
        (json!({"path": "/home/ada/plan.md"}), Some("plan.md")),
        (
            json!({"path": "/home/ada/plan.md", "title": "/home/ada/plan.md"}),
            Some("plan.md"),
        ),
        (
            json!({"path": "/home/ada/plan.md", "title": "C:\\plan.md"}),
            Some("plan.md"),
        ),
        (json!({"path": "..", "title": "./x"}), None),
        (json!({"artifact_id": "art_01", "title": "art_02"}), None),
        (
            json!({"artifact_id": "art_01", "title": "Sketch"}),
            Some("Sketch"),
        ),
        (json!({"url": "javascript:alert(1)"}), None),
    ];
    let (files, titles): (Vec<Value>, Vec<_>) = table.into_iter().unzip();
    let row = shown(with(notice(1), json!({ "attachments": files })));
    let shown: Vec<_> = row
        .attachments
        .iter()
        .map(|its| its.title.as_deref())
        .collect();
    assert_eq!(shown, titles);
    assert_eq!(row.attachments[9].leads, LeadsTo::Nowhere);
}

#[test]
fn an_attachment_leads_to_one_thing_at_the_computer_of_the_notice() {
    let files = json!([
        {"url": "https://example.com/", "mime": "text/html"},
        {"path": "plan.md"},
        {"artifact_id": "art_01"},
        {},
        {"url": "https://example.com/", "path": "a"},
        "https://example.com/",
        {"path": " "},
    ]);
    let row = shown(with(notice(1), json!({ "attachments": files })));
    let leads: Vec<LeadsTo> = row
        .attachments
        .iter()
        .map(|its| its.leads.clone())
        .collect();
    let expected = [
        LeadsTo::Web("https://example.com/".into()),
        LeadsTo::File {
            computer: key(0),
            fonso: Some("moss".into()),
            path: "plan.md".into(),
        },
        LeadsTo::Artifact {
            computer: key(0),
            id: "art_01".into(),
        },
    ];
    assert_eq!(leads, expected);
    assert_eq!(row.attachments[0].mime.as_deref(), Some("text/html"));
}
