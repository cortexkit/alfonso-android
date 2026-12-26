//! What the computers said last.

use phone_store::{
    AnswerPhotos, CachePart, CacheSizes, CacheStart, KeptCardView, KeptChat, KeptGenome,
    KeptReview, Opening, open, sort,
};
use phone_views::{BoardSeen, Input, KeptBoard, KeptRoom, Part, SavedMemory, StoreAction};

use crate::support::*;

fn part(computer: &str, part: Part, body: &str) -> StoreAction {
    StoreAction::Part {
        computer: computer.into(),
        part,
        body: body.into(),
    }
}

fn last_answer(computer: &str, at: i64) -> StoreAction {
    StoreAction::LastAnswer {
        computer: computer.into(),
        at,
    }
}

fn restored(computer: &str, part: Part, body: &str, last_answer: i64) -> Input {
    Input::Restored {
        computer: computer.into(),
        part,
        body: body.into(),
        last_answer,
    }
}

fn memory(holders: &[(&str, &str, i64)]) -> SavedMemory {
    let holders = (holders.iter()).map(|(fonso, computer, epoch)| phone_merge::SavedHolder {
        fonso: (*fonso).into(),
        computer: (*computer).into(),
        epoch: *epoch,
    });
    SavedMemory {
        holders: holders.collect(),
        questions_read: vec![phone_merge::SavedQuestionsRead {
            fonso: "ada".into(),
            epoch: 3,
        }],
        rooms: vec![phone_merge::SavedRoom {
            room: "kitchen".into(),
            computer: "studio".into(),
        }],
    }
}

fn write(folder: &Folder, actions: Vec<StoreAction>) {
    let (_, cache) = sort(actions);
    folder.open().cache.write(&cache).unwrap();
}

#[test]
fn what_was_written_comes_back_as_the_views_want_it() {
    let folder = Folder::new();
    let first = memory(&[
        ("ada", "laptop", 1),
        ("ada", "studio", 3),
        ("bo", "studio", 1),
    ]);
    write(
        &folder,
        vec![
            part("studio", Part::Names, "names"),
            part("studio", Part::Fleet, "old fleet"),
            last_answer("studio", 5),
            part("laptop", Part::Rooms, "rooms"),
            last_answer("laptop", 6),
            StoreAction::Memory(first.clone()),
        ],
    );
    assert_eq!(folder.open().saved.memory, first);

    let second = memory(&[("ada", "studio", 4), ("cy", "studio", 1)]);
    write(
        &folder,
        vec![
            part("studio", Part::Fleet, "new fleet"),
            last_answer("studio", 9),
            StoreAction::Memory(second.clone()),
        ],
    );
    let store = folder.open();
    assert_eq!(store.cache_start, CacheStart::Kept);
    assert_eq!(store.saved.memory, second);
    assert_eq!(
        store.restored,
        [
            restored("studio", Part::Names, "names", 9),
            restored("studio", Part::Fleet, "new fleet", 9),
            restored("laptop", Part::Rooms, "rooms", 6),
        ]
    );
}

fn review(id: &str, document: &str, computer: &str) -> KeptReview {
    KeptReview {
        review: id.into(),
        document: document.into(),
        computer: computer.into(),
        record: format!("{id} on {document}").into(),
    }
}

#[test]
fn a_review_is_found_by_its_document_and_by_its_id() {
    let folder = Folder::new();
    let cache = folder.open().cache;
    let [first, second] = ["rv_1", "rv_2"].map(|id| review(id, "plan", "studio"));
    let other = review("rv_3", "list", "laptop");
    for one in [&first, &second, &other, &first] {
        cache.keep_review(one).unwrap();
    }
    drop(cache);
    let cache = folder.open().cache;
    assert_eq!(
        cache.reviews_of("plan"),
        Ok(vec![second.clone(), first.clone()])
    );
    assert_eq!(cache.review("rv_3"), Ok(Some(other.clone())));
    cache.delete_review("plan", "rv_1").unwrap();
    assert_eq!(cache.review("rv_1"), Ok(None));
    let (_, forget) = sort(vec![StoreAction::Forget("studio".into())]);
    cache.write(&forget).unwrap();
    assert_eq!(cache.reviews_of("plan"), Ok(vec![]));
    assert_eq!(cache.reviews_of("list"), Ok(vec![other]));
}

