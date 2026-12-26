//! What stands in the rows.

use std::sync::Arc;

use phone_rooms::{
    Answered, Author, Channel, FonsoId, Happened, InList, Quote, Room, RowKey, Shown, Who,
};

use crate::support::*;

fn at(event: Value, minutes: i64) -> Value {
    with(event, json!({"createdAt": START + minutes * MINUTE}))
}

fn answering(seq: u64, name: &str, to: u64) -> Value {
    event(
        seq,
        "post",
        author(name),
        json!({"text": "yes", "replyToSeq": to}),
    )
}

/// The heads and the ends of groups: `[` begins one, `]` ends it.
fn groups(room: &Room) -> String {
    let page = page(room);
    let one = |post: &&phone_rooms::PostRow| {
        let sign = |is: bool, sign| if is { sign } else { "" };
        format!(
            "{}{}{}",
            sign(post.begins, "["),
            post.seq,
            sign(post.ends, "]")
        )
    };
    posts(&page).iter().map(one).collect::<Vec<_>>().join(" ")
}

#[test]
fn posts_of_one_author_stand_together_for_ten_minutes() {
    let room = room_of(&[
        at(post(1, "Ada", "a"), 0),
        at(post(2, "Ada", "b"), 10),
        with(
            post(3, "Ada", "c"),
            json!({"createdAt": START + 20 * MINUTE + 1}),
        ),
        at(post(4, "Bo", "d"), 20),
        at(own(5, "e"), 20),
        at(own(6, "f"), 21),
        at(own(7, "g"), 22),
        with(own(8, "h"), json!({"createdAt": null})),
    ]);
    assert_eq!(groups(&room), "[1 2] [3] [4] [5 6 7] [8]");
}

#[test]
fn only_what_is_seen_comes_between_two_posts() {
    let room = room_of(&[
        post(1, "Ada", "a"),
        agreement(2, author("Bo"), 1),
        event(3, "poll_open", author("Bo"), json!({})),
        post(4, "Ada", "b"),
        event(5, "enter", author("Cy"), json!({})),
        post(6, "Ada", "c"),
        with(post(7, "Ada", ""), json!({"body": null})),
        post(8, "Ada", "d"),
    ]);
    assert_eq!(groups(&room), "[1 4] [6] [8]");
    assert_eq!(short(&page(&room)), "1 4 5 6 7 8");
}

/// A Fonso that has moved to another computer is addressed in another way, and the members say who it is.
#[test]
fn two_addresses_of_one_fonso_are_one_author() {
    let seat = json!({"kind": "member", "harness": "seat", "sessionId": "x", "agentId": "ag_ada"});
    let room = room_of(&[
        post(1, "Ada", "a"),
        with(post(2, "", "b"), json!({"author": seat})),
    ]);
    assert_eq!(groups(&room), "[1 2]");
    let ada = Some(FonsoId::from("ag_ada"));
    let page = page(&room);
    for post in posts(&page) {
        assert_eq!(post.author.who, Who::Member { fonso: ada.clone() });
        assert_eq!(post.author.name.as_deref(), Some("Ada"));
    }
}

/// Without this, the top post would lose its face, its name and its time while somebody reads it.
#[test]
fn a_row_that_began_a_page_keeps_its_head() {
    let log: Vec<Value> = (1..=100)
        .map(|seq| match seq {
            // 51 is the first one of the newest page.
            51 => answering(51, "Ada", 50),
            40 | 90 => answering(seq, "Ada", seq - 1),
            // In between, minutes apart, one author.
            _ => at(post(seq, "Ada", "words"), 1),
        })
        .map(|event| at(event, 1))
        .collect();
    let mut room = room_of(&log);
    let answers = |room: &Room, seq: u64| {
        let page = page(room);
        let post = posts(&page)
            .into_iter()
            .find(|post| post.seq == seq)
            .expect("a post")
            .clone();
        (post.begins, post.answers.map(|answers| answers.post))
    };
    assert_eq!(answers(&room, 51), (true, Some(Answered::NotHere)));
    // What a post answers isn't said when that stands directly above it.
    assert_eq!(answers(&room, 90), (false, None));
    room.older(0);
    read_all(&mut room, &log, 100);
    // Now 50 stands directly above it. But it was said, so it stays, and is only better known.
    let (begins, answered) = answers(&room, 51);
    assert!(begins);
    assert!(matches!(answered, Some(Answered::Here { .. })));
    assert_eq!(answers(&room, 40), (false, None));
    assert!(!posts(&page(&room))[48].ends || posts(&page(&room))[49].ends);
}

