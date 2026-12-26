//! The recorded answers, notices and lists, as pages in a text that a person can read through.

use std::{collections::BTreeMap, fmt::Write, path::Path, sync::Arc};

use phone_rooms::{
    Answered, Author, Happened, ListedRoom, Making, MarkRead, Names, Quote, Reads, RoomFacts,
    RoomList, Row, Who,
};

use crate::{list::Facts, support::*};
use phone_rooms::{Page, PostRow, Room, RowKey, Shown};

/// Everything that is recorded, in the order of the names.
fn recorded() -> BTreeMap<String, Value> {
    let folder = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures"));
    let sums = std::fs::read_to_string(folder.join("SHA256SUMS")).expect("the checksums");
    let names = sums.lines().filter_map(|line| line.split_once("  "));
    let read = |name: &str| {
        let bytes = std::fs::read(folder.join(name)).expect("a file");
        serde_json::from_slice(&bytes).expect("JSON")
    };
    names
        .map(|(_, name)| (name.to_owned(), read(name)))
        .collect()
}

/// Goes into the envelopes in which the services keep an answer.
fn bare(mut value: &Value) -> &Value {
    for envelope in ["reply", "result"] {
        value = value.get(envelope).unwrap_or(value);
    }
    value
}

/// After which number the recorded question has asked. A file without its question begins at the beginning.
fn since(file: &Value) -> u64 {
    let params = file.get("request").unwrap_or(file).get("params");
    params
        .and_then(|params| params["sinceSeq"].as_u64())
        .unwrap_or(0)
}

/// `pages.txt` has what each recorded file shows. After a change that is meant, `PHONE_ROOMS_PAGES=write` writes the file
/// anew, and the difference is read like any other code.
#[test]
fn everything_recorded_shows_its_page() {
    let mut pages = String::from("Moments are in seconds from 1,800,000,000,000 on.\n");
    let mut kinds = [0; 5];
    for (name, file) in recorded() {
        let answer = bare(&file);
        let text = if answer.get("snapshot").is_some() {
            kinds[0] += 1;
            Some(read_page(&file, answer))
        } else if file.get("notices").is_some()
            || file.pointer("/request/method") == Some(&json!("rooms.posts_watch"))
            || file["method"] == "rooms.posts_watch"
            || name.contains("rooms.posts_watch")
        {
            kinds[1] += 1;
            Some(watched_page(&file))
        } else if file["kind"] == "post" {
            kinds[3] += 1;
            Some(written(&page(&room_of(&[file]))))
        } else if file["request"]["method"] == MarkRead::OPERATION {
            // They have a test of their own.
            kinds[4] += 1;
            None
        } else {
            kinds[2] += 1;
            Some(listed(&file).expect("a list, or nobody knows what it is"))
        };
        if let Some(text) = text {
            write!(pages, "\n== {name}\n{text}").expect("a text");
        }
    }
    // Readings, notices, lists, a single event and marks. If one is missing, its folder hasn't come along.
    assert_eq!(kinds, [23, 10, 17, 1, 3]);

    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/behaviour/pages.txt");
    if std::env::var("PHONE_ROOMS_PAGES").is_ok_and(|what| what == "write") {
        std::fs::write(path, &pages).expect("it can be written");
        println!("{pages}");
    }
    let expected = std::fs::read_to_string(path).expect("pages.txt");
    for (one, other) in pages.split("\n== ").zip(expected.split("\n== ")) {
        assert!(
            one == other,
            "another page:\n{one}\n-- expected --\n{other}"
        );
    }
    assert_eq!(pages.len(), expected.len());
}

/// A room that holds nothing yet and knows that nothing is of interest up to `since`, so that it asks as the recorded
/// question did.
fn room_since(id: &str, since: u64, head: u64) -> Room {
    let file = json!({
        "version": 2, "room": id, "computer": "mac",
        "about": {"title": null, "kind": "unknown", "state": "unknown", "fault": null},
        "can_post": null, "has_all_members": false, "members": [],
        "after": since.saturating_sub(1), "through": since, "events": [],
    });
    let file = (since > 0).then(|| bytes(&file));
    Room::open(
        1,
        id.into(),
        key("mac"),
        file.as_deref(),
        list(head.max(since)),
    )
}