#[test]
fn only_the_last_hundred_reviews_are_kept() {
    let folder = Folder::new();
    let cache = folder.open().cache;
    for number in 0..103 {
        let id = format!("rv_{number}");
        cache.keep_review(&review(&id, "plan", "studio")).unwrap();
    }
    let kept = cache.reviews_of("plan").unwrap();
    assert_eq!((kept.len(), kept[0].review.as_str()), (100, "rv_3"));
}

fn board(computer: &str, fonso: &str, body: &str, seen: BoardSeen) -> KeptBoard {
    KeptBoard {
        computer: computer.into(),
        fonso: fonso.into(),
        version: Some(format!("version of {body}")),
        body: body.into(),
        seen,
    }
}

fn seen(at: i64, row: Option<i64>, used: i64) -> BoardSeen {
    BoardSeen { at, row, used }
}

fn boards(folder: &Folder) -> Vec<KeptBoard> {
    let restored = folder.open().restored.into_iter();
    let boards = restored.map(|input| match input {
        Input::RestoredBoard(kept) => kept,
        other => panic!("{other:?}"),
    });
    boards.collect()
}

#[test]
fn a_fonso_has_one_board_and_the_last_one_shown_comes_last() {
    let folder = Folder::new();
    let ada = board("studio", "ada", "ada's", seen(5, Some(3), 1));
    let mut bo = board("studio", "bo", "bo's", seen(6, None, 2));
    // From a computer that has no versions.
    bo.version = None;
    let kept = [ada.clone(), bo.clone()].map(StoreAction::Board).to_vec();
    write(&folder, kept);
    assert_eq!(boards(&folder), [ada.clone(), bo.clone()]);

    // Its page was shown again.
    let seen_now = |computer: &str, seen| StoreAction::BoardSeen {
        computer: computer.into(),
        fonso: "ada".into(),
        seen,
    };
    write(&folder, vec![seen_now("studio", seen(9, Some(4), 3))]);
    let ada = KeptBoard {
        seen: seen(9, Some(4), 3),
        ..ada
    };
    assert_eq!(boards(&folder), [bo.clone(), ada]);

    // It has moved. What is known about the board of the old computer says nothing about this one.
    let moved = board("laptop", "ada", "from the laptop", seen(10, Some(1), 4));
    let late = seen_now("studio", seen(99, None, 99));
    write(&folder, vec![StoreAction::Board(moved.clone()), late]);
    assert_eq!(boards(&folder), [bo.clone(), moved]);

    write(&folder, vec![StoreAction::ForgetBoard("ada".into())]);
    assert_eq!(boards(&folder), [bo]);
}

fn rooms(folder: &Folder) -> Vec<KeptRoom> {
    let restored = folder.open().restored.into_iter();
    let rooms = restored.map(|input| match input {
        Input::RestoredRoom(kept) => kept,
        other => panic!("{other:?}"),
    });
    rooms.collect()
}

#[test]
fn a_room_stands_there_once_and_the_last_one_opened_comes_last() {
    let folder = Folder::new();
    let room = |computer: &str, room: &str, body: &[u8], used| KeptRoom {
        computer: computer.into(),
        room: room.into(),
        body: body.into(),
        used,
    };
    let (one, two) = (
        room("studio", "rm_1", b"one", 1),
        room("laptop", "rm_2", b"two", 2),
    );
    let kept = [one.clone(), two.clone()].map(StoreAction::Room).to_vec();
    write(&folder, kept);
    assert_eq!(rooms(&folder), [one.clone(), two.clone()]);

    let used = StoreAction::RoomUsed {
        room: "rm_1".into(),
        used: 3,
    };
    write(&folder, vec![used]);
    let one = KeptRoom { used: 3, ..one };
    assert_eq!(rooms(&folder), [two.clone(), one]);

    // Another computer serves it now, and its first one is unpaired.
    let moved = room("laptop", "rm_1", b"one and more", 4);
    let forget = StoreAction::Forget("studio".into());
    write(&folder, vec![StoreAction::Room(moved.clone()), forget]);
    assert_eq!(rooms(&folder), [two, moved.clone()]);
    write(&folder, vec![StoreAction::ForgetRoom("rm_2".into())]);
    assert_eq!(rooms(&folder), [moved]);
    write(&folder, vec![StoreAction::Forget("laptop".into())]);
    assert_eq!(rooms(&folder), []);
}

