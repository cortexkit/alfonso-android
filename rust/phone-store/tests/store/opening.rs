//! Who gets in, and what is there after a start.

use std::collections::BTreeSet;
use std::fs;

use phone_store::{AnswerPhotos, CacheStart, Counter, Error, Opening, Reason, open, sort};
use phone_views::{BellOrder, FilterValue, StoreAction};

use crate::support::*;

#[test]
fn a_new_folder_begins_with_nothing() {
    let folder = Folder::new();
    let store = folder.open();
    assert_eq!(store.saved, phone_views::Saved::default());
    assert_eq!(store.restored, []);
    assert_eq!(store.put_aside, None);
    assert_eq!(store.cache_start, CacheStart::First);
}

#[test]
fn a_second_store_on_the_same_folder_is_refused_while_any_part_of_the_first_is_there() {
    let folder = Folder::new();
    let store = folder.open();
    assert_eq!(folder.try_open().err(), Some(Error::InUse));

    // The same folder by another way.
    let link = folder.file("link");
    std::os::unix::fs::symlink(folder.path(), &link).unwrap();
    assert_eq!(open_at(&link).err(), Some(Error::InUse));

    let (sent, cache) = (store.sent, store.cache);
    drop(cache);
    assert_eq!(folder.try_open().err(), Some(Error::InUse));
    drop(sent);
    let (sent, cache) = {
        let store = folder.open();
        (store.sent, store.cache)
    };
    drop(sent);
    assert_eq!(folder.try_open().err(), Some(Error::InUse));
    drop(cache);
    folder.open();
}

#[test]
fn the_choices_of_the_person_are_there_after_a_start_and_are_kept_in_sent_db() {
    let folder = Folder::new();
    let store = folder.open();
    let (sent, cache) = sort(vec![
        StoreAction::Dock {
            order: vec!["bo".into(), "ada".into(), "cy".into()],
            chosen: Some("ada".into()),
        },
        StoreAction::BellOrder(BellOrder::NewestFirst),
        StoreAction::DockFilter(filter()),
    ]);
    assert!(cache.is_empty());
    store.sent.write_settings(&sent).unwrap();
    drop(store);

    let store = open(Opening {
        folder: folder.path(),
        app_version: "another",
        fresh_cache: true,
    })
    .unwrap();
    assert_eq!(
        store.saved.dock,
        ["bo", "ada", "cy"].map(phone_views::FonsoId::from)
    );
    assert_eq!(store.saved.chosen, Some("ada".into()));
    assert_eq!(store.saved.bell_order, BellOrder::NewestFirst);
    assert_eq!(store.saved.filter, filter());

    let (sent, _) = sort(vec![
        StoreAction::Dock {
            order: vec!["cy".into()],
            chosen: None,
        },
        StoreAction::DockFilter(BTreeSet::new()),
    ]);
    store.sent.write_settings(&sent).unwrap();
    drop(store);
    let store = folder.open();
    assert_eq!(store.saved.dock, ["cy".into()]);
    assert_eq!(store.saved.chosen, None);
    assert_eq!(store.saved.bell_order, BellOrder::NewestFirst);
    assert_eq!(store.saved.filter, BTreeSet::new());
}

/// One value of each kind, with signs that a text around them could take for its own.
fn filter() -> BTreeSet<FilterValue> {
    [
        FilterValue::Workspace("ws-1".into()),
        FilterValue::Program("opencode".into()),
        FilterValue::Label("\"To do\", soon".into()),
        FilterValue::Computer("studio".into()),
        FilterValue::Project("pj-atlas".into()),
    ]
    .into()
}

#[test]
fn a_number_is_never_given_out_twice() {
    let folder = Folder::new();
    let mut last = 0;
    for _ in 0..3 {
        let store = folder.open();
        for _ in 0..1_500 {
            let number = store.sent.next_number(Counter::Changes).unwrap();
            assert!(number > last);
            last = number;
        }
    }
    // The two rows of numbers have nothing to do with each other.
    assert_eq!(folder.open().sent.next_number(Counter::Catalogs), Ok(1));
}

#[test]
fn the_identity_stays_with_the_file() {
    let folder = Folder::new();
    let identity = folder.open().sent.identity();
    assert_eq!(folder.open().sent.identity(), identity);
    assert_ne!(Folder::new().open().sent.identity(), identity);
}

