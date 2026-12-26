//! How far the person has read, and the numbers of the list until the computer knows it.

use phone_rooms::{InList, MarkRead, Reads, Room, RoomFacts, RoomId};

use crate::support::*;

fn row(unread: u64, names: u64) -> RoomFacts {
    let row = json!({"room": {"roomId": "rm"}, "unreadCount": unread, "mentionCount": names});
    RoomFacts::read(&bytes(&row)).expect("a row")
}

fn naming(seq: u64) -> Value {
    event(
        seq,
        "post",
        author("Bo"),
        json!({"text": "@Robin", "mentions": [person()]}),
    )
}

fn rm() -> RoomId {
    "rm".into()
}

fn log() -> Vec<Value> {
    vec![
        post(1, "Ada", "a"),
        post(2, "Ada", "b"),
        naming(3),
        event(4, "enter", author("Cy"), json!({})),
        post(5, "Ada", "c"),
        agreement(6, author("Bo"), 5),
    ]
}

fn seen(reads: &mut Reads, room: &Room, seq: u64, row: &RoomFacts) -> Option<u64> {
    let read = room.read_to(seq).expect("it's there");
    reads.seen(read, Some(row)).map(|mark| mark.through)
}

#[test]
fn the_call_is_this_text() {
    let mark = MarkRead {
        room: rm(),
        through: 6,
    };
    assert_eq!(MarkRead::OPERATION, "rooms.mark_read");
    assert_eq!(mark.params(), r#"{"roomId":"rm","throughSeq":6}"#);
}

#[test]
fn it_only_goes_up_and_never_beyond_what_was_on_the_screen() {
    let room = room_of(&log());
    let mut reads = Reads::default();
    let row = row(4, 1);
    assert_eq!(seen(&mut reads, &room, 2, &row), Some(2));
    assert_eq!(seen(&mut reads, &room, 2, &row), None);
    assert_eq!(seen(&mut reads, &room, 1, &row), None);
    assert_eq!(seen(&mut reads, &room, 3, &row), Some(3));
    // The agreement behind the last post has no row of its own. It's read with it, or the room would stay unread.
    assert_eq!(seen(&mut reads, &room, 5, &row), Some(6));
    // More than there is can't be read.
    assert_eq!(seen(&mut Reads::default(), &room, 1_000, &row), Some(6));
}

#[test]
fn it_never_goes_over_a_gap_or_another_row() {
    let log: Vec<Value> = (1..=500).map(|seq| post(seq, "Ada", "a")).collect();
    let file = room_of(&log[..60]).to_file().expect("a file");
    let mut room = Room::open(2, "rm".into(), key("mac"), Some(&file), list(500));
    read_all(&mut room, &log, 500);
    let mut reads = Reads::default();
    assert_eq!(seen(&mut reads, &room, 60, &row(9, 0)), Some(60));
    // How many are left, nobody can say. So the numbers stay.
    assert_eq!(reads.numbers(&rm(), &row(9, 0), 500), (Some(9), Some(0)));

    let last = [
        post(1, "Ada", "a"),
        event(2, "poll_open", person(), json!({})),
        post(3, "Ada", "b"),
    ];
    assert_eq!(
        seen(&mut Reads::default(), &room_of(&last), 1, &row(2, 0)),
        Some(2)
    );
}

#[test]
fn the_lists_numbers_change_at_once_and_are_the_computers_again_with_its_next_word() {
    let room = room_of(&log());
    let mut reads = Reads::default();
    let before = row(4, 1);
    assert_eq!(reads.numbers(&rm(), &before, 6), (Some(4), Some(1)));
    seen(&mut reads, &room, 2, &before);
    assert_eq!(reads.numbers(&rm(), &before, 6), (Some(2), Some(1)));
    seen(&mut reads, &room, 4, &before);
    assert_eq!(reads.numbers(&rm(), &before, 6), (Some(1), Some(0)));
    // Something new comes there before the computer has heard of it.
    assert_eq!(reads.numbers(&rm(), &row(5, 1), 7), (Some(2), Some(0)));
    // It has heard.
    assert_eq!(reads.numbers(&rm(), &row(1, 0), 6), (Some(1), Some(0)));
    let answer = |through: u64, unread: u64| {
        bytes(
            &json!({"roomId": "rm", "readSeq": through, "unreadCount": unread, "mentionCount": 0}),
        )
    };
    // This answers the first call, and the person has read on since.
    reads.answered(&answer(2, 2)).expect("an answer");
    assert_eq!(reads.numbers(&rm(), &before, 6), (Some(1), Some(0)));
    reads.answered(&answer(4, 3)).expect("an answer");
    assert_eq!(reads.numbers(&rm(), &before, 6), (Some(3), Some(0)));
    assert_eq!(reads.numbers(&rm(), &row(7, 1), 7), (Some(7), Some(1)));
    assert_eq!(
        reads.numbers(&"other".into(), &before, 6),
        (Some(4), Some(1))
    );
}

/// The room has brought posts that the list hasn't heard of yet. Reading some of them can't make the number larger.
#[test]
fn reading_never_makes_more_of_it_unread() {
    let room = room_of(&log());
    let mut reads = Reads::default();
    let old = row(1, 0);
    assert_eq!(seen(&mut reads, &room, 2, &old), Some(2));
    assert_eq!(reads.numbers(&rm(), &old, 6), (Some(1), Some(0)));
}

#[test]
fn a_refusal_brings_the_numbers_back() {
    let room = room_of(&log());
    let mut reads = Reads::default();
    let before = row(4, 1);
    seen(&mut reads, &room, 5, &before);
    assert_eq!(reads.numbers(&rm(), &before, 6), (Some(0), Some(0)));
    assert!(reads.answered(b"{}").is_err());
    reads.refused(&rm());
    assert_eq!(reads.numbers(&rm(), &before, 6), (Some(4), Some(1)));
    assert_eq!(seen(&mut reads, &room, 5, &before), Some(6));
}

#[test]
fn a_log_that_is_begun_anew_is_read_from_its_beginning() {
    let long: Vec<Value> = (1..=40).map(|seq| post(seq, "Ada", "a")).collect();
    let mut reads = Reads::default();
    assert_eq!(seen(&mut reads, &room_of(&long), 40, &row(9, 0)), Some(40));
    let short = room_of(&log());
    assert_eq!(seen(&mut reads, &short, 5, &row(4, 1)), Some(6));
    assert_eq!(seen(&mut reads, &short, 3, &row(4, 1)), None);
}

#[test]
fn what_nobody_counts_stays_uncounted() {
    let room = room_of(&log());
    let mut reads = Reads::default();
    let uncounted = RoomFacts::read(br#"{"room": {"roomId": "rm"}}"#).expect("a row");
    assert_eq!(uncounted.unread(), None);
    assert_eq!(seen(&mut reads, &room, 5, &uncounted), Some(6));
    assert_eq!(reads.numbers(&rm(), &uncounted, 6), (None, None));
}

/// Any order of what is on the screen, with new posts, gaps and events without a row.
#[test]
fn at_random_it_rises_and_stays_below_the_next_row() {
    cases(200, |random| {
        let mut log = Vec::new();
        for seq in 1..=150 {
            match random.below(5) {
                // Nobody gets this one.
                0 => {}
                1 => log.push(event(seq, "poll_open", author("Ada"), json!({}))),
                2 => log.push(own(seq, "a")),
                _ => log.push(post(seq, "Ada", "a")),
            }
        }
        let mut room = Room::open(
            1,
            rm(),
            key("mac"),
            None,
            InList {
                head: 90,
                unread: None,
            },
        );
        read_all(&mut room, &log, 90);
        let watch = room.watch().expect("a watch");
        let new: Vec<Value> = (log.iter())
            .filter(|event| event["seq"].as_u64() > Some(90))
            .cloned()
            .collect();
        room.notice(watch.ticket, &bytes(&notice(&new)))
            .expect("a notice");
        let rows: Vec<u64> = page(&room).rows.iter().filter_map(|row| row.seq).collect();
        let mut reads = Reads::default();
        let mut highest = 0;
        for _ in 0..20 {
            let place = random.below(rows.len() as u64) as usize;
            let mark = seen(&mut reads, &room, rows[place], &row(5, 5));
            assert_eq!(mark.is_some(), mark > Some(highest));
            if let Some(through) = mark {
                assert!(rows[place] <= through);
                assert!(rows.get(place + 1).is_none_or(|next| through < *next));
                highest = through;
            }
        }
    });
}

fn has_read(through: u64, unread: u64) -> Vec<u8> {
    let answer =
        json!({"roomId": "rm", "readSeq": through, "unreadCount": unread, "mentionCount": 0});
    bytes(&answer)
}

/// One unread post is read, and then another one comes. The list says "1" again, and it's another one.
#[test]
fn a_number_that_comes_back_when_the_room_has_gone_on_is_a_new_one() {
    let room = room_of(&[post(1, "Ada", "One")]);
    let mut reads = Reads::default();
    assert_eq!(seen(&mut reads, &room, 1, &row(1, 0)), Some(1));
    let unread = |reads: &Reads, unread, head| reads.numbers(&rm(), &row(unread, 0), head).0;
    assert_eq!(unread(&reads, 1, 1), Some(0));
    assert_eq!(reads.answered(&has_read(1, 0)), Ok(()));
    assert_eq!(unread(&reads, 1, 1), Some(0), "the old row");
    assert_eq!(unread(&reads, 0, 1), Some(0));
    assert_eq!(unread(&reads, 1, 2), Some(1));
    // Of a computer that doesn't say how far the room goes, everything counts.
    assert_eq!(unread(&reads, 1, 0), Some(1));
}

/// A computer notes no more than it has. What it has missed it hears again, once for each step that it makes.
#[test]
fn a_computer_that_lagged_behind_hears_again_how_far_was_read() {
    let room = room_of(&[
        post(1, "Ada", "a"),
        post(2, "Ada", "b"),
        post(3, "Ada", "c"),
    ]);
    let (mac, other) = (key("mac"), key("other"));
    let mut reads = Reads::default();
    assert_eq!(seen(&mut reads, &room, 3, &row(3, 0)), Some(3));
    let again = |reads: &mut Reads, computer, head| {
        let mark = reads.tell_again(&rm(), computer, head);
        mark.map(|mark| mark.through)
    };
    assert_eq!(again(&mut reads, &mac, 4), None, "it hasn't answered yet");
    assert_eq!(reads.answered(&has_read(2, 0)), Ok(()));
    assert_eq!(again(&mut reads, &mac, 2), None);
    assert_eq!(again(&mut reads, &mac, 4), Some(3));
    assert_eq!(again(&mut reads, &mac, 4), None, "it's on its way");
    // It says less all the same, whatever is wrong with it.
    assert_eq!(reads.answered(&has_read(2, 0)), Ok(()));
    assert_eq!(again(&mut reads, &mac, 4), None);
    assert_eq!(again(&mut reads, &mac, 5), Some(3));
    assert_eq!(reads.answered(&has_read(2, 0)), Ok(()));
    // Another one serves the room.
    assert_eq!(again(&mut reads, &other, 2), Some(3));
    assert_eq!(reads.answered(&has_read(3, 0)), Ok(()));
    assert_eq!(again(&mut reads, &other, 9), None);
    assert_eq!(again(&mut reads, &mac, 9), None);
}

/// Nobody has told it to the computer, and nobody can any more.
#[test]
fn what_a_computer_that_is_gone_was_to_hear_goes_with_it() {
    let room = room_of(&[post(1, "Ada", "One")]);
    let mut reads = Reads::default();
    assert_eq!(seen(&mut reads, &room, 1, &row(1, 0)), Some(1));
    reads.is_gone(&key("other"));
    assert_eq!(reads.numbers(&rm(), &row(1, 0), 1).0, Some(0));
    reads.is_gone(&key("mac"));
    assert_eq!(reads.numbers(&rm(), &row(1, 0), 1).0, Some(1));
    assert_eq!(seen(&mut reads, &room, 1, &row(1, 0)), Some(1));
}