#[test]
fn a_computer_that_is_unpaired_takes_its_boards_along() {
    let folder = Folder::new();
    let ada = board("studio", "ada", "ada's", seen(5, None, 1));
    let bo = board("laptop", "bo", "bo's", seen(6, None, 2));
    let kept = [ada, bo.clone()].map(StoreAction::Board).to_vec();
    write(&folder, kept);
    write(&folder, vec![StoreAction::Forget("studio".into())]);
    assert_eq!(boards(&folder), [bo]);
}

#[test]
fn a_computer_that_is_unpaired_leaves_nothing_in_either_file() {
    let folder = Folder::new();
    let store = folder.open();
    unlock(&store.sent);
    for computer in ["studio", "laptop"] {
        let (sent, cache) = sort(vec![
            part(computer, Part::Names, "names"),
            last_answer(computer, 5),
        ]);
        store.sent.write_settings(&sent).unwrap();
        store.cache.write(&cache).unwrap();
        let named = |what: &str| format!("{what} on {computer}");
        (store.sent)
            .save_draft(&field(&named("ada")), &computer.into(), &draft("words"))
            .unwrap();
        (store.sent)
            .save_answer(
                &named("question").into(),
                &computer.into(),
                b"yes",
                1,
                AnswerPhotos::default(),
                &[],
            )
            .unwrap();
    }
    let (sent, cache) = sort(vec![StoreAction::Forget("studio".into())]);
    store.sent.write_settings(&sent).unwrap();
    store.cache.write(&cache).unwrap();

    let sent = &store.sent;
    assert_eq!(sent.draft(&field("ada on studio")), Ok(None));
    assert_eq!(sent.answer(&"question on studio".into()), Ok(None));
    assert!(sent.draft(&field("ada on laptop")).unwrap().is_some());
    assert!(sent.answer(&"question on laptop".into()).unwrap().is_some());
    drop((store.sent, store.cache));
    assert_eq!(
        folder.open().restored,
        [restored("laptop", Part::Names, "names", 5)]
    );
}

#[test]
fn questions_and_approvals_are_never_written() {
    let (sent, cache) = sort(vec![
        part("studio", Part::Questions, "Shall I?"),
        part("studio", Part::Approvals, "May I?"),
    ]);
    assert!(sent.is_empty() && cache.is_empty());
}

#[test]
fn another_version_of_the_app_or_the_wish_of_the_caller_begins_a_new_cache_only() {
    let folder = Folder::new();
    for (app_version, fresh_cache, expected) in [
        (APP, false, CacheStart::Kept),
        ("1.1", false, CacheStart::OtherVersion),
        (APP, true, CacheStart::Asked),
    ] {
        let _ = std::fs::remove_file(folder.file("cache.db"));
        write(
            &folder,
            vec![
                part("studio", Part::Names, "names"),
                last_answer("studio", 5),
            ],
        );
        let identity = folder.open().sent.identity();
        let store = open(Opening {
            folder: folder.path(),
            app_version,
            fresh_cache,
        })
        .unwrap();
        assert_eq!(store.cache_start, expected);
        assert_eq!(store.restored.is_empty(), expected != CacheStart::Kept);
        assert_eq!(store.sent.identity(), identity);
        assert_eq!(store.put_aside, None);
    }
}

#[test]
fn one_fonso_that_moves_changes_one_line_of_the_memory() {
    let folder = Folder::new();
    let names: Vec<String> = (0..1_000)
        .map(|number| format!("fonso-{number:04}"))
        .collect();
    let mut holders: Vec<(&str, &str, i64)> = names
        .iter()
        .map(|name| (name.as_str(), "studio", 1))
        .collect();
    write(&folder, vec![StoreAction::Memory(memory(&holders))]);

    let store = folder.open();
    holders[500].2 = 2;
    let (_, cache) = sort(vec![StoreAction::Memory(memory(&holders))]);
    store.cache.shorten().unwrap();
    store.cache.write(&cache).unwrap();
    // The log has a head of 32 bytes, and 24 more before each changed page. One line is on one page.
    let log = std::fs::metadata(folder.file("cache.db-wal"))
        .unwrap()
        .len();
    assert_eq!(log, 32 + 24 + 4096);
    drop(store);
    assert_eq!(folder.open().saved.memory, memory(&holders));
}

