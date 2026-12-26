//! A `cache.db` of this version, with at least one line of every kind. It shows that a file that another build has written is read as it
//! was meant. Another version of the app begins a new file, so there's never more than this one.

use std::fs;
use std::path::{Path, PathBuf};

use phone_store::{CacheStart, KeptCardView, KeptChat, KeptOfFeature, KeptReview, Opened, sort};
use phone_views::{BoardSeen, KeptBoard, KeptRoom, Part, SavedMemory, StoreAction};

use crate::support::*;

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files/cache-1.db")
}

fn chat() -> KeptChat {
    KeptChat {
        page: "ada".into(),
        harness: "opencode2".into(),
        session: "ses_1".into(),
        computer: Some("studio".into()),
    }
}

fn view() -> KeptCardView {
    KeptCardView {
        pin: "tp1:bash:1".into(),
        revision: 3,
        row: Some("sha256:row".into()),
        page: None,
    }
}

fn review() -> KeptReview {
    KeptReview {
        review: "rv_1".into(),
        document: "plan".into(),
        computer: "studio".into(),
        record: b"a review".to_vec(),
    }
}

fn of_a_feature() -> KeptOfFeature {
    KeptOfFeature {
        feature: "shells".into(),
        key: "a".into(),
        computer: Some("studio".into()),
        value: b"a value".to_vec(),
    }
}

fn memory() -> SavedMemory {
    SavedMemory {
        holders: vec![phone_merge::SavedHolder {
            fonso: "ada".into(),
            computer: "studio".into(),
            epoch: 2,
        }],
        ..SavedMemory::default()
    }
}

fn fill(store: &Opened) {
    let cache = &store.cache;
    let (_, lists) = sort(vec![
        StoreAction::Part {
            computer: "studio".into(),
            part: Part::Names,
            body: "names".into(),
        },
        StoreAction::LastAnswer {
            computer: "studio".into(),
            at: 5,
        },
        StoreAction::Memory(memory()),
        StoreAction::Board(KeptBoard {
            computer: "studio".into(),
            fonso: "ada".into(),
            version: Some("v1".into()),
            body: "a board".into(),
            seen: BoardSeen {
                at: 5,
                row: Some(4),
                used: 1,
            },
        }),
        StoreAction::Room(KeptRoom {
            computer: "studio".into(),
            room: "rm_1".into(),
            body: b"a room"[..].into(),
            used: 1,
        }),
    ]);
    cache.write(&lists).unwrap();
    cache.keep_review(&review()).unwrap();
    let permissions = [("studio".into(), b"a list".to_vec())];
    cache.keep_permissions(&permissions).unwrap();
    cache.keep_document_note("plan.md", b"a note").unwrap();
    cache.keep_run_fully(b"pages").unwrap();
    cache.keep_genome("aa", b"a genome").unwrap();
    cache.keep_color("aa", [1, 2, 3]).unwrap();
    cache.keep_chat(&chat(), b"a chat").unwrap();
    cache.keep_for_a_feature(&of_a_feature(), 100).unwrap();
    cache.keep_card_view(&view(), b"a view").unwrap();
    cache
        .keep_card_template("sha256:row", b"a template")
        .unwrap();
}

/// Run it by hand when the tables have changed, after deleting the old sample:
/// `cargo test -p phone-store -- --ignored make_the_sample_of_the_cache`
#[test]
#[ignore = "writes a file into the repository"]
fn make_the_sample_of_the_cache() {
    assert!(!sample().exists(), "delete the old one first");
    let folder = Folder::new();
    let store = folder.open();
    fill(&store);
    store.cache.shorten().unwrap();
    drop(store);
    let connection = folder.sqlite("cache.db");
    connection
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .unwrap();
    drop(connection);
    fs::copy(folder.file("cache.db"), sample()).unwrap();
}

fn with_the_sample() -> Folder {
    let folder = Folder::new();
    fs::copy(sample(), folder.file("cache.db")).unwrap();
    folder
}

#[test]
fn the_sample_has_the_tables_of_this_version_and_a_line_in_each() {
    let tables = |folder: &Folder| -> Vec<(String, String)> {
        let connection = folder.sqlite("cache.db");
        let query = "SELECT name, sql FROM sqlite_schema WHERE type = 'table' ORDER BY name";
        let mut statement = connection.prepare(query).unwrap();
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
        rows.unwrap().map(Result::unwrap).collect()
    };
    let (sample, new) = (with_the_sample(), Folder::new());
    drop(new.open());
    let all = tables(&sample);
    assert_eq!(all, tables(&new), "make the sample anew");
    assert!(all.len() > 14);
    let connection = sample.sqlite("cache.db");
    for (name, _) in all {
        let query = format!("SELECT EXISTS (SELECT 1 FROM \"{name}\")");
        let has_a_line: bool = connection.query_row(&query, [], |row| row.get(0)).unwrap();
        assert!(has_a_line, "{name} is empty");
    }
}

#[test]
fn the_sample_opens_with_everything_in_it() {
    let store = with_the_sample().open();
    assert_eq!(store.cache_start, CacheStart::Kept);
    assert_eq!(store.saved.memory, memory());
    // The names, the board and the room.
    assert_eq!(store.restored.len(), 3);
    assert_eq!(store.chats, [chat()]);
    assert_eq!(store.cards.views, [view()]);
    assert_eq!(store.cards.templates, ["sha256:row"]);
    assert_eq!(store.genomes.len(), 1);
    assert_eq!(store.genomes[0].color, Some([1, 2, 3]));
    let cache = &store.cache;
    assert_eq!(cache.genome("aa"), Ok(Some(b"a genome".to_vec())));
    let kept = cache.chat("ada", "opencode2", "ses_1").unwrap();
    assert_eq!(kept, Some((Some("studio".into()), b"a chat".to_vec())));
    assert_eq!(cache.review("rv_1"), Ok(Some(review())));
    let permissions = vec![("studio".into(), b"a list".to_vec())];
    assert_eq!(cache.permissions(), Ok(permissions));
    let notes = vec![("plan.md".to_owned(), b"a note".to_vec())];
    assert_eq!(cache.document_notes(), Ok(notes));
    assert_eq!(cache.run_fully(), Ok(b"pages".to_vec()));
    let of_the_feature = cache.kept_for_a_feature("shells", "a").unwrap();
    assert_eq!(of_the_feature, Some(b"a value".to_vec()));
    let bytes = cache.card_bytes(&["tp1:bash:1"], &["sha256:row"]).unwrap();
    assert_eq!(bytes.views[0].1, b"a view");
    assert_eq!(bytes.templates[0].1, b"a template");
}