/// The post of a Fonso says on which computer it was written, and the person's own says nothing.
#[test]
fn a_recorded_post_names_its_computer() {
    let recorded = recorded();
    for side in ["a", "b"] {
        let name = format!("desktop-operator-v1/rooms-read-shared-committed-{side}.json");
        let file = &recorded[&name];
        let room = read_room(file, bare(file));
        let machine = |seq| room.written_in(seq).map(|its| its.machine.to_owned());
        assert_eq!(
            (machine(2), machine(4)),
            (Some("b".repeat(32)), None),
            "{name}"
        );
    }
}

fn read_page(file: &Value, answer: &Value) -> String {
    written(&page(&read_room(file, answer)))
}

fn read_room(file: &Value, answer: &Value) -> Room {
    let id = answer
        .pointer("/snapshot/room/roomId")
        .and_then(Value::as_str);
    let id = id.expect("a room");
    let head = answer.pointer("/snapshot/headSeq").and_then(Value::as_u64);
    let since = since(file);
    let mut room = room_since(id, since, head.expect("a head"));
    let read = room.next_read().expect("a question");
    assert_eq!(asks(&read).0, since);
    // In the envelope, as the computer sends it.
    let body = bytes(&json!({"result": answer}));
    assert_eq!(room.answer(read.ticket, &body), Ok(true));
    room
}

fn watched_page(file: &Value) -> String {
    let notices = match file.get("notices") {
        Some(notices) => notices.as_array().expect("a list").clone(),
        None => vec![file.get("notice").unwrap_or(file).clone()],
    };
    let since = since(file);
    let mut room = room_since("rm", since.max(1), since.max(1));
    let watch = room.watch().expect("a watch");
    for notice in notices {
        assert_eq!(room.notice(watch.ticket, &bytes(&notice)), Ok(true));
    }
    let next = room
        .next_read()
        .map(|read| format!("then reads {}\n", read.params));
    written(&page(&room)) + &next.unwrap_or_default()
}

/// The rooms of an answer or a notice, or of a file that is a single row.
fn listed(file: &Value) -> Option<String> {
    let list = file.get("notice").unwrap_or_else(|| bare(file));
    let rows: Vec<&Value> = if let Some(rooms) = list.get("rooms") {
        rooms.as_array()?.iter().collect()
    } else if let Some(changed) = list.get("changed") {
        changed
            .as_array()?
            .iter()
            .map(|changed| &changed["row"])
            .collect()
    } else if list.get("room").is_some() {
        vec![list]
    } else {
        return None;
    };
    let rooms: Vec<phone_merge::RoomRow<Facts>> = (rows.into_iter())
        .map(|row| phone_merge::RoomRow {
            room: row["room"]["roomId"].as_str().expect("a room").into(),
            computer: key("mac"),
            silent_since: None,
            head_seq: row["headSeq"].as_u64().expect("a number"),
            last_activity: row["room"]["updatedAt"].as_i64(),
            carry: Arc::new(RoomFacts::read(&bytes(row)).expect("a row")),
        })
        .collect();
    let making = list["pending"].as_array().into_iter().flatten();
    let making: Vec<Making> = making
        .map(|entry| Making::read(&key("mac"), &bytes(entry)).expect("an entry"))
        .collect();
    let list = RoomList::new(&rooms, &making, &Reads::default());
    let mut text = String::new();
    for making in &list.making {
        let title = making.title.as_deref().unwrap_or("?");
        writeln!(
            text,
            "making {:?} {title:?}: {:?}",
            making.kind, making.state
        )
        .ok()?;
    }
    for (part, rows) in [
        ("", &list.channels),
        ("", &list.meetings),
        ("ended ", &list.ended),
    ] {
        for row in rows {
            writeln!(text, "{part}{}", listed_row(row)).ok()?;
        }
    }
    writeln!(text, "dot: {}", list.has_dot).ok()?;
    Some(text)
}