#[test]
fn a_cache_that_turns_out_to_be_damaged_in_use_is_begun_anew() {
    let folder = Folder::new();
    write(
        &folder,
        vec![
            part("studio", Part::Names, "names"),
            last_answer("studio", 5),
        ],
    );
    let store = folder.open();
    store.cache.shorten().unwrap();
    // The first page stays, so that SQLite still takes it for a database.
    let size = std::fs::metadata(folder.file("cache.db")).unwrap().len();
    {
        use std::os::unix::fs::FileExt as _;
        let file = std::fs::File::options()
            .write(true)
            .open(folder.file("cache.db"));
        let garbage = vec![0xAB; size as usize - 4096];
        file.unwrap().write_all_at(&garbage, 4096).unwrap();
    }
    // Enough to push the good pages out of SQLite's memory isn't needed: a change of the log makes it read them again.
    folder
        .sqlite("cache.db")
        .execute_batch("PRAGMA user_version = 1")
        .unwrap();
    let (_, cache) = sort(vec![
        part("laptop", Part::Names, "others"),
        last_answer("laptop", 6),
    ]);
    store.cache.write(&cache).unwrap();
    drop(store);
    let store = folder.open();
    assert_eq!(store.cache_start, CacheStart::Kept);
    assert_eq!(
        store.restored,
        [restored("laptop", Part::Names, "others", 6)]
    );
}

fn genomes(folder: &Folder) -> Vec<(String, Option<[u8; 3]>)> {
    let kept = folder.open().genomes.into_iter();
    kept.map(|KeptGenome { fingerprint, color }| (fingerprint, color))
        .collect()
}

#[test]
fn genomes_come_back_with_their_colors_in_the_order_of_their_last_use() {
    let folder = Folder::new();
    assert_eq!(genomes(&folder), []);
    let cache = folder.open().cache;
    for (fingerprint, byte) in [("aa", 1), ("bb", 2), ("cc", 3)] {
        cache.keep_genome(fingerprint, &[byte; 16_384]).unwrap();
    }
    cache.keep_color("bb", [0, 128, 255]).unwrap();
    // Its genome isn't here, so there is nothing to write it beside.
    cache.keep_color("dd", [1, 2, 3]).unwrap();
    assert_eq!(cache.genome("aa"), Ok(Some(vec![1; 16_384])));
    assert_eq!(cache.genome("dd"), Ok(None));
    drop(cache);
    let bb = ("bb".to_owned(), Some([0, 128, 255]));
    let [aa, cc] = ["aa", "cc"].map(|fingerprint| (fingerprint.to_owned(), None));
    assert_eq!(genomes(&folder), [aa.clone(), bb.clone(), cc.clone()]);

    folder.open().cache.genome_was_used("aa").unwrap();
    assert_eq!(genomes(&folder), [bb.clone(), cc, aa.clone()]);
    folder.open().cache.delete_genome("cc").unwrap();
    assert_eq!(genomes(&folder), [bb, aa]);
}

/// The person has unpaired a computer. A picture doesn't belong to one, and another computer can have the same Fonso.
#[test]
fn genomes_stay_when_a_computer_goes() {
    let folder = Folder::new();
    folder.open().cache.keep_genome("aa", &[1; 16]).unwrap();
    write(&folder, vec![StoreAction::Forget("studio".into())]);
    assert_eq!(genomes(&folder), [("aa".to_owned(), None)]);
}

fn chat(page: &str, session: &str, computer: Option<&str>) -> KeptChat {
    KeptChat {
        page: page.into(),
        harness: "opencode2".into(),
        session: session.into(),
        computer: computer.map(Into::into),
    }
}

#[test]
fn a_chat_is_kept_once_for_each_page() {
    let folder = Folder::new();
    let first = chat("ada", "s1", Some("studio"));
    let bo = chat("bo", "s2", None);
    let store = folder.open();
    store.cache.keep_chat(&first, b"one").unwrap();
    store.cache.keep_chat(&bo, b"of bo").unwrap();
    store.cache.keep_chat(&first, b"two").unwrap();
    drop(store);
    let store = folder.open();
    assert_eq!(
        store.chats,
        [bo.clone(), first.clone()],
        "the last used is the last"
    );
    let read = |page, session| store.cache.chat(page, "opencode2", session).unwrap();
    assert_eq!(
        read("ada", "s1"),
        Some((Some("studio".into()), b"two".to_vec()))
    );
    assert_eq!(read("ada", "s9"), None, "another session is another chat");
    // The Fonso has gone on in another session, and a late word about the old one changes nothing.
    let next = chat("ada", "s9", Some("laptop"));
    store.cache.keep_chat(&next, b"three").unwrap();
    store.cache.forget_chat("ada", "opencode2", "s1").unwrap();
    assert_eq!(
        read("ada", "s9"),
        Some((Some("laptop".into()), b"three".to_vec()))
    );
    store.cache.forget_chat("ada", "opencode2", "s9").unwrap();
    assert_eq!(read("ada", "s9"), None);
}

