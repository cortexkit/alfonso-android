//! What is kept on the disk.

use phone_rooms::{Page, Room, RowKey, Shown};

use crate::support::*;

fn open(file: &[u8], head: u64) -> Room {
    Room::open(2, "rm".into(), key("mac"), Some(file), list(head))
}

/// Everything that a room can hold.
fn full() -> Vec<Value> {
    let quotes = json!([
        {"kind": "ask", "ask_id": "a", "question": "Ship?", "answer": "Yes.", "answered_at": 5, "channel": "phone",
         "form_answers": [{"title": "A", "subtitle": "B", "selected_options": [{"label": "C"}]}, {"title": "D"}]},
        {"kind": "ask_clarification", "ask_id": "a", "text": "Why?", "channel": "apps"},
        {"kind": "user_message", "text": "Small."}, 7,
    ]);
    let body = json!({"text": "a", "verifiedWords": quotes, "urgent": true, "mentions": [person()], "replyToSeq": 1});
    vec![
        event(1, "enter", author("Ada"), json!({})),
        with(
            event(2, "invite", person(), json!({"target": author("Bo")})),
            json!({"targetLabel": "B"}),
        ),
        event(3, "leave", author("Bo"), json!({})),
        event(
            4,
            "leave",
            author("Bo"),
            json!({"reason": "removed_by_operator"}),
        ),
        event(5, "meeting_started", json!({"kind": "system"}), json!({})),
        event(6, "post", author("Ada"), body),
        with(post(7, "Bo", "x"), json!({"body": null, "author": null})),
        event(8, "poll_open", author("Ada"), json!({})),
        agreement(9, person(), 6),
        event(
            11,
            "signal",
            author("Bo"),
            json!({"kind": "ACK_AGREE", "note": "Fine."}),
        ),
        event(12, "adjourn", author("Ada"), json!({})),
        event(13, "cancelled", author("Ada"), json!({})),
        with(own(14, "mine"), json!({"authorLabel": "Robin"})),
    ]
}

/// Newer computers say with a post where its author was. The phone needs it for the files that the post names, also in the kept copy.
#[test]
fn a_post_says_on_which_machine_it_was_written() {
    let on = |computer: Value| {
        let mut author = author("Ada");
        author["computer"] = computer;
        author
    };
    let post = |seq, author| event(seq, "post", author, json!({"text": "a"}));
    let before = room_of(&[
        post(1, on(json!({"id": "aa11", "name": "studio"}))),
        post(2, on(json!({"id": "bb22"}))),
        post(3, author("Ada")),
        post(4, on(json!("aa11"))),
        own(5, "mine"),
    ]);
    let after = open(&before.to_file().expect("a file"), 5);
    for room in [&before, &after] {
        let machine = |seq| room.written_in(seq).map(|its| its.machine);
        assert_eq!(
            (1..=5).map(machine).collect::<Vec<_>>(),
            [Some("aa11"), Some("bb22"), None, None, None]
        );
        let its = room.written_in(1).expect("a place");
        assert!(!its.harness.is_empty() && !its.session.is_empty());
    }
}

#[test]
fn a_room_comes_back_as_it_was() {
    let before = room_of(&full());
    let file = before.to_file().expect("a file");
    let after = open(&file, 14);
    assert_eq!(page(&before), page(&after));
    // The same room gives the same bytes, so a store can see that nothing has changed.
    assert_eq!(after.to_file(), Some(file));
}

#[test]
fn it_keeps_the_newest_fifty() {
    let log: Vec<Value> = (1..=120).map(|seq| post(seq, "Ada", "a")).collect();
    let mut before = room_of(&log);
    before.older(0);
    read_all(&mut before, &log, 120);
    let page = page(&open(&before.to_file().expect("a file"), 120));
    assert_eq!(page.rows.len(), 51);
    assert_eq!(
        (&page.rows[0].key, &page.rows[1].key),
        (&RowKey::Gap(0), &RowKey::Event(71))
    );
}