#[test]
fn a_damaged_sent_db_is_put_aside_as_it_is_and_a_new_one_begins() {
    let folder = Folder::new();
    let identity = folder.open().sent.identity();
    for number in 1..=2 {
        let broken = format!("no database, try {number}");
        fs::write(folder.file("sent.db"), &broken).unwrap();
        let store = folder.open();
        let aside = store.put_aside.unwrap();
        assert_eq!(aside.reason, Reason::Damaged);
        assert_eq!(fs::read_to_string(&aside.path).unwrap(), broken);
        assert_ne!(store.sent.identity(), identity);
    }
    assert_eq!(
        folder.names("sent-aside"),
        ["sent-aside-1.db", "sent-aside-2.db"]
    );
}

/// `cortexkit-store` refuses to open anything beside a folder of this name. That says nothing about the file.
#[test]
fn a_refusal_of_the_library_puts_nothing_aside() {
    let folder = Folder::new();
    let identity = folder.open().sent.identity();
    fs::create_dir(folder.file("removals")).unwrap();
    assert!(matches!(folder.try_open(), Err(Error::System(_))));
    assert_eq!(folder.names("sent-aside"), [""; 0]);
    fs::remove_dir(folder.file("removals")).unwrap();
    assert_eq!(folder.open().sent.identity(), identity);
}

#[test]
fn a_good_file_that_is_not_ours_is_put_aside_as_foreign() {
    let of_another_app = |folder: &Folder| {
        folder
            .sqlite("sent.db")
            .execute_batch("CREATE TABLE songs (title TEXT); INSERT INTO songs VALUES ('la')")
            .unwrap();
    };
    let of_another_module = |folder: &Folder| {
        drop(folder.open());
        folder
            .sqlite("sent.db")
            .execute("UPDATE cortexkit_owner SET module_id = 'other'", [])
            .unwrap();
    };
    let our_own_cache = |folder: &Folder| {
        drop(folder.open());
        fs::rename(folder.file("cache.db"), folder.file("sent.db")).unwrap();
    };
    for make in [of_another_app, of_another_module, our_own_cache] {
        let folder = Folder::new();
        make(&folder);
        let store = folder.open();
        assert_eq!(store.put_aside.unwrap().reason, Reason::Foreign);
        assert!(folder.file("sent-aside-1.db").exists());
    }
}

/// SQLite brings the log into the file while it closes it, even when the file is damaged. Where the words are doesn't
/// matter as long as they are with the file that was put aside.
#[test]
fn what_is_only_in_the_log_is_put_aside_with_the_file() {
    let (running, folder) = (Folder::new(), Folder::new());
    let store = running.open();
    store.sent.shorten().unwrap();
    let words = draft("the last words before the crash");
    (store.sent)
        .save_draft(&field("ada"), &"studio".into(), &words)
        .unwrap();
    let mut file = fs::read(running.file("sent.db")).unwrap();
    // All but the first block, so that it's still a database.
    file[4096..].fill(0xAB);
    fs::write(folder.file("sent.db"), file).unwrap();
    fs::copy(running.file("sent.db-wal"), folder.file("sent.db-wal")).unwrap();

    let store = folder.open();
    assert_eq!(store.put_aside.as_ref().unwrap().reason, Reason::Damaged);
    assert_eq!(store.sent.draft(&field("ada")), Ok(None));
    let found = folder.names("sent-aside").iter().any(|name| {
        let bytes = fs::read(folder.file(name)).unwrap();
        (bytes.windows(words.text.len())).any(|part| part == words.text.as_bytes())
    });
    assert!(found);
}