fn listed_row(row: &ListedRoom) -> String {
    let mut text = format!(
        "{:?} {:?} [{}], {:?}, at {}",
        row.kind,
        row.title.as_deref().unwrap_or("?"),
        row.room,
        row.state,
        moment(row.at)
    );
    for (what, count) in [("names you", row.names_you), ("unread", row.unread)] {
        text += &count.map_or(String::new(), |count| format!(", {what} {count:?}"));
    }
    text += &row
        .fault
        .map_or(String::new(), |fault| format!(", FAULT {fault:?}"));
    text += if row.can_post == Some(true) {
        ""
    } else {
        ", no posts"
    };
    text
}

fn moment(at: Option<i64>) -> String {
    at.map_or("?".into(), |at| {
        format!("{:.1}", (at - 1_800_000_000_000) as f64 / 1_000.0)
    })
}

fn written(page: &Page) -> String {
    let mut text = format!(
        "{:?} {:?}, {:?}, you are {:?}, posting {:?}",
        page.kind,
        page.title.as_deref().unwrap_or("?"),
        page.state,
        page.person.as_deref().unwrap_or("?"),
        page.can_post,
    );
    text += &page
        .fault
        .map_or(String::new(), |fault| format!(", FAULT {fault:?}"));
    text += &page
        .hub
        .map_or(String::new(), |hub| format!(", HUB {hub:?}"));
    text += if page.is_empty { ", empty" } else { "" };
    text += if page.is_behind { ", behind" } else { "" };
    text.push('\n');
    for row in &page.rows {
        text += &written_row(row);
    }
    text
}

fn written_row(row: &Row) -> String {
    let key = match &row.key {
        RowKey::Event(seq) => seq.to_string(),
        RowKey::Sent(id) => format!("sent {id}"),
        RowKey::Gap(below) => format!("gap {below}"),
        RowKey::New => "new".into(),
    };
    let what = match &row.what {
        Shown::Post(post) => {
            return format!("[{key}] at {} {}", moment(row.at), written_post(post));
        }
        Shown::Happened(line) => match line {
            Happened::Came(who) => format!("{} came", names(who)),
            Happened::Invited { by, whom } => format!("{} invited {}", name(by), names(whom)),
            Happened::Left(who) => format!("{} left", names(who)),
            Happened::Removed(who) => format!("{} removed", names(who)),
            Happened::Agreed(agreement) => format!("{} agreed", name(&agreement.author)),
            other => format!("{other:?}"),
        },
        other => format!("{other:?}"),
    };
    format!("[{key}] at {} - {what}\n", moment(row.at))
}

fn written_post(post: &PostRow) -> String {
    let mut text = format!("{}: {:?}", name(&post.author), post.words);
    text += if post.begins { ", begins" } else { "" };
    text += if post.ends { ", ends" } else { "" };
    text += if post.names_you { ", NAMES YOU" } else { "" };
    text += if post.is_urgent { ", urgent" } else { "" };
    text.push('\n');
    if let Some(answers) = &post.answers {
        let of = match &answers.post {
            Answered::Here { author, beginning } => format!("{}: {beginning:?}", name(author)),
            other => format!("{other:?}"),
        };
        writeln!(text, "    answers {}, {of}", answers.seq).expect("a text");
    }
    for quote in &*post.quotes {
        match quote {
            Quote::Answer {
                question,
                answer,
                form,
                at,
                channel,
                ..
            } => {
                writeln!(
                    text,
                    "    you answered {question:?} at {at:?} on {channel:?}: {answer:?}"
                )
                .expect("a text");
                for one in &**form {
                    writeln!(
                        text,
                        "      {:?} ({:?}): {:?}",
                        one.title, one.subtitle, one.chosen
                    )
                    .expect("a text");
                }
            }
            Quote::Clarification {
                question,
                words,
                at,
                channel,
                ..
            } => {
                writeln!(
                    text,
                    "    you asked back on {question:?} at {at:?} on {channel:?}: {words:?}"
                )
                .expect("a text");
            }
            Quote::Message { words } => writeln!(text, "    you wrote {words:?}").expect("a text"),
        }
    }
    for agreement in &post.agreed {
        writeln!(text, "    {} agreed", name(&agreement.author)).expect("a text");
    }
    text
}

