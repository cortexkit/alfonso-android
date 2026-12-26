//! Another computer takes over, and logs that are begun anew.

use phone_rooms::{Room, Shown};

use crate::support::*;

fn log(through: u64) -> Vec<Value> {
    (1..=through).map(|seq| post(seq, "Ada", "words")).collect()
}

/// The same numbers, and nothing else is the same.
fn other_log(through: u64) -> Vec<Value> {
    let one = |seq| {
        with(
            post(seq, "Bo", "other"),
            json!({"eventId": format!("other:{seq}")}),
        )
    };
    (1..=through).map(one).collect()
}

#[test]
fn another_computer_takes_over_in_the_middle_of_a_page() {
    let log = log(200);
    let mut room = room_of(&log);
    let watch = room.watch().expect("a watch");
    room.older(0);
    let read = room.next_read().expect("a question");
    let before = page(&room);

    room.taken_over(key("laptop"), 203);
    assert_eq!(before.rows, page(&room).rows);
    assert_eq!(
        room.answer(read.ticket, &bytes(&from(&log, 200, &read))),
        Ok(false)
    );
    assert_eq!(
        room.notice(watch.ticket, &bytes(&notice(&[post(201, "Bo", "late")]))),
        Ok(false)
    );
    // First it's asked for an event that the phone has, to see whether it's the same room.
    assert_eq!(room.watch(), None);
    let compare = room.next_read().expect("a question");
    assert_eq!(
        (asks(&compare), &compare.computer),
        ((199, 1), &key("laptop"))
    );
    room.answer(compare.ticket, &bytes(&from(&log, 200, &compare)))
        .expect("an answer");
    assert_eq!(before.rows, page(&room).rows);
    // Then the page that the person waits for comes from there.
    assert_eq!(asks(&room.next_read().expect("a question")), (100, 50));
    assert_eq!(asks(&room.watch().expect("a watch")), (200, 50));
}

#[test]
fn a_computer_that_lags_behind_takes_nothing_away() {
    let log = log(60);
    let mut room = room_of(&log);
    let before = page(&room);
    // Its list is older still. That says nothing.
    room.taken_over(key("laptop"), 3);
    assert_eq!(
        read_all(&mut room, &log, 40),
        2,
        "it doesn't have 60, but it has 40"
    );
    assert_eq!(before.rows, page(&room).rows);
    assert!(!page(&room).is_behind);
    let watch = room.watch().expect("a watch");
    assert_eq!(asks(&watch), (40, 50));
    // It catches up, and what it brings is there already.
    let mut all = log.clone();
    all.push(post(61, "Bo", "new"));
    for events in [&all[40..55], &all[55..]] {
        room.notice(watch.ticket, &bytes(&notice(events)))
            .expect("a notice");
    }
    let after = page(&room);
    assert_eq!(after.rows.len(), before.rows.len() + 1);
    assert_eq!(after.rows[..before.rows.len()], before.rows);
}

#[test]
fn numbers_of_another_log_go_away() {
    let mut room = room_of(&log(60));
    let other = other_log(80);
    room.taken_over(key("laptop"), 80);
    read_all(&mut room, &other, 80);
    let page = page(&room);
    assert_eq!(posts(&page).len(), 50);
    assert!(
        posts(&page)
            .iter()
            .all(|post| post.words.as_str() == "other")
    );
    assert_eq!(asks(&room.watch().expect("a watch")), (80, 50));
}

#[test]
fn numbers_beyond_the_end_are_compared_and_not_only_thrown_away() {
    let log = log(60);
    let file = room_of(&log).to_file().expect("a file");
    let open = || Room::open(2, "rm".into(), key("mac"), Some(&file), list(30));

    // The list was old.
    let mut room = open();
    assert_eq!(read_all(&mut room, &log, 60), 1);
    assert_eq!(posts(&page(&room)).len(), 50);

    // The computer has begun its log anew.
    let mut room = open();
    read_all(&mut room, &other_log(30), 30);
    assert_eq!(posts(&page(&room)).len(), 30);

    // It has nothing that could be compared.
    let mut room = open();
    read_all(&mut room, &log, 5);
    assert_eq!(short(&page(&room)), "1 2 3 4 5");
}

#[test]
fn a_log_that_is_begun_anew_while_the_room_is_open_is_noticed() {
    // By a notice with an event of a number that is there,
    let mut room = room_of(&log(10));
    room.taken_over(key("laptop"), 10);
    let read = room.next_read().expect("a question");
    room.answer(read.ticket, &bytes(&from(&log(10), 4, &read)))
        .expect("an answer");
    read_all(&mut room, &log(10), 4);
    let watch = room.watch().expect("a watch");
    room.notice(watch.ticket, &bytes(&notice(&other_log(6)[4..])))
        .expect("a notice");
    read_all(&mut room, &other_log(6), 6);
    assert_eq!(posts(&page(&room))[0].words.as_str(), "other");
    assert_eq!(posts(&page(&room)).len(), 6);

    // by the end that a reading names,
    let mut room = room_of(&log(100));
    room.older(0);
    read_all(&mut room, &other_log(20), 20);
    assert_eq!(posts(&page(&room)).len(), 20);

    // and by the list, before the next watch is opened.
    let mut room = room_of(&log(100));
    let watch = room.watch().expect("a watch");
    room.list_says(20);
    assert_eq!(room.next_read(), None, "an open watch knows better");
    room.watch_ended(watch.ticket);
    room.list_says(20);
    assert_eq!(room.watch(), None);
    read_all(&mut room, &other_log(20), 20);
    assert_eq!(posts(&page(&room)).len(), 20);
}

/// It would be asked as fast as it answers.
#[test]
fn a_computer_that_contradicts_itself_for_ever_isnt_followed_for_ever() {
    let mut room = room_of(&log(10));
    let watch = room.watch().expect("a watch").ticket;
    room.watch_ended(watch);
    let mut asked = 0;
    for round in 0..50 {
        let log = if round % 2 == 0 {
            other_log(10)
        } else {
            log(10)
        };
        room.list_says(if round % 2 == 0 { 9 } else { 10 });
        asked += read_all(&mut room, &log, 9 + round % 2);
        assert!(!page(&room).rows.is_empty());
    }
    assert!(asked < 200, "{asked}");
}

/// The same event under two numbers. It's one, and the room says it once.
#[test]
fn an_event_is_never_there_twice() {
    let twice = with(post(3, "Ada", "a"), json!({"eventId": "ev:1"}));
    let log = [
        post(1, "Ada", "a"),
        post(2, "Bo", "b"),
        twice,
        post(4, "Bo", "c"),
    ];
    assert_eq!(short(&page(&room_of(&log))), "1 2 4");
    let mut again = log.to_vec();
    again.insert(1, post(1, "Ada", "something else"));
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list(4));
    let read = room.next_read().expect("a question");
    room.answer(read.ticket, &bytes(&answer(4, &again)))
        .expect("an answer");
    let page = page(&room);
    assert_eq!(short(&page), "1 2 4");
    assert!(
        page.rows
            .iter()
            .all(|row| matches!(row.what, Shown::Post(_)))
    );
}