#[test]
fn the_longest_unused_chats_go_when_there_are_too_many() {
    let folder = Folder::new();
    let store = folder.open();
    let keep = |page: &str, size: usize| {
        let bytes = vec![7; size];
        store
            .cache
            .keep_chat_within(&chat(page, "s", None), &bytes, 100)
    };
    let left = || {
        let pages = ["ada", "bo", "cy", "di"].into_iter();
        let is_there = |page: &&str| store.cache.chat(page, "opencode2", "s").unwrap().is_some();
        pages.filter(is_there).collect::<Vec<_>>()
    };
    keep("ada", 40).unwrap();
    keep("bo", 40).unwrap();
    store.cache.chat_was_used("ada").unwrap();
    keep("cy", 40).unwrap();
    assert_eq!(left(), ["ada", "cy"]);
    // One that is larger than everything together stays all the same: the person looks at it.
    keep("di", 200).unwrap();
    assert_eq!(left(), ["di"]);
}

#[test]
fn chats_go_with_their_computer() {
    let folder = Folder::new();
    let store = folder.open();
    store
        .cache
        .keep_chat(&chat("ada", "s1", Some("studio")), b"one")
        .unwrap();
    store
        .cache
        .keep_chat(&chat("bo", "s2", Some("laptop")), b"two")
        .unwrap();
    let (_, forget) = sort(vec![StoreAction::Forget("studio".into())]);
    store.cache.write(&forget).unwrap();
    drop(store);
    assert_eq!(folder.open().chats, [chat("bo", "s2", Some("laptop"))]);
}

#[test]
fn the_list_of_a_computers_permissions_is_replaced_and_goes_with_it() {
    let folder = Folder::new();
    let list = |computer: &str, list: &str| (computer.into(), list.as_bytes().to_vec());
    {
        let cache = folder.open().cache;
        assert_eq!(cache.permissions(), Ok(Vec::new()));
        let both = [list("studio", "one"), list("mbp", "two")];
        cache.keep_permissions(&both).unwrap();
        cache.keep_permissions(&[list("studio", "three")]).unwrap();
    }
    let mut kept = folder.open().cache.permissions().unwrap();
    kept.sort();
    assert_eq!(kept, [list("mbp", "two"), list("studio", "three")]);

    write(&folder, vec![StoreAction::Forget("studio".into())]);
    let cache = folder.open().cache;
    assert_eq!(cache.permissions(), Ok(vec![list("mbp", "two")]));
    // The phone has left its account.
    cache.clear().unwrap();
    assert_eq!(cache.permissions(), Ok(Vec::new()));
}

#[test]
fn the_note_of_a_document_is_replaced_and_deleted_by_the_name_of_its_file() {
    let folder = Folder::new();
    {
        let cache = folder.open().cache;
        assert_eq!(cache.document_notes(), Ok(Vec::new()));
        for (file, note) in [("one", "a"), ("two", "b"), ("three", "c"), ("one", "d")] {
            cache.keep_document_note(file, note.as_bytes()).unwrap();
        }
        cache.delete_document_notes(&["two", "four"]).unwrap();
    }
    let cache = folder.open().cache;
    let mut notes = cache.document_notes().unwrap();
    notes.sort();
    assert_eq!(
        notes,
        [
            ("one".into(), b"d".to_vec()),
            ("three".into(), b"c".to_vec())
        ]
    );
    cache.delete_all_document_notes().unwrap();
    assert_eq!(cache.document_notes(), Ok(Vec::new()));
}

#[test]
fn which_pages_run_fully_is_one_value() {
    let folder = Folder::new();
    {
        let cache = folder.open().cache;
        assert_eq!(cache.run_fully(), Ok(Vec::new()));
        cache.keep_run_fully(b"one").unwrap();
        cache.keep_run_fully(b"one and two").unwrap();
    }
    assert_eq!(folder.open().cache.run_fully(), Ok(b"one and two".to_vec()));
}