#[test]
fn what_a_post_answers() {
    let long = format!("Ada → **Look**: {}", "é".repeat(100));
    let room = room_of(&[
        post(1, "Ada", &long),
        event(2, "enter", author("Cy"), json!({})),
        answering(3, "Bo", 1),
        answering(4, "Bo", 1),
        answering(5, "Bo", 2),
        answering(6, "Bo", 99),
        answering(7, "Bo", 0),
    ]);
    let page = page(&room);
    let answers: Vec<_> = posts(&page)
        .into_iter()
        .map(|post| post.answers.clone())
        .collect();
    // The last post above 3 is 1, although somebody came in between.
    assert_eq!(answers[1], None);
    let first = answers[2].as_ref().expect("an answer");
    assert_eq!(first.seq, 1);
    let Answered::Here { author, beginning } = &first.post else {
        panic!("it's here");
    };
    assert_eq!(author.name.as_deref(), Some("Ada"));
    assert_eq!(**beginning, format!("Look: {}…", "é".repeat(83)));
    // Not a post, no event at all, and nothing.
    assert_eq!(answers[3].as_ref().expect("an answer").post, Answered::Gone);
    assert_eq!(answers[4].as_ref().expect("an answer").post, Answered::Gone);
    assert_eq!(answers[5], None);
}

#[test]
fn an_agreement_is_at_its_post_and_waits_for_it() {
    let mut log: Vec<Value> = (1..=60).map(|seq| post(seq, "Ada", "words")).collect();
    log.push(agreement(61, author("Bo"), 5));
    log.push(agreement(62, author("Bo"), 60));
    let note = json!({"body": {"kind": "ACK_AGREE", "note": "But soon.", "targetSeq": 60}});
    log.push(with(agreement(63, person(), 60), note));
    log.push(agreement(64, author("Bo"), 60));
    let mut room = room_of(&log);
    let page_before = page(&room);
    assert_eq!(short(&page_before).split(' ').next_back(), Some("60"));
    let last = *posts(&page_before).last().expect("a post");
    let names: Vec<_> = last
        .agreed
        .iter()
        .map(|it| it.author.name.as_deref())
        .collect();
    assert_eq!(names, [Some("Bo"), Some("Robin")]);
    assert_eq!(last.agreed[1].note.as_deref(), Some("But soon."));
    assert!(last.you_agreed);

    room.older(0);
    read_all(&mut room, &log, 64);
    let page = page(&room);
    let post = posts(&page)[4];
    assert_eq!(
        (post.seq, post.agreed.len(), post.you_agreed),
        (5, 1, false)
    );
}

#[test]
fn signals_that_belong_to_no_post() {
    let signal = |seq, body| event(seq, "signal", author("Bo"), body);
    let room = room_of(&[
        signal(1, json!({"kind": "ACK_AGREE", "note": "Fine."})),
        signal(2, json!({"kind": "REQUEST_STAGE"})),
        signal(3, json!({"kind": "ACK_AGREE", "targetSeq": "one"})),
        signal(4, json!({"note": "?"})),
    ]);
    let page = page(&room);
    assert_eq!(short(&page), "1 3 4");
    let Shown::Happened(Happened::Agreed(agreement)) = &page.rows[0].what else {
        panic!("a quiet line");
    };
    assert_eq!(agreement.note.as_deref(), Some("Fine."));
    assert!(matches!(page.rows[1].what, Shown::Unreadable { .. }));
    assert!(matches!(page.rows[2].what, Shown::Unreadable { .. }));
}

fn names(names: &phone_rooms::Names) -> (Vec<&str>, u32) {
    let first = names
        .first
        .iter()
        .map(|author| author.name.as_deref().unwrap_or("?"));
    (first.collect(), names.others)
}

