//! Rooms as computers have them, and what comes out.

use std::sync::Arc;

use phone_rooms::{
    Ask, ComputerKey, FonsoId, InList, Millis, Page, PostRow, Room, Row, RowKey, Shown,
};
pub use serde_json::{Value, json};

/// The moment of the event with the number 0. Each further one comes a minute later.
pub const START: Millis = 1_700_000_000_000;
pub const MINUTE: Millis = 60_000;

/// `value` with the members of `more` put over its own.
pub fn with(mut value: Value, more: Value) -> Value {
    let members = value.as_object_mut().expect("an object");
    for (name, member) in more.as_object().expect("an object") {
        members.insert(name.clone(), member.clone());
    }
    value
}

/// How a room addresses a member: its session is the name in small letters.
pub fn author(name: &str) -> Value {
    json!({"kind": "member", "harness": "h", "sessionId": name.to_lowercase()})
}

pub fn person() -> Value {
    json!({"kind": "member", "harness": "ck-operator", "sessionId": "operator"})
}

pub fn event(seq: u64, kind: &str, author: Value, body: Value) -> Value {
    json!({
        "seq": seq, "kind": kind, "author": author, "body": body, "eventId": format!("ev:{seq}"),
        "createdAt": START + seq as Millis * MINUTE,
    })
}

pub fn post(seq: u64, name: &str, text: &str) -> Value {
    event(
        seq,
        "post",
        author(name),
        json!({"text": text, "mentions": [], "replyToSeq": null}),
    )
}

pub fn own(seq: u64, text: &str) -> Value {
    let body = json!({"text": text, "sendId": format!("send-{seq}")});
    event(seq, "post", person(), body)
}

pub fn agreement(seq: u64, author: Value, to: u64) -> Value {
    let body = json!({"kind": "ACK_AGREE", "note": null, "beatSeq": seq - 1, "targetSeq": to});
    with(event(seq, "signal", author, body), json!({"targetSeq": to}))
}

pub fn members() -> Value {
    let named = ["Ada", "Bo", "Cy"].map(|name| {
        json!({"identity": author(name), "agentId": format!("ag_{}", name.to_lowercase()), "displayName": name})
    });
    let mut all = named.to_vec();
    all.push(json!({"identity": person(), "displayName": "Robin"}));
    all.into()
}

/// An answer of `rooms.read_for_user`.
pub fn answer(head: u64, events: &[Value]) -> Value {
    let served = events.last().map_or(json!(0), |last| last["seq"].clone());
    json!({
        "events": events, "servedSeq": served, "canPost": true, "canAck": true,
        "snapshot": {
            "headSeq": head, "members": members(),
            "room": {"roomId": "rm", "title": "Release", "mode": "channel", "state": "active"},
        },
    })
}

pub fn notice(events: &[Value]) -> Value {
    let served = events.last().map_or(json!(0), |last| last["seq"].clone());
    json!({"kind": "changes", "events": events, "servedSeq": served, "canPost": true})
}

pub fn resync(seq: u64) -> Value {
    json!({"kind": "resync", "servedSeq": seq})
}

pub fn bytes(value: &Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

pub fn list(head: u64) -> InList {
    InList { head, unread: None }
}

pub fn key(name: &str) -> ComputerKey {
    name.into()
}

pub fn nobody(_: &FonsoId) -> Option<Arc<str>> {
    None
}

pub fn page(room: &Room) -> Page {
    room.page(nobody)
}

/// After which number a call asks, and for how many events.
pub fn asks(ask: &Ask) -> (u64, u64) {
    let params: Value = serde_json::from_str(&ask.params).expect("parameters");
    let number = |name: &str| params[name].as_u64().expect("a number");
    (number("sinceSeq"), number("limit"))
}

/// What a computer that has all these events up to `head` answers.
pub fn from(log: &[Value], head: u64, ask: &Ask) -> Value {
    let (since, limit) = asks(ask);
    let is_there = |event: &&Value| {
        let seq = event["seq"].as_u64().expect("a number");
        since < seq && seq <= head
    };
    let events: Vec<Value> = (log.iter().filter(is_there))
        .take(limit as usize)
        .cloned()
        .collect();
    answer(head, &events)
}

/// Answers everything that the room asks for, and says how often it did.
pub fn read_all(room: &mut Room, log: &[Value], head: u64) -> usize {
    for count in 0.. {
        assert!(count < 1_000, "it asks without an end");
        let Some(ask) = room.next_read() else {
            return count;
        };
        let answer = from(log, head, &ask);
        assert_eq!(room.answer(ask.ticket, &bytes(&answer)), Ok(true));
    }
    unreachable!()
}

/// A room with all of these events, just opened and read.
pub fn room_of(log: &[Value]) -> Room {
    let head = log
        .last()
        .map_or(0, |last| last["seq"].as_u64().expect("a number"));
    let mut room = Room::open(1, "rm".into(), key("mac"), None, list(head));
    read_all(&mut room, log, head);
    room
}

pub fn posts(page: &Page) -> Vec<&PostRow> {
    let posts = page.rows.iter().filter_map(|row| match &row.what {
        Shown::Post(post) => Some(&**post),
        _ => None,
    });
    posts.collect()
}

/// The rows in short: a number for an event, `..` for a gap and `NEW` for the line.
pub fn short(page: &Page) -> String {
    let one = |row: &Row| match (&row.key, row.seq) {
        (RowKey::Gap(_), _) => "..".to_owned(),
        (RowKey::New, _) => "NEW".to_owned(),
        (_, Some(seq)) => seq.to_string(),
        (_, None) => unreachable!("an event has a number"),
    };
    page.rows.iter().map(one).collect::<Vec<_>>().join(" ")
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)) % end
    }

    pub fn once_in(&mut self, times: u64) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
}

/// Runs a test with many random cases. A failing one says which it was.
pub fn cases(count: u64, mut run: impl FnMut(&mut Random)) {
    struct Name(u64);
    impl Drop for Name {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!("this was case {}", self.0);
            }
        }
    }
    for case in 0..count {
        let _name = Name(case);
        run(&mut Random(case.wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    }
}