#[test]
fn it_never_takes_more_than_its_share_of_the_disk() {
    let words = "é\"".repeat(4_000);
    let log: Vec<Value> = (1..=50).map(|seq| post(seq, "Ada", &words)).collect();
    let file = room_of(&log).to_file().expect("a file");
    assert!((110_000..=128_000).contains(&file.len()), "{}", file.len());
    let page_after = page(&open(&file, 50));
    let kept = posts(&page_after).len();
    assert!((5..50).contains(&kept), "{kept}");
    assert_eq!(posts(&page_after)[kept - 1].seq, 50);
    assert_eq!(page_after.rows[0].key, RowKey::Gap(0));

    let huge = [post(1, "Ada", &"\"".repeat(65_000))];
    assert_eq!(room_of(&huge).to_file(), None);
}

#[test]
fn of_too_many_members_it_keeps_those_whose_names_are_needed() {
    let crowd = |count: u64| -> Value {
        let mut all = members();
        all.as_array_mut().expect("a list").extend((0..count).map(|number| {
            json!({"identity": {"harness": "h", "sessionId": format!("ses_{number}")}, "displayName": "Somebody"})
        }));
        all
    };
    let log = [post(1, "Bo", "a"), own(2, "b")];
    for (count, asked) in [(10, 0), (900, 1)] {
        let mut answer = answer(2, &log);
        answer["snapshot"]["members"] = crowd(count);
        let mut before = Room::open(1, "rm".into(), key("mac"), None, list(2));
        let read = before.next_read().expect("a question");
        before
            .answer(read.ticket, &bytes(&answer))
            .expect("an answer");
        let file = before.to_file().expect("a file");
        assert!(file.len() < 40_000);
        let mut after = open(&file, 2);
        assert_eq!(page(&before), page(&after));
        // The others are read again, or the person couldn't name them.
        assert_eq!(read_all(&mut after, &log, 2), asked);
    }
}

#[test]
fn a_file_that_cant_be_read_is_an_empty_room() {
    let file = room_of(&full()).to_file().expect("a file");
    let text = String::from_utf8(file.clone()).expect("a text");
    let broken = [
        String::new(),
        "7".into(),
        text[..text.len() / 2].into(),
        text.replace("\"version\":2", "\"version\":1"),
        text.replace("\"room\":\"rm\"", "\"room\":\"other\""),
        text.replace("\"seq\":3", "\"seq\":9"),
        text.replace("\"through\":14", "\"through\":13"),
        text.replace("\"through\":14", "\"through\":0"),
        text.replace("\"through\":14", "\"through\":-1"),
        format!("{text}{}", " ".repeat(200_000)),
    ];
    let nothing: Page = page(&Room::open(1, "rm".into(), key("mac"), None, list(14)));
    for (number, broken) in broken.iter().enumerate() {
        assert_ne!(*broken, text, "{number}");
        let room = open(broken.as_bytes(), 14);
        assert_eq!(page(&room), nothing, "{number}");
    }
    assert!(!page(&open(&file, 14)).rows.is_empty());
}

#[test]
fn a_spoilt_file_never_stops_the_phone() {
    let file = room_of(&full()).to_file().expect("a file");
    cases(3_000, |random| {
        let mut bytes = file.clone();
        for _ in 0..=random.below(3) {
            let at = random.below(bytes.len() as u64) as usize;
            match random.below(3) {
                0 => bytes[at] = random.below(256) as u8,
                1 => bytes[at] = *random.one_of(b"{}[]\",:0189\\"),
                _ => {
                    bytes.remove(at);
                }
            }
        }
        let mut room = open(&bytes, 14);
        let _ = page(&room);
        read_all(&mut room, &full(), 14);
        let page = page(&room);
        assert!(
            page.rows
                .iter()
                .any(|row| matches!(row.what, Shown::Post(_)))
        );
    });
}

#[test]
fn what_may_come_from_a_log_that_is_gone_isnt_kept_anew() {
    let file = room_of(&full()).to_file().expect("a file");
    let room = Room::open(2, "rm".into(), key("laptop"), Some(&file), list(14));
    assert_eq!(room.to_file(), None);
    assert_eq!(
        Room::open(1, "rm".into(), key("mac"), None, list(0)).to_file(),
        None
    );
}
