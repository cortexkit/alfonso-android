//! The recorded lists, as whole pages in a text that a person can read through.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use phone_artifacts::*;

use crate::support::*;

/// Where the recordings are: those of the artifacts here, and those of the reviews at the crate that reads a review.
const FOLDERS: [&str; 4] = [
    "phone-artifacts/fixtures/artifacts-list-v1",
    "phone-artifacts/fixtures/content-list-for-user-v1",
    "phone-notes/fixtures/review-list-v1",
    "phone-notes/fixtures/reviews-v1",
];

/// `pages.txt` has the page of each recorded answer. After a change that is meant, `PHONE_ARTIFACTS_PAGES=write` writes the file anew,
/// and the difference is read like any other code.
#[test]
fn every_recorded_answer_shows_its_page() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = here.parent().expect("the folder of all crates");
    let mut names = Vec::new();
    for folder in FOLDERS {
        for file in fs::read_dir(crates.join(folder)).expect("the folder") {
            let name = file.expect("a file").file_name();
            let name = name.to_str().expect("a name").to_owned();
            // Only the lists of the last folder are lists.
            if name.ends_with(".json")
                && (!folder.ends_with("reviews-v1") || name.starts_with("list-"))
            {
                names.push(format!("{folder}/{name}"));
            }
        }
    }
    names.sort();
    assert_eq!(
        names.len(),
        7 + 14 + 5 + 3,
        "a sample is missing: {names:?}"
    );

    let mut pages = String::new();
    for name in &names {
        let text = fs::read_to_string(crates.join(name)).expect("a file");
        let text = text.replace("\"<served-at>\"", "1700000000000");
        let sample: Value = serde_json::from_str(&text).expect("JSON");
        let sample = sample.get("list").unwrap_or(&sample);
        writeln!(pages, "== {name}\n{}\n", shown(sample)).expect("a text");
    }
    let path = here.join("tests/behaviour/pages.txt");
    if std::env::var("PHONE_ARTIFACTS_PAGES").is_ok_and(|what| what == "write") {
        fs::write(&path, &pages).expect("it can be written");
    }
    let expected = fs::read_to_string(&path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "the page is another one:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// The page of each Fonso in the answer, on a phone that has read nothing before and hears nothing in the other list.
fn shown(sample: &Value) -> String {
    let method = sample["request"]["method"].as_str().expect("a call");
    let operation = match method {
        "artifact.list_for_user" => ARTIFACTS,
        "review.list" | "review.list_for_user" => REVIEWS,
        _ => return format!("{method} is none of the two lists"),
    };
    let reply = &sample["reply"];
    let errors = [&sample["error"], &reply["error"]];
    if let Some(code) = errors.iter().find_map(|its| its["code"].as_str()) {
        let mut phone = Phone::new();
        phone.is_refused(operation, code);
        return format!("refused with {code}: is there {}", phone.page().is_there);
    }
    let its = reply.get("result").unwrap_or(reply);
    let rows = its.get("items").or_else(|| its.get("reviews"));
    let rows = rows.and_then(Value::as_array).expect("rows");
    let mut fonsos: BTreeSet<&str> = rows
        .iter()
        .filter_map(|row| row["agentId"].as_str())
        .collect();
    if fonsos.is_empty() {
        fonsos.insert(JUNIPER);
    }
    let mut lines = Vec::new();
    for fonso in fonsos {
        let mut phone = Phone::starts(None);
        phone.opens(fonso);
        phone.hears(operation, reply);
        match operation {
            REVIEWS => phone.hears(ARTIFACTS, &artifacts_page(&[], None)),
            _ => phone.hears(REVIEWS, &reviews_page(&[], None)),
        }
        let page = phone.page();
        assert_eq!(page.phase, Phase::Read);
        lines.push(format!(
            "{fonso}: {} rows, more: {}",
            page.count, page.has_more
        ));
        for (part, rows) in [("NEW", &page.new_replies), ("RECENT", &page.recent)] {
            for row in rows.iter() {
                lines.push(format!(
                    "{part} {} {:?} at {:?}: {:?}",
                    row.key, row.title, row.at, row.kind
                ));
                lines.push(format!("    {:?}", row.about));
                lines.push(format!("    opens {:?}", row.opens));
                if let Some(why) = row.without_notes {
                    lines.push(format!("    without its notes: {why:?}"));
                }
            }
        }
    }
    lines.join("\n")
}