#[test]
fn neighbours_of_one_kind_are_one_quiet_line() {
    let label = |event: Value, label: &str| with(event, json!({"authorLabel": label}));
    let mut log = vec![
        event(1, "joined", author("Ada"), json!({})),
        event(2, "enter", author("Ada"), json!({})),
        event(3, "enter", author("Bo"), json!({})),
        event(4, "leave", author("Bo"), json!({"reason": "done"})),
        event(
            5,
            "leave",
            author("Cy"),
            json!({"reason": "removed_by_operator"}),
        ),
        event(6, "invite", person(), json!({"target": author("Bo")})),
        with(
            event(
                7,
                "invite",
                person(),
                json!({"target": {"agentId": "ag_new"}}),
            ),
            json!({"targetLabel": "Dee"}),
        ),
        event(8, "invite", author("Ada"), json!({"displayName": "Eve"})),
        event(9, "meeting_started", json!({"kind": "system"}), json!({})),
        event(10, "adjourn", author("Ada"), json!({})),
        event(11, "cancelled", json!({"kind": "system"}), json!({})),
        event(12, "rsvp", author("Ada"), json!({"rsvp": "accepted"})),
        event(13, "starting", json!({"kind": "system"}), json!({})),
    ];
    log.extend((14..=40).map(|seq| {
        let name = format!("N{seq}");
        label(event(seq, "enter", author(&name), json!({})), &name)
    }));
    let page = page(&room_of(&log));
    assert_eq!(short(&page), "3 4 5 7 8 9 10 11 40");
    let lines: Vec<&Happened> = (page.rows.iter())
        .map(|row| match &row.what {
            Shown::Happened(line) => line,
            other => panic!("not a quiet line: {other:?}"),
        })
        .collect();
    let Happened::Came(came) = lines[0] else {
        panic!()
    };
    assert_eq!(names(came), (vec!["Ada", "Bo"], 0));
    let Happened::Left(left) = lines[1] else {
        panic!()
    };
    assert_eq!(names(left), (vec!["Bo"], 0));
    let Happened::Removed(removed) = lines[2] else {
        panic!()
    };
    assert_eq!(names(removed), (vec!["Cy"], 0));
    let Happened::Invited { by, whom } = lines[3] else {
        panic!()
    };
    assert_eq!((&by.who, names(whom)), (&Who::You, (vec!["Bo", "Dee"], 0)));
    let Happened::Invited { by, whom } = lines[4] else {
        panic!()
    };
    assert_eq!(
        (by.name.as_deref(), names(whom)),
        (Some("Ada"), (vec!["Eve"], 0))
    );
    assert_eq!(lines[5], &Happened::Began);
    assert!(matches!(lines[6], Happened::Ended(author) if author.name.as_deref() == Some("Ada")));
    let room = Author {
        who: Who::Room,
        name: None,
    };
    assert_eq!(lines[7], &Happened::Cancelled(room));
    let Happened::Came(came) = lines[8] else {
        panic!()
    };
    assert_eq!((came.first.len(), came.others), (8, 19));
    // The key is that of the first one, and stays when more come.
    assert_eq!(page.rows[0].key, RowKey::Event(1));
}

/// The line of a new day stands above whatever row comes first in it, and only the screen knows when a day begins.
#[test]
fn every_event_brings_its_moment() {
    let log = [
        event(1, "enter", author("Ada"), json!({})),
        post(2, "Ada", "a"),
        with(post(3, "Bo", ""), json!({"body": 7})),
        event(4, "signal", author("Bo"), json!({"kind": "ACK_AGREE"})),
    ];
    let mut room = Room::open(
        1,
        "rm".into(),
        key("mac"),
        None,
        InList {
            head: 4,
            unread: Some(1),
        },
    );
    read_all(&mut room, &log, 4);
    let page = page(&room);
    // The unread one can't be read. It's a post all the same.
    assert_eq!(short(&page), "1 2 NEW 3 4");
    let minutes = page
        .rows
        .iter()
        .map(|row| row.at.map(|at| (at - START) / MINUTE));
    assert_eq!(minutes.collect::<Vec<_>>(), [1, 2, 3, 3, 4].map(Some));
}

