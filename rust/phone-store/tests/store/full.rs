//! A phone without room, and one whose storage fails.

use std::fs;
use std::io::Write as _;
use std::path::Path;

use phone_store::{AnswerPhotos, Counter, Error, Known, NewCommand, Reason, Start, sort};
use phone_views::{BellOrder, Part, StoreAction};

use crate::child;
use crate::support::*;

pub const NO_SPACE: i32 = 28;
const BROKEN: i32 = 5;

fn part(body: &str) -> Vec<StoreAction> {
    vec![
        StoreAction::Part {
            computer: "studio".into(),
            part: Part::Names,
            body: body.repeat(5_000).into_bytes(),
        },
        StoreAction::LastAnswer {
            computer: "studio".into(),
            at: 1,
        },
    ]
}

/// Changes one thing after the other, and goes on when one is refused.
pub fn child(folder: &Path) {
    let say = |what: &str, done: Result<(), Error>| {
        let line = format!("{what}: {done:?}\n");
        std::io::stdout().write_all(line.as_bytes()).unwrap();
    };
    println!();
    let store = match open_at(folder) {
        Ok(store) => store,
        Err(error) => return say("open", Err(error)),
    };
    assert_eq!(store.put_aside, None);
    let sent = &store.sent;
    let studio = "studio".into();
    unlock(sent);
    let (settings, cache) = sort(
        [
            part("new"),
            vec![StoreAction::BellOrder(BellOrder::NewestFirst)],
        ]
        .concat(),
    );
    say("cache", store.cache.write(&cache));
    say("settings", sent.write_settings(&settings));
    say(
        "draft",
        sent.save_draft(&field("ada"), &studio, &draft(&"new".repeat(5_000)))
            .map(|_| ()),
    );
    say(
        "answer",
        sent.save_answer(
            &"q".into(),
            &studio,
            b"new",
            2,
            AnswerPhotos::default(),
            &[],
        ),
    );
    say("code", sent.use_code(&[2; 32], 2).map(|_| ()));
    let command = NewCommand {
        id: "new",
        kind: "say",
        computer: None,
        at: 2,
    };
    let started = sent.start_command(&command);
    if started == Ok(Start::First) {
        say("out", Ok(()));
        sent.end_command("new", b"done", 3);
        say("end", sent.write_waiting());
    } else {
        say("out", started.map(|_| ()));
    }
    say("number", sent.next_number(Counter::Changes).map(|_| ()));
    say("shorten", sent.shorten());
}

fn prepared() -> Folder {
    let folder = Folder::new();
    let store = folder.open();
    let sent = &store.sent;
    let studio = "studio".into();
    unlock(sent);
    store.cache.write(&sort(part("old")).1).unwrap();
    sent.save_draft(&field("ada"), &studio, &draft("old"))
        .unwrap();
    sent.save_answer(
        &"q".into(),
        &studio,
        b"old",
        1,
        AnswerPhotos::default(),
        &[],
    )
    .unwrap();
    sent.use_code(&[1; 32], 1).unwrap();
    drop(store);
    folder
}

/// Refuses all writes of a child from one on, and gives back what the child has said.
///
/// `None` when the child has needed fewer writes than that.
fn run(
    role: &str,
    prepared: &Folder,
    first: usize,
    error: i32,
    freed_by: &str,
) -> Option<(Folder, Vec<String>)> {
    let folder = Folder::new();
    for name in prepared.names("") {
        fs::copy(prepared.file(&name), folder.file(&name)).unwrap();
    }
    let mut child = child::command(role, folder.path());
    child::through_our_system(&mut child);
    let ran = child
        .env("STORE_TEST_REFUSE", first.to_string())
        .env("STORE_TEST_ERROR", error.to_string())
        .env("STORE_TEST_FREED_BY", freed_by)
        .env("STORE_TEST_LOG", folder.file("log"))
        .output()
        .unwrap();
    assert!(ran.status.success(), "write {first}: {ran:?}");
    let log = fs::read_to_string(folder.file("log")).unwrap_or_default();
    if !log.contains("refused") {
        return None;
    }
    let said = String::from_utf8(ran.stdout).unwrap();
    let said = said
        .lines()
        .filter(|line| line.contains(": Ok") || line.contains(": Err"));
    let said = said.map(String::from).collect();
    Some((folder, said))
}

/// Compares what the child has said with what is there once there's room again.
fn check(folder: &Folder, said: &[String]) {
    let store = folder.open();
    assert_eq!(store.put_aside, None);
    let sent = &store.sent;
    unlock(sent);
    let done = |what: &str| said.contains(&format!("{what}: Ok(())"));
    assert_eq!(
        store.saved.bell_order == BellOrder::NewestFirst,
        done("settings")
    );
    let text = sent.draft(&field("ada")).unwrap().unwrap().text;
    assert_eq!(
        text,
        if done("draft") {
            "new".repeat(5_000)
        } else {
            "old".into()
        }
    );
    let answer = sent.answer(&"q".into()).unwrap().unwrap();
    assert_eq!(
        **answer.content,
        *if done("answer") { b"new" } else { b"old" }
    );
    assert_eq!(sent.is_code_used(&[1; 32]), Ok(true));
    assert_eq!(sent.is_code_used(&[2; 32]), Ok(done("code")));
    // Nothing goes out that isn't written down, and what didn't go out can be sent anew.
    let line = sent.command("new").unwrap();
    assert_eq!(line.is_some(), done("out"));
    assert_eq!(line == Some(Known::Ended(b"done".into())), done("end"));
}