fn name(author: &Author) -> String {
    let name = author.name.as_deref().unwrap_or("?");
    match &author.who {
        Who::You => format!("YOU ({name})"),
        Who::Member { fonso: Some(fonso) } => format!("{name} [{fonso}]"),
        Who::Member { fonso: None } => name.to_owned(),
        other => format!("{other:?}"),
    }
}

fn names(names: &Names) -> String {
    let first: Vec<String> = names.first.iter().map(name).collect();
    format!("{} +{}", first.join(", "), names.others)
}

/// The two calls that change something at a computer or make it send the whole room again, held against recorded ones.
#[test]
fn the_calls_are_those_that_the_computers_have_recorded() {
    let files = recorded();
    let recorded = |name: &str| files[name]["request"].clone();
    let mark = recorded("rooms-operator-read-v1/mark-read.json");
    let call = MarkRead {
        room: "rm_read_vector_channel".into(),
        through: 6,
    };
    assert_eq!(mark["method"], MarkRead::OPERATION);
    assert_eq!(
        serde_json::from_str::<Value>(&call.params()).expect("JSON"),
        mark["params"]
    );

    let watch = recorded("room-verified-words-v1/rooms-posts-watch.json");
    let call = room_since("rm_verified_words", 3, 3)
        .watch()
        .expect("a watch");
    assert_eq!(watch["method"], call.operation);
    // That one asked for three events at a time.
    let mut expected = watch["params"].clone();
    expected["limit"] = json!(50);
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).expect("JSON"),
        expected
    );

    let read = recorded("room-verified-words-v1/rooms-read-for-user.json");
    let call = room_since("rm_verified_words", 3, 9)
        .next_read()
        .expect("a question");
    assert_eq!(read["method"], call.operation);
    let mut expected = read["params"].clone();
    expected["limit"] = json!(1);
    assert_eq!(
        serde_json::from_str::<Value>(&call.params).expect("JSON"),
        expected
    );
}

#[test]
fn the_recorded_answers_to_a_mark_give_the_lists_numbers() {
    let files = recorded();
    let row = |name: &str| RoomFacts::read(&bytes(&files[name])).expect("a row");
    let unread = row("rooms-operator-read-v1/rooms-list-unread.json");
    let after = row("rooms-operator-read-v1/rooms-list-after-mark-read.json");
    let id = "rm_read_vector_channel".into();
    let numbers = |reads: &Reads, row: &RoomFacts| reads.numbers(&id, row, 8);
    let log = [
        post(1, "Ada", "a"),
        post(6, "Ada", "b"),
        post(7, "Ada", "c"),
        post(8, "Ada", "d"),
    ];
    let mut room = Room::open(1, id.clone(), key("mac"), None, list(8));
    read_all(&mut room, &log, 8);
    let mut reads = Reads::default();
    reads
        .seen(room.read_to(6).expect("it's there"), Some(&unread))
        .expect("a call");
    assert_eq!(numbers(&reads, &unread), (Some(2), Some(0)));
    let answer = &files["rooms-operator-read-v1/mark-read.json"]["reply"];
    reads.answered(&bytes(answer)).expect("an answer");
    assert_eq!(numbers(&reads, &unread), (Some(1), Some(0)));
    assert_eq!(numbers(&reads, &after), (Some(1), Some(0)));
}