#[test]
fn an_event_that_cant_be_read_costs_only_itself() {
    let mut events = vec![
        post(1, "Ada", "a"),
        json!("event"),
        with(post(3, "Bo", "c"), json!({"body": {"text": 7}})),
        json!({"seq": 4}),
        with(
            post(5, "Bo", "d"),
            json!({"author": null, "createdAt": "noon", "eventId": 7}),
        ),
        with(post(6, "Cy", "e"), json!({"seq": "six"})),
    ];
    events.push(post(7, "Ada", "f"));
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list(7));
    let read = room.next_read().expect("a question");
    room.answer(read.ticket, &bytes(&answer(7, &events)))
        .expect("an answer");
    assert_eq!(room.next_read(), None, "nothing is asked for again");
    let page = page(&room);
    assert_eq!(short(&page), "1 2 3 4 5 6 7");
    let unreadable = |row: &&phone_rooms::Row| matches!(row.what, Shown::Unreadable { .. });
    let seqs = page
        .rows
        .iter()
        .filter(unreadable)
        .map(|row| row.seq.expect("a number"));
    assert_eq!(seqs.collect::<Vec<_>>(), [2, 3, 4]);
    let Shown::Unreadable { author } = &page.rows[2].what else {
        panic!()
    };
    assert_eq!(author.name.as_deref(), Some("Bo"));
    assert_eq!(
        posts(&page)[1].author,
        Author {
            who: Who::Unknown,
            name: None
        }
    );
    // This one has only lost its number, and its neighbours say which it is.
    assert_eq!(posts(&page)[2].words.as_str(), "e");
}

#[test]
fn a_kind_that_nobody_knows_has_no_row_and_counts() {
    let new = |seq| event(seq, "hologram", author("Ada"), json!({"text": "?"}));
    let log = [post(1, "Ada", "a"), new(2), post(3, "Ada", "b"), new(4)];
    let room = room_of(&log);
    let page = page(&room);
    assert_eq!(short(&page), "1 3");
    assert!(!page.is_behind);
}

#[test]
fn names_come_from_the_event_then_the_phone_then_the_room() {
    let labelled = with(
        post(1, "Bo", "Bo → Label → a"),
        json!({"authorLabel": "Label"}),
    );
    let log = [
        with(labelled, json!({"body": {"text": "Label → a"}})),
        post(2, "Ada", "Phone Ada → b"),
        post(3, "Cy", "Cy → Ada: c"),
        post(4, "Cy", "Ada → d"),
        with(
            post(5, "x", "e"),
            json!({"author": {"kind": "member", "harness": "h", "sessionId": "ses_secret"}}),
        ),
        own(6, "Robin → f"),
    ];
    let phone = |fonso: &FonsoId| -> Option<Arc<str>> {
        (fonso.as_str() != "ag_cy").then(|| format!("Phone {}", &fonso.as_str()[3..]).into())
    };
    let phone = |fonso: &FonsoId| -> Option<Arc<str>> {
        match fonso.as_str() {
            "ag_ada" => Some("Phone Ada".into()),
            "ag_cy" => None,
            _ => phone(fonso),
        }
    };
    let page = room_of(&log).page(phone);
    let shown: Vec<_> = (posts(&page).into_iter())
        .map(|post| (post.author.name.as_deref(), post.words.as_str()))
        .collect();
    let expected = [
        (Some("Label"), "a"),
        (Some("Phone Ada"), "b"),
        // Whom it's for stays, and so does the name of somebody else.
        (Some("Cy"), "Ada: c"),
        (Some("Cy"), "Ada → d"),
        // An id is no name.
        (None, "e"),
        (Some("Robin"), "Robin → f"),
    ];
    assert_eq!(shown, expected);
}

#[test]
fn a_post_says_that_it_names_the_person_and_that_it_was_urgent() {
    let body = |more| with(json!({"text": "a", "mentions": []}), more);
    let log = [
        event(
            1,
            "post",
            author("Ada"),
            body(json!({"mentions": [author("Bo"), person()]})),
        ),
        event(
            2,
            "post",
            author("Ada"),
            body(json!({"urgent": true, "mentions": [author("Bo"), 7]})),
        ),
    ];
    let page = page(&room_of(&log));
    let marks: Vec<_> = posts(&page)
        .iter()
        .map(|post| (post.names_you, post.is_urgent))
        .collect();
    assert_eq!(marks, [(true, false), (false, true)]);
}