/// The app has ended after the damaged file got its new name, and SQLite hadn't brought the log into that file before.
/// Nothing in a log says which file it belongs to, so beside the new file SQLite would write it into that one.
#[test]
fn a_log_that_was_left_behind_follows_its_file_and_not_the_new_one() {
    let (running, folder) = (Folder::new(), Folder::new());
    let store = running.open();
    store.sent.shorten().unwrap();
    (store.sent)
        .save_draft(&field("ada"), &"studio".into(), &draft("before the crash"))
        .unwrap();
    let log = fs::read(running.file("sent.db-wal")).unwrap();

    fs::write(folder.file("sent.db"), "no database").unwrap();
    drop(folder.open());
    fs::rename(folder.file("sent.db"), folder.file("sent-next.db")).unwrap();
    fs::write(folder.file("sent.db-wal"), &log).unwrap();

    for _ in 0..2 {
        let store = folder.open();
        let aside = store.put_aside.unwrap();
        assert!(aside.path.ends_with("sent-aside-1.db"));
        assert_eq!(store.sent.draft(&field("ada")), Ok(None));
    }
    assert!(fs::read(folder.file("sent-aside-1.db-wal")).unwrap() == log);
}

#[test]
fn a_log_without_its_file_changes_nothing_in_a_new_file() {
    let folder = Folder::new();
    let store = folder.open();
    let old = store.sent.identity();
    let log = fs::read(folder.file("sent.db-wal")).unwrap();
    assert!(!log.is_empty());
    drop(store);
    fs::remove_file(folder.file("sent.db")).unwrap();
    fs::write(folder.file("sent.db-wal"), log).unwrap();
    let store = folder.open();
    assert_eq!(store.put_aside, None);
    assert_ne!(store.sent.identity(), old);
}

#[test]
fn every_start_tells_of_a_file_that_was_put_aside_until_the_person_has_read_it() {
    let folder = Folder::new();
    drop(folder.open());
    let broken = "no database";
    fs::write(folder.file("sent.db"), broken).unwrap();
    let first = folder.open().put_aside.unwrap();
    for _ in 0..2 {
        assert_eq!(folder.open().put_aside.as_ref(), Some(&first));
    }

    // The newest counts, whatever has happened to it.
    let (sent, second) = folder.open().sent.put_aside_without_key().unwrap();
    assert_ne!(second.path, first.path);
    drop(sent);
    assert_eq!(folder.open().put_aside, Some(second));
    fs::write(folder.file("sent.db"), broken).unwrap();
    let store = folder.open();
    let third = store.put_aside.unwrap();
    assert_eq!(third.reason, Reason::Damaged);
    assert_eq!(third.path.file_name().unwrap(), "sent-aside-3.db");

    store.sent.forget_put_aside().unwrap();
    drop((store.sent, store.cache));
    assert_eq!(folder.open().put_aside, None);
    assert!(third.path.exists());
}

#[test]
fn when_android_has_lost_the_key_the_file_is_put_aside_whole() {
    let folder = Folder::new();
    let store = folder.open();
    unlock(&store.sent);
    let computer = "studio".into();
    let question = "q-1".into();
    (store.sent)
        .save_answer(
            &question,
            &computer,
            b"yes",
            1,
            AnswerPhotos::default(),
            &[],
        )
        .unwrap();
    let (sent, aside) = store.sent.put_aside_without_key().unwrap();
    assert_eq!(aside.reason, Reason::KeyGone);
    assert_eq!(fs::canonicalize(&aside.path).unwrap(), aside.path);
    assert_eq!(sent.key_state(), phone_store::KeyState::None);
    unlock(&sent);
    assert_eq!(sent.answer(&question), Ok(None));
    drop((sent, store.cache));

    // Under its old name it's still the good file that it was.
    fs::rename(&aside.path, folder.file("sent.db")).unwrap();
    let store = folder.open();
    unlock(&store.sent);
    assert_eq!(
        **store.sent.answer(&question).unwrap().unwrap().content,
        *b"yes"
    );
}

#[test]
fn the_phones_name_stays_until_the_person_signs_out() {
    let folder = Folder::new();
    let store = folder.open();
    assert_eq!(store.sent.phone_name().unwrap(), None);
    store.sent.keep_phone_name("Mila").unwrap();
    store.sent.keep_phone_name("Mila / work").unwrap();
    drop(store);
    let store = folder.open();
    let name = store.sent.phone_name().unwrap();
    assert_eq!(name.as_deref(), Some("Mila / work"));
    // The other settings can still be read beside it.
    assert_eq!(store.saved.chosen, None);
    drop(store.cache);
    let sent = store.sent.start_over(None).unwrap();
    assert_eq!(sent.phone_name().unwrap(), None);
}
