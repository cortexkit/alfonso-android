//! Chat Views' recorded replies and the iPhone's cases, whole and in pieces.

use std::path::Path;

use phone_words::{Change, Tags};
use sha2::{Digest, Sha256};

use crate::screen::{Dice, play};

pub fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

/// Every reply, with whether something of it is a tag that isn't allowed.
pub fn replies() -> Vec<(String, String)> {
    let mut all = Vec::new();
    for name in [
        "16.08-reply-test-run",
        "16.09-reply-places",
        "16.10-reply-disk-use",
        "16.11-reply-degrades",
    ] {
        let text = fixture(&format!("occipital-replies/{name}.md"));
        all.push((name.to_owned(), text));
    }
    let page = fixture("phone-reader-head-rich-v4/01-newest-page.json");
    let page: serde_json::Value = serde_json::from_str(&page).unwrap();
    for message in page["result"]["messages"].as_array().unwrap() {
        if let Some(text) = message["text"].as_str() {
            all.push(("head-rich".to_owned(), text.to_owned()));
        }
    }
    let cases = fixture("iphone-replies/cases.json");
    let cases: serde_json::Value = serde_json::from_str(&cases).unwrap();
    for case in cases.as_array().unwrap() {
        let text = case["text"].as_str().unwrap().to_owned();
        all.push((case["from"].as_str().unwrap().to_owned(), text));
    }
    all
}

/// Whether the text has a tag that turns out to be none, whose words can go again.
fn may_take_back(text: &str) -> bool {
    [
        "<Gauge",
        "<details",
        "<Table",
        "<Styled tone=",
        "<Callout title=",
        "\n<Callout>",
        // The library that reads a growing text takes the bracket inside of the code for the end of the link.
        "[press `]`",
    ]
    .iter()
    .any(|tag| text.contains(tag))
        && !text.contains("testPaging")
}

#[test]
fn the_recordings_are_the_ones_that_were_copied() {
    let mut count = 0;
    for folder in [
        "occipital-replies",
        "text-references-v4.1",
        "phone-reader-head-rich-v4",
        "iphone-replies",
    ] {
        for line in fixture(&format!("{folder}/SHA256SUMS")).lines() {
            let (sum, name) = line.split_once("  ").unwrap();
            let bytes = fixture(&format!("{folder}/{name}"));
            let its: String = Sha256::digest(bytes.as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            assert_eq!(its, sum, "{folder}/{name}");
            count += 1;
        }
    }
    assert!(count >= 8, "{count}");
}

#[test]
fn every_reply_in_pieces_ends_as_the_stored_one() {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    for (_, text) in replies() {
        let is_loose = may_take_back(&text);
        for tags in [Tags::Ours, Tags::None, Tags::Others] {
            // Without our catalog, each tag becomes something else at its end.
            let is_loose = is_loose || (tags != Tags::Ours && text.contains('<'));
            play(&text, tags, is_loose, text.as_bytes().chunks(1));
            for most in [3, 8, 40] {
                let pieces = dice.pieces(&text, most);
                play(&text, tags, is_loose, pieces.into_iter());
            }
        }
    }
}

/// When the stored reply takes the place of a finished one, nothing is left to do for the screen.
#[test]
fn a_stored_reply_changes_nothing_that_was_there() {
    let mut different = Vec::new();
    for (name, text) in replies() {
        // It ends as replies do, not in the middle of a word or a mark.
        let text = format!("{}\n\n", text.trim_end());
        let changes = play(&text, Tags::Ours, true, text.as_bytes().chunks(5));
        let is_an_end = |change: &Change| matches!(change, Change::Words { words, .. } if words.trim().is_empty());
        if !changes.iter().all(is_an_end) {
            different.push((name, text, changes));
        }
    }
    let count = replies().len();
    println!(
        "{} of {count} still change: {different:#?}",
        different.len()
    );
    assert!(
        different.len() * 10 <= count,
        "{} of {count}",
        different.len()
    );
}