#[test]
fn the_persons_own_posts_are_known_by_their_command() {
    let again = with(
        own(3, "once more"),
        json!({"body": {"text": "b", "sendId": "send-1"}}),
    );
    let of_ada = event(
        4,
        "post",
        author("Ada"),
        json!({"text": "c", "sendId": "send-4"}),
    );
    let room = room_of(&[own(1, "a"), own(2, "b"), again, of_ada]);
    let page = page(&room);
    let keys: Vec<_> = page.rows.iter().map(|row| row.key.clone()).collect();
    let sent = |id: &str| RowKey::Sent(id.into());
    // No two rows may have the same key.
    assert_eq!(
        keys,
        [
            sent("send-1"),
            sent("send-2"),
            RowKey::Event(3),
            RowKey::Event(4)
        ]
    );
    let first = posts(&page)[0];
    assert_eq!(
        (first.send_id.as_deref(), first.event_id.as_deref()),
        (Some("send-1"), Some("ev:1"))
    );
    assert_eq!(posts(&page)[3].send_id, None);
    assert_eq!(room.arrived().collect::<Vec<_>>(), ["ev:1", "ev:2", "ev:3"]);
    assert_eq!(room.whole_since(), Some(START + MINUTE));
}

#[test]
fn quotes_of_the_person() {
    let quotes = json!([
        {"kind": "ask", "ask_id": "a", "question": "Ship?", "answer": "Yes.\n<b>", "answered_at": 5, "channel": "phone"},
        {"kind": "ask", "ask_id": "a", "question": "Ship?"},
        {"kind": "ask_clarification", "ask_id": "b", "text": "Which?", "channel": "watch"},
        {"kind": "user_message", "text": "Small."},
        {"kind": "telepathy", "text": "Hm."},
        7,
    ]);
    let quoting = |seq, quotes: Value| {
        event(
            seq,
            "post",
            author("Ada"),
            json!({"text": "a", "verifiedWords": quotes}),
        )
    };
    let many: Vec<Value> = vec![json!({"kind": "user_message", "text": "a"}); 25];
    let log = [
        quoting(1, quotes),
        quoting(2, json!("all of them")),
        quoting(3, many.into()),
    ];
    let page = page(&room_of(&log));
    let posts = posts(&page);
    // What can't be read is said.
    assert_eq!(posts[0].unreadable_quotes, 3);
    assert_eq!((posts[1].quotes.len(), posts[1].unreadable_quotes), (0, 1));
    assert_eq!((posts[2].quotes.len(), posts[2].unreadable_quotes), (20, 5));
    let [
        Quote::Answer {
            question_id,
            answer,
            at,
            channel,
            form,
            ..
        },
        Quote::Clarification {
            question,
            words,
            channel: other,
            ..
        },
        Quote::Message { words: message },
    ] = &*posts[0].quotes
    else {
        panic!("three quotes: {:?}", posts[0].quotes);
    };
    assert_eq!(question_id.as_ref().map(|id| id.as_str()), Some("a"));
    assert_eq!(
        (&**answer, *at, *channel),
        ("Yes.\n<b>", Some(5), Some(Channel::Phone))
    );
    assert!(form.is_empty());
    // A word that this version doesn't know isn't guessed.
    assert_eq!((question, &**words, *other), (&None, "Which?", None));
    assert_eq!(&**message, "Small.");
}

fn opened_with(log: &[Value], head: u64, unread: u64) -> Room {
    let list = InList {
        head,
        unread: Some(unread),
    };
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list);
    read_all(&mut room, log, head);
    room
}