fn room(name: &str, body: &str) -> StoreAction {
    StoreAction::Room(KeptRoom {
        room: name.into(),
        computer: "studio".into(),
        body: body.as_bytes().into(),
        used: 1,
    })
}

/// A cache with something of everything.
fn full(folder: &Folder) -> CacheSizes {
    write(
        folder,
        vec![
            part("studio", Part::Names, "names"),
            last_answer("studio", 5),
            room("kitchen", "four"),
            StoreAction::Board(board("studio", "ada", "board", seen(5, None, 1))),
        ],
    );
    let cache = folder.open().cache;
    cache.keep_chat(&chat("ada", "s1", None), b"one").unwrap();
    cache.keep_genome("aa", &[1; 16]).unwrap();
    cache
        .keep_review(&review("rv_1", "plan", "studio"))
        .unwrap();
    let view = KeptCardView {
        pin: "a tool".into(),
        revision: 1,
        row: None,
        page: None,
    };
    cache.keep_card_view(&view, b"card").unwrap();
    cache.keep_card_template("digest", b"template").unwrap();
    CacheSizes {
        chats: 3 + 4 + 8,
        rooms_and_boards: 4 + 5,
        genomes: 16,
    }
}

#[test]
fn each_part_is_counted_and_goes_alone() {
    for (part, left) in [
        (
            CachePart::Chats,
            (|sizes| CacheSizes { chats: 0, ..sizes }) as fn(CacheSizes) -> _,
        ),
        (CachePart::RoomsAndBoards, |sizes| CacheSizes {
            rooms_and_boards: 0,
            ..sizes
        }),
        (CachePart::Genomes, |sizes| CacheSizes {
            genomes: 0,
            ..sizes
        }),
    ] {
        let folder = Folder::new();
        assert_eq!(folder.open().cache.sizes(), Ok(CacheSizes::default()));
        let sizes = full(&folder);
        let store = folder.open();
        assert_eq!(store.cache.sizes(), Ok(sizes));
        store.cache.delete_parts(&[part]).unwrap();
        assert_eq!(store.cache.sizes(), Ok(left(sizes)), "{part:?}");
        drop(store);
        let store = folder.open();
        assert_eq!(store.cache_start, CacheStart::Kept);
        assert_eq!(store.cache.sizes(), Ok(left(sizes)), "{part:?}");
        // What is none of the three stays.
        assert_eq!(store.cache.reviews_of("plan").unwrap().len(), 1);
        let names = restored("studio", Part::Names, "names", 5);
        assert!(store.restored.contains(&names));
    }
}

/// The room of all files of the cache on the disk.
fn on_the_disk(folder: &Folder) -> u64 {
    let names = folder.names("cache.db");
    let sizes = names
        .iter()
        .map(|name| folder.file(name).metadata().unwrap().len());
    sizes.sum()
}

#[test]
fn the_room_goes_back_to_the_phone_in_small_steps_and_after_an_end_in_between() {
    let folder = Folder::new();
    let store = folder.open();
    for number in 0..40 {
        let session = format!("s{number}");
        let its = chat(&format!("fonso {number}"), &session, None);
        store.cache.keep_chat(&its, &[7; 100_000]).unwrap();
    }
    store.cache.shorten().unwrap();
    assert!(on_the_disk(&folder) > 4_000_000);
    assert_eq!(store.cache.give_back(100), Ok(false), "nothing is empty");
    store.cache.delete_parts(&[CachePart::Chats]).unwrap();
    assert_eq!(store.cache.give_back(100), Ok(true));
    drop(store);

    let store = folder.open();
    // Somebody writes in between.
    let its = chat("ada", "s", None);
    store.cache.keep_chat(&its, b"one").unwrap();
    let mut steps = 1;
    while store.cache.give_back(100).unwrap() {
        steps += 1;
        assert!(steps < 20, "it never ends");
    }
    assert!(steps >= 8, "{steps}");
    assert!(on_the_disk(&folder) < 300_000, "{}", on_the_disk(&folder));
    assert_eq!(store.cache.sizes().unwrap().chats, 3);
    assert_eq!(store.cache.give_back(100), Ok(false));
}
