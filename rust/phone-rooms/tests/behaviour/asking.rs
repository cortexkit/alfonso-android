//! What is asked for, and that no answer is believed to say more than it does.

use phone_rooms::{InList, Room, RowKey, Shown, Way};

use crate::support::*;

fn open(head: u64) -> Room {
    Room::open(1, "rm".into(), key("mac"), None, list(head))
}

fn log(through: u64) -> Vec<Value> {
    (1..=through).map(|seq| post(seq, "Ada", "words")).collect()
}

/// Opens a room again that had these events the last time.
fn again(log: &[Value], list: InList) -> Room {
    let file = room_of(log).to_file().expect("a file");
    Room::open(2, "rm".into(), key("mac"), Some(&file), list)
}

/// A watch once went out with the last number under a wrong name. Nothing failed, and each time the whole room came again.
#[test]
fn every_call_is_this_text_and_no_other() {
    let mut room = open(1_000);
    let watch = room.watch().expect("a watch");
    assert_eq!(watch.operation, "rooms.posts_watch");
    assert_eq!(
        watch.params,
        r#"{"roomId":"rm","sinceSeq":1000,"limit":50}"#
    );
    let read = room.next_read().expect("a question");
    assert_eq!(read.operation, "rooms.read_for_user");
    assert_eq!(read.params, r#"{"roomId":"rm","sinceSeq":950,"limit":50}"#);
    assert_eq!(read.computer, key("mac"));
}

#[test]
fn a_room_that_is_up_to_date_costs_one_watch() {
    let log = log(60);
    let mut room = again(&log, list(60));
    assert_eq!(posts(&page(&room)).len(), 50);
    let watch = room.watch().expect("a watch");
    assert_eq!(asks(&watch), (60, 50));
    assert_eq!((room.next_read(), room.watch()), (None, None));
    let nothing_new = json!({"kind": "changes", "events": [], "servedSeq": 60, "canPost": false});
    assert_eq!(room.notice(watch.ticket, &bytes(&nothing_new)), Ok(true));
    assert_eq!((room.next_read(), room.watch()), (None, None));
    assert_eq!(page(&room).can_post, Some(false));
}

#[test]
fn a_room_that_isnt_in_the_list_first_asks_where_it_ends() {
    let log = log(200);
    let mut room = open(0);
    assert_eq!(room.watch(), None);
    let read = room.next_read().expect("a question");
    assert_eq!(asks(&read), (0, 1));
    room.answer(read.ticket, &bytes(&from(&log, 200, &read)))
        .expect("an answer");
    // Its first event would stand alone, far above the others.
    assert!(page(&room).rows.is_empty());
    assert!(!page(&room).is_empty);
    assert_eq!(asks(&room.watch().expect("a watch")), (200, 50));
    assert_eq!(asks(&room.next_read().expect("a question")), (150, 50));
}

#[test]
fn a_few_missing_posts_come_by_the_watch_and_many_dont() {
    let log = log(1_000);
    let mut near = again(&log[..60], list(360));
    assert_eq!(asks(&near.watch().expect("a watch")), (60, 50));
    // Whether anything comes at all, only a reading can say.
    assert_eq!(asks(&near.next_read().expect("a question")), (60, 1));

    let mut far = again(&log[..60], list(361));
    assert_eq!(asks(&far.watch().expect("a watch")), (361, 50));
    read_all(&mut far, &log, 361);
    let page = page(&far);
    let gaps = page.rows.iter().filter_map(|row| match row.key {
        RowKey::Gap(below) => Some(below),
        _ => None,
    });
    // What was held stays, and the gap is where the posts are missing.
    assert_eq!(gaps.collect::<Vec<_>>(), [0, 60]);
    assert_eq!(posts(&page).len(), 100);
}

#[test]
fn an_event_that_is_too_large_for_the_watch_is_read_and_the_watch_goes_on() {
    let log = log(10);
    let mut room = again(&log[..5], list(5));
    let watch = room.watch().expect("a watch");
    room.notice(watch.ticket, &bytes(&resync(6)))
        .expect("a notice");
    assert!(page(&room).is_behind);
    room.notice(watch.ticket, &bytes(&notice(&log[6..8])))
        .expect("a notice");
    // Until it's here, the person sees that something is missing.
    assert_eq!(short(&page(&room)), "1 2 3 4 5 .. 7 8");
    assert_eq!(room.watch(), None);
    let read = room.next_read().expect("a question");
    assert_eq!(asks(&read), (5, 1));
    room.answer(read.ticket, &bytes(&from(&log, 8, &read)))
        .expect("an answer");
    assert_eq!(short(&page(&room)), "1 2 3 4 5 6 7 8");
    assert_eq!(room.next_read(), None);
}

#[test]
fn a_resync_without_a_new_number_reads_the_members() {
    let log = log(3);
    let mut room = again(&log, list(3));
    let watch = room.watch().expect("a watch");
    room.notice(watch.ticket, &bytes(&resync(3)))
        .expect("a notice");
    let read = room.next_read().expect("a question");
    assert_eq!(asks(&read), (3, 1));
    // The page is as it was, and nothing is asked for again.
    room.answer(read.ticket, &bytes(&from(&log, 3, &read)))
        .expect("an answer");
    assert_eq!(short(&page(&room)), "1 2 3");
    assert_eq!(room.next_read(), None);
}

#[test]
fn the_members_are_read_when_somebody_comes_and_once_for_an_author_nobody_knows() {
    let mut log = log(3);
    let mut room = again(&log, list(3));
    let watch = room.watch().expect("a watch");
    let mut say = |room: &mut Room, event: Value| {
        room.notice(watch.ticket, &bytes(&notice(std::slice::from_ref(&event))))
            .expect("a notice");
        log.push(event);
        read_all(room, &log, log.len() as u64)
    };
    assert_eq!(say(&mut room, post(4, "Bo", "known")), 0);
    assert_eq!(
        say(&mut room, event(5, "enter", author("Bo"), json!({}))),
        1
    );
    assert_eq!(say(&mut room, post(6, "Zoe", "unknown")), 1);
    // The answer didn't name them. Asking again wouldn't help.
    assert_eq!(say(&mut room, post(7, "Zoe", "unknown")), 0);
    assert_eq!(
        posts(&page(&room)).last().expect("a post").author.name,
        None
    );
}

#[test]
fn older_posts_come_page_by_page_up_to_the_beginning() {
    let log = log(130);
    let mut room = room_of(&log);
    assert_eq!(short(&page(&room)).split(' ').next(), Some(".."));
    assert_eq!(room.next_read(), None, "only when the person wants them");
    room.older(80);
    assert_eq!(room.next_read(), None, "there is no such gap");
    room.older(0);
    room.older(0);
    let read = room.next_read().expect("a question");
    assert_eq!(asks(&read), (30, 50));
    assert!(matches!(
        page(&room).rows[0].what,
        Shown::Gap { is_coming: true }
    ));
    room.answer(read.ticket, &bytes(&from(&log, 130, &read)))
        .expect("an answer");
    assert_eq!(room.next_read(), None);
    assert!(matches!(
        page(&room).rows[0].what,
        Shown::Gap { is_coming: false }
    ));
    room.older(0);
    let read = room.next_read().expect("a question");
    assert_eq!(asks(&read), (0, 30));
    room.answer(read.ticket, &bytes(&from(&log, 130, &read)))
        .expect("an answer");
    assert_eq!(page(&room).rows.len(), 130);
}

/// In a room's first minute, forty come and nobody says anything. Whoever scrolls up wants to see posts.
#[test]
fn a_page_with_few_posts_is_followed_by_the_next_one_at_once() {
    let quiet = |seq| (20..=100).contains(&seq);
    let log: Vec<Value> = (1..=150)
        .map(|seq| match quiet(seq) {
            true => event(seq, "enter", author("Bo"), json!({})),
            false => post(seq, "Ada", "words"),
        })
        .collect();
    let mut room = room_of(&log);
    room.older(0);
    let read = room.next_read().expect("a question");
    assert_eq!(asks(&read), (50, 50));
    room.answer(read.ticket, &bytes(&from(&log, 150, &read)))
        .expect("an answer");
    assert_eq!(asks(&room.next_read().expect("the next one")), (0, 50));
}

/// The computers say `servedSeq: 0` when a page is empty, and leave out numbers of events that nobody gets.
#[test]
fn a_number_that_nobody_gets_is_no_gap_and_isnt_waited_for() {
    let log = [post(1, "Ada", "a"), post(2, "Ada", "b"), post(4, "Bo", "c")];
    let mut room = open(6);
    let count = read_all(&mut room, &log, 6);
    assert_eq!(count, 2, "the page, and then what is behind its last event");
    let page = page(&room);
    assert_eq!(short(&page), "1 2 4");
    assert!(!page.is_behind);
}

#[test]
fn a_silent_end_isnt_waited_for_when_the_watch_has_brought_the_rest() {
    let log = log(5);
    // Number 6 and 7 are nobody's.
    let mut room = again(&log[..3], list(7));
    let watch = room.watch().expect("a watch");
    room.notice(watch.ticket, &bytes(&notice(&log[3..])))
        .expect("a notice");
    assert!(page(&room).is_behind);
    read_all(&mut room, &log, 7);
    assert!(!page(&room).is_behind);
    room.watch_ended(watch.ticket);
    assert_eq!(asks(&room.watch().expect("a watch")), (7, 50));
}

#[test]
fn a_silent_end_of_several_numbers_is_read_to_its_last_one() {
    // Number 4 and 5 are nobody's. The one small question for the members says so only of number 4.
    let log = log(3);
    let mut room = again(&log, list(5));
    room.watch().expect("a watch");
    read_all(&mut room, &log, 5);
    assert!(!page(&room).is_behind);
}

/// This notice could mean that number 4 is nobody's. It could as well be a computer that has forgotten to say what is there.
#[test]
fn a_notice_that_goes_on_without_an_event_is_not_believed() {
    let log = log(4);
    let mut room = again(&log[..3], list(3));
    let watch = room.watch().expect("a watch");
    let silent = json!({"kind": "changes", "events": [], "servedSeq": 4});
    room.notice(watch.ticket, &bytes(&silent))
        .expect("a notice");
    assert!(page(&room).is_behind);
    read_all(&mut room, &log, 4);
    assert_eq!(short(&page(&room)), "1 2 3 4");
}

#[test]
fn a_notice_that_cant_be_read_is_made_up_for() {
    let log = log(5);
    let mut room = again(&log[..3], list(3));
    let watch = room.watch().expect("a watch");
    assert!(room.notice(watch.ticket, b"{\"kind\":").is_err());
    assert_eq!(room.watch(), None);
    assert_eq!(
        room.notice(watch.ticket, &bytes(&notice(&log[4..]))),
        Ok(false)
    );
    assert_eq!(asks(&room.next_read().expect("a question")), (3, 50));
    // Without an answer, the same question comes again.
    let mut room = again(&log[..3], list(3));
    let watch = room.watch().expect("a watch");
    assert!(room.notice(watch.ticket, b"7").is_err());
    read_all(&mut room, &log, 5);
    assert_eq!(short(&page(&room)), "1 2 3 4 5");
    assert_eq!(asks(&room.watch().expect("a watch")), (5, 50));
}

#[test]
fn a_notice_of_a_later_version_is_only_a_number() {
    let log = log(5);
    let mut room = again(&log[..3], list(3));
    let watch = room.watch().expect("a watch");
    for (notice, asked) in [
        (json!({"kind": "new"}), 0),
        (json!({"kind": "new", "servedSeq": 5}), 1),
    ] {
        assert_eq!(room.notice(watch.ticket, &bytes(&notice)), Ok(true));
        assert_eq!(read_all(&mut room, &log, 5), asked);
    }
    assert_eq!(short(&page(&room)), "1 2 3 4 5");
}

#[test]
fn an_answer_that_is_too_large_is_asked_for_in_halves() {
    let log = log(200);
    let mut room = room_of(&log);
    room.older(0);
    let mut limits = Vec::new();
    loop {
        let read = room.next_read().expect("a question");
        let (after, limit) = asks(&read);
        // The page stays next to what is there, however small it becomes.
        assert_eq!(after + limit, 150);
        limits.push(limit);
        if limit == 1 {
            break room.too_large(read.ticket);
        }
        room.too_large(read.ticket);
    }
    assert_eq!(limits, [50, 25, 12, 6, 3, 1]);
    // Nobody can bring this one, and the person is told that something is there.
    let page = page(&room);
    assert_eq!(page.rows[1].key, RowKey::Event(150));
    assert!(matches!(page.rows[1].what, Shown::Unreadable { .. }));
    // The next ones are asked for one by one at first.
    let read = room.next_read().expect("it was only one event");
    assert_eq!(asks(&read), (148, 1));
    room.answer(read.ticket, &bytes(&from(&log, 200, &read)))
        .expect("an answer");
    assert_eq!(asks(&room.next_read().expect("a question")), (146, 2));
}

#[test]
fn an_answer_belongs_to_one_opening() {
    let log = log(5);
    let mut before = open(5);
    let (watch, read) = (
        before.watch().expect("a watch"),
        before.next_read().expect("a question"),
    );
    let answer = bytes(&from(&log, 5, &read));
    let mut now = Room::open(2, "other".into(), key("mac"), None, list(5));
    let (_, asked) = (now.watch(), now.next_read());
    assert!(asked.is_some());
    assert_eq!(now.answer(read.ticket, &answer), Ok(false));
    assert_eq!(now.notice(watch.ticket, &bytes(&notice(&log))), Ok(false));
    now.failed(read.ticket);
    now.too_large(read.ticket);
    now.watch_ended(watch.ticket);
    assert_eq!(
        (now.watch(), now.next_read()),
        (None, None),
        "it still waits for its own"
    );
    assert!(page(&now).rows.is_empty());
}

#[test]
fn what_is_no_answer_says_why_and_the_question_comes_again() {
    let mut room = open(5);
    for (answer, why) in [
        ("{\"secret", "broken JSON (line 1, column 8)"),
        ("[\"secret\"]", "not an object"),
        ("{\"events\": []}", "no `snapshot` in the answer"),
        (
            "{\"events\": [], \"snapshot\": {}}",
            "no `headSeq` in the snapshot",
        ),
        (
            "{\"snapshot\": {\"headSeq\": 5}}",
            "the list `events` is missing or not a list",
        ),
    ] {
        let read = room.next_read().expect("a question");
        let error = room
            .answer(read.ticket, answer.as_bytes())
            .expect_err("no answer");
        assert_eq!(error.reason(), why);
        // An empty page would say that the room has nothing.
        assert!(!page(&room).is_empty);
    }
}

#[test]
fn a_room_is_empty_only_after_a_reading_has_said_so() {
    let mut room = open(0);
    assert!(!page(&room).is_empty);
    assert_eq!(read_all(&mut room, &[], 0), 1);
    assert!(page(&room).is_empty);
    assert_eq!(asks(&room.watch().expect("a watch")), (0, 50));

    // Something is there, and this version can't show any of it.
    let log = [event(1, "poll_open", author("Ada"), json!({}))];
    let room = room_of(&log);
    assert!(page(&room).is_empty);
}

#[test]
fn a_tap_on_an_old_post_fetches_it_with_its_neighbours() {
    let log = log(1_000);
    let mut room = room_of(&log);
    assert_eq!(room.go_to(990), Way::Here(RowKey::Event(990)));
    assert_eq!(room.go_to(0), Way::Gone);
    assert_eq!(room.go_to(300), Way::Coming);
    assert_eq!(room.go_to(300), Way::Coming);
    let read = room.next_read().expect("a question");
    assert_eq!(asks(&read), (289, 50));
    room.answer(read.ticket, &bytes(&from(&log, 1_000, &read)))
        .expect("an answer");
    assert_eq!(room.next_read(), None);
    assert_eq!(room.go_to(300), Way::Here(RowKey::Event(300)));
    let page = page(&room);
    let gaps = page
        .rows
        .iter()
        .filter(|row| matches!(row.key, RowKey::Gap(_)));
    assert_eq!((gaps.count(), page.rows.len()), (2, 102));

    // One that is near comes with the next older page, so that no small gap stays.
    assert_eq!(room.go_to(930), Way::Coming);
    assert_eq!(asks(&room.next_read().expect("a question")), (900, 50));
}

#[test]
fn a_post_beyond_the_room_waits_for_the_usual_watch() {
    let mut room = room_of(&log(2));
    let watch = room.watch().expect("a watch");
    assert_eq!(room.go_to(3), Way::Coming);
    assert_eq!(room.next_read(), None);
    room.notice(watch.ticket, &bytes(&notice(&log(3)[2..])))
        .unwrap();
    assert_eq!(room.go_to(3), Way::Here(RowKey::Event(3)));
}

/// Somebody who has to wait for a connection must know what is wanted without taking the question.
#[test]
fn a_look_says_what_a_question_would_give() {
    let list = InList {
        head: 60,
        unread: None,
    };
    let mut room = Room::open(1, "rm_1".into(), "studio".into(), None, list);
    assert!(room.needs_watch() && room.needs_reading());
    let watch = room.watch().expect("a watch");
    assert!(!room.needs_watch());
    let read = room.next_read().expect("a question");
    assert!(!room.needs_reading());
    room.failed(read.ticket);
    room.watch_ended(watch.ticket);
    assert!(room.needs_watch() && room.needs_reading());
    // Nobody knows where the room ends, so there's nowhere to watch from.
    let mut room = Room::open(2, "rm_1".into(), "studio".into(), None, InList::default());
    assert!(!room.needs_watch() && room.needs_reading());
    assert_eq!(room.watch(), None);
    assert!(room.next_read().is_some());
}

/// A computer that gives no watch still has to give what comes.
#[test]
fn a_room_without_a_watch_is_read_from_its_end() {
    let list = InList {
        head: 2,
        unread: None,
    };
    let mut room = Room::open(1, "rm_1".into(), "studio".into(), None, list);
    let watch = room.watch().expect("a watch");
    let read = room.next_read().expect("a question");
    let all = |head: u64, after: u64| {
        let events: Vec<Value> = (after + 1..=head)
            .map(|seq| post(seq, "Bo", "Hi"))
            .collect();
        answer(head, &events)
    };
    assert_eq!(room.answer(read.ticket, &bytes(&all(2, 0))), Ok(true));
    // While there is a watch, it brings what comes.
    room.catch_up();
    assert_eq!(room.next_read(), None);
    room.watch_ended(watch.ticket);
    room.catch_up();
    let read = room.next_read().expect("a question");
    assert_eq!(read.params, r#"{"roomId":"rm_1","sinceSeq":2,"limit":50}"#);
    assert_eq!(room.answer(read.ticket, &bytes(&all(5, 2))), Ok(true));
    assert!(!room.is_behind());
    assert_eq!(room.head(), Some(5));
    let watch = room.watch().expect("a watch");
    assert_eq!(watch.params, r#"{"roomId":"rm_1","sinceSeq":5,"limit":50}"#);
}