#[test]
fn the_line_new_stands_above_the_first_unread_post_and_stays() {
    let log = [
        post(1, "Ada", "a"),
        post(2, "Ada", "b"),
        own(3, "mine"),
        event(4, "enter", author("Cy"), json!({})),
        post(5, "Ada", "c"),
        post(6, "Ada", "d"),
    ];
    let mut room = opened_with(&log, 6, 3);
    // Nobody counts the person's own posts as unread, nor what happened.
    assert_eq!(short(&page(&room)), "1 NEW 2 3 4 5 6");
    // Below the line, a post stands for itself.
    assert!(posts(&page(&room))[1].begins && posts(&page(&room))[0].ends);
    let watch = room.watch().expect("a watch");
    room.notice(watch.ticket, &bytes(&notice(&[post(7, "Ada", "e")])))
        .expect("a notice");
    let read = room.read_to(7).expect("it's there");
    phone_rooms::Reads::default()
        .seen(read, None)
        .expect("a call");
    assert_eq!(short(&page(&room)), "1 NEW 2 3 4 5 6 7");
    assert_eq!(short(&page(&opened_with(&log, 6, 0))), "1 2 3 4 5 6");
}

#[test]
fn the_line_new_is_not_guessed() {
    // More are unread than are here. It comes with them.
    let log: Vec<Value> = (1..=100).map(|seq| post(seq, "Ada", "a")).collect();
    let mut room = opened_with(&log, 100, 60);
    assert!(!short(&page(&room)).contains("NEW"));
    room.older(0);
    read_all(&mut room, &log, 100);
    assert!(short(&page(&room)).contains(" 40 NEW 41 "));
    // More are unread than there are,
    assert!(!short(&page(&opened_with(&log[..5], 5, 9))).contains("NEW"));
    // and something is there that may be a post or not.
    let mut odd = log[..5].to_vec();
    odd[3] = with(odd[3].clone(), json!({"kind": 7}));
    assert!(!short(&page(&opened_with(&odd, 5, 2))).contains("NEW"));
    assert!(short(&page(&opened_with(&odd, 5, 1))).contains("NEW 5"));
}

#[test]
fn what_a_room_is() {
    let mut answer = answer(1, &[post(1, "Ada", "a")]);
    answer["snapshot"]["room"] = json!({
        "title": " A\nB ", "mode": "meeting", "state": "adjourned", "hubFault": "gapped",
    });
    answer["hub"] = json!({"state": "moving"});
    answer["canPost"] = json!(false);
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list(1));
    let watch = room.watch().expect("a watch");
    let read = room.next_read().expect("a question");
    room.answer(read.ticket, &bytes(&answer))
        .expect("an answer");
    let page_now = page(&room);
    assert_eq!(page_now.title.as_deref(), Some("A B"));
    assert_eq!(page_now.kind, phone_rooms::RoomKind::Meeting);
    assert!(page_now.state.has_ended());
    assert_eq!(page_now.fault, Some(phone_rooms::Fault::Gapped));
    assert_eq!(page_now.hub, Some(phone_rooms::HubTrouble::Moving));
    assert_eq!(
        (page_now.can_post, page_now.person.as_deref()),
        (Some(false), Some("Robin"))
    );
    // A notice that says nothing about the hub says that it's back.
    room.notice(watch.ticket, &bytes(&notice(&[])))
        .expect("a notice");
    assert_eq!((page(&room).hub, page(&room).can_post), (None, Some(true)));
}

#[test]
fn whatever_comes_from_others_has_a_limit() {
    let name = "N".repeat(500);
    let long = with(
        post(1, "Ada", &"a".repeat(100_000)),
        json!({"authorLabel": name}),
    );
    let page = page(&room_of(&[long]));
    let post = posts(&page)[0];
    assert_eq!((post.words.as_str().len(), post.is_cut), (65_536, true));
    assert_eq!(
        post.author.name.as_ref().expect("a name").chars().count(),
        80
    );

    // Believed, this number would make the room wait for ever for what comes after it.
    let far = with(self::post(3, "Ada", "a"), json!({"seq": u64::MAX}));
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list(3));
    let read = room.next_read().expect("a question");
    let answer = with(
        answer(3, &[self::post(2, "Ada", "a"), far]),
        json!({"servedSeq": u64::MAX}),
    );
    room.answer(read.ticket, &bytes(&answer))
        .expect("an answer");
    assert_eq!(short(&self::page(&room)), "2 3");
    assert_eq!(asks(&room.watch().expect("a watch")), (3, 50));
}