/// Refuses at the first write, then at the second, and so on until the child needs no more.
pub fn at_every_write(
    role: &str,
    prepared: &Folder,
    error: i32,
    freed_by: &str,
    look: impl Fn(&Folder, &[String]) + Sync,
) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                loop {
                    let first = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((folder, said)) = run(role, prepared, first, error, freed_by) else {
                        assert!(first > 20, "only {first} writes");
                        return;
                    };
                    look(&folder, &said);
                }
            });
        }
    });
}

#[test]
fn on_a_full_phone_each_change_is_there_whole_or_is_refused_as_full() {
    if child::runs_faster("full::on_a_full_phone_each_change_is_there_whole_or_is_refused_as_full")
    {
        return;
    }
    at_every_write("full", &prepared(), NO_SPACE, "", |folder, said| {
        for line in said {
            assert!(
                line.ends_with(": Ok(())") || line.ends_with(": Err(Full)"),
                "{line}"
            );
        }
        check(folder, said);
    });
}

#[test]
fn on_a_full_phone_the_cache_makes_room_for_what_the_person_does() {
    if child::runs_faster("full::on_a_full_phone_the_cache_makes_room_for_what_the_person_does") {
        return;
    }
    at_every_write("full", &prepared(), NO_SPACE, "cache.db", |folder, said| {
        for line in said {
            // The lock comes first, and the cache may be gone only once it's held.
            let may_fail = line.starts_with("cache:") || line.starts_with("open:");
            assert!(may_fail || line.ends_with(": Ok(())"), "{line}");
        }
        check(folder, said);
    });
}

#[test]
fn a_storage_that_fails_is_neither_full_nor_a_damaged_file() {
    if child::runs_faster("full::a_storage_that_fails_is_neither_full_nor_a_damaged_file") {
        return;
    }
    at_every_write("full", &prepared(), BROKEN, "", |folder, said| {
        for line in said {
            assert!(
                line.ends_with(": Ok(())") || line.contains(": Err(System("),
                "{line}"
            );
        }
        check(folder, said);
    });
}

pub fn child_at_the_start(folder: &Path) {
    let opened = open_at(folder).map(|store| store.put_aside.map(|aside| aside.reason));
    println!("\nopen: {opened:?}");
}

#[test]
fn a_new_folder_on_a_full_phone_begins_or_says_full() {
    if child::runs_faster("full::a_new_folder_on_a_full_phone_begins_or_says_full") {
        return;
    }
    let role = "full at the start";
    at_every_write(role, &Folder::new(), NO_SPACE, "", |folder, said| {
        assert!(
            said == ["open: Ok(None)"] || said == ["open: Err(Full)"],
            "{said:?}"
        );
        assert_eq!(folder.open().put_aside, None);
    });
}

/// Without room for a new one, the damaged file has to stay where it is. Otherwise the next start would find none and
/// tell the person nothing.
#[test]
fn a_damaged_file_on_a_full_phone_is_put_aside_once_and_the_caller_hears_of_it() {
    if child::runs_faster(
        "full::a_damaged_file_on_a_full_phone_is_put_aside_once_and_the_caller_hears_of_it",
    ) {
        return;
    }
    const BROKEN_FILE: &str = "no database";
    let prepared = Folder::new();
    fs::write(prepared.file("sent.db"), BROKEN_FILE).unwrap();
    let role = "full at the start";
    at_every_write(role, &prepared, NO_SPACE, "", |folder, said| {
        let store = folder.open();
        let known = said == ["open: Ok(Some(Damaged))"] || said == ["open: Err(Full)"];
        assert!(known, "{said:?}");
        assert_eq!(store.put_aside.unwrap().reason, Reason::Damaged);
        assert_eq!(folder.names("sent-aside"), ["sent-aside-1.db"]);
        let aside = fs::read_to_string(folder.file("sent-aside-1.db")).unwrap();
        assert_eq!(aside, BROKEN_FILE);
    });
}

/// The app ends at each single write while a damaged file is put aside. The words that were only in the log of that file
/// belong to it, whatever happens.
#[test]
fn the_end_at_any_moment_while_a_file_is_put_aside_hides_nothing_from_the_person() {
    if child::runs_faster(
        "full::the_end_at_any_moment_while_a_file_is_put_aside_hides_nothing_from_the_person",
    ) {
        return;
    }
    const WORDS: &str = "the last words before the crash";
    let (running, prepared) = (Folder::new(), Folder::new());
    let store = running.open();
    store.sent.shorten().unwrap();
    (store.sent)
        .save_draft(&field("ada"), &"studio".into(), &draft(WORDS))
        .unwrap();
    let mut file = fs::read(running.file("sent.db")).unwrap();
    file[4096..].fill(0xAB);
    fs::write(prepared.file("sent.db"), file).unwrap();
    fs::copy(running.file("sent.db-wal"), prepared.file("sent.db-wal")).unwrap();

    const THE_END: i32 = 0;
    at_every_write(
        "full at the start",
        &prepared,
        THE_END,
        "",
        |folder, said| {
            assert_eq!(said, [""; 0]);
            for _ in 0..2 {
                let store = folder.open();
                let aside = store.put_aside.unwrap();
                assert_eq!(aside.reason, Reason::Damaged);
                assert!(aside.path.ends_with("sent-aside-1.db") && aside.path.exists());
                assert_eq!(store.sent.draft(&field("ada")), Ok(None));
            }
            let names = folder.names("sent");
            assert!(!names.iter().any(|name| name.contains("next")), "{names:?}");
            let asides = names.iter().filter(|name| name.starts_with("sent-aside"));
            let has_the_words = asides.into_iter().any(|name| {
                let bytes = fs::read(folder.file(name)).unwrap();
                bytes
                    .windows(WORDS.len())
                    .any(|part| part == WORDS.as_bytes())
            });
            assert!(has_the_words, "{names:?}");
        },
    );
}
