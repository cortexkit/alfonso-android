//! A room of 2,000 events, read by watches, pages, gaps and taps in any order, from computers that lag behind, whose lists
//! are old, and which keep some numbers for themselves for good. Whatever happens, nothing is missing in silence, nothing is
//! there twice, and nothing moves.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use phone_rooms::{Ask, InList, Page, Room, Row, RowKey, Shown, Ticket, Way, Who};

use crate::support::*;

const EVENTS: u64 = 2_000;

fn random_log(random: &mut Random) -> Vec<Value> {
    let mut log = Vec::new();
    let mut at = START;
    for seq in 1..=EVENTS {
        if random.once_in(25) {
            // Some numbers belong to events that failed the room's checks. Nobody ever gets them.
            continue;
        }
        at += random.below(8) as i64 * MINUTE;
        let who = match random.below(5) {
            0 => person(),
            1 | 2 => author("Ada"),
            3 => author("Bo"),
            _ => {
                json!({"kind": "member", "agentId": "ag_ada", "harness": "seat", "sessionId": "ag_ada"})
            }
        };
        let earlier = seq.saturating_sub(1 + random.below(90)).max(1);
        let one = match random.below(24) {
            0 | 1 => event(seq, "enter", who, json!({})),
            2 => event(seq, "leave", who, json!({})),
            3 => event(seq, "poll_open", who, json!({"text": "?"})),
            4 | 5 => agreement(seq, who, earlier),
            // Answered before it's there, as far as the phone can tell.
            6 => agreement(seq, who, (seq + random.below(5)).min(EVENTS)),
            7 => event(seq, "post", who, json!({"text": 7})),
            8 => event(
                seq,
                "post",
                who,
                json!({"text": "yes", "replyToSeq": earlier}),
            ),
            9 => event(
                seq,
                "post",
                who,
                json!({"text": "own", "sendId": format!("s{seq}")}),
            ),
            _ => event(seq, "post", who, json!({"text": format!("number {seq}")})),
        };
        log.push(with(one, json!({"createdAt": at})));
    }
    log
}

fn seq_of(event: &Value) -> u64 {
    event["seq"].as_u64().expect("a number")
}

/// Whether an event has to be seen. Written down here once more on purpose, and not taken from the crate.
fn is_seen(event: &Value) -> bool {
    !matches!(event["kind"].as_str(), Some("poll_open" | "signal"))
}

struct Computer {
    name: &'static str,
    head: u64,
    /// What the list says, which may be old.
    listed: u64,
}

struct World {
    log: Vec<Value>,
    seen: BTreeSet<u64>,
    computers: Vec<Computer>,
    at: usize,
    room: Room,
    opening: u64,
    /// The open watch, and up to where it has brought the events.
    watch: Option<(Ticket, u64)>,
    /// The question that is out, and the head of its computer when it was asked.
    reading: Option<(Ask, u64)>,
    late: Vec<(Ask, Value)>,
    /// What the last answer said about the end of the room.
    answered: u64,
    before: Page,
    new_beginnings: usize,
}

impl World {
    fn new(random: &mut Random) -> Self {
        let log = random_log(random);
        let seen = log
            .iter()
            .filter(|event| is_seen(event))
            .map(seq_of)
            .collect();
        let head = 1 + random.below(EVENTS);
        let computers = vec![
            Computer {
                name: "studio",
                head,
                listed: 0,
            },
            Computer {
                name: "laptop",
                head: head.saturating_sub(random.below(200)),
                listed: 0,
            },
        ];
        let room = Room::open(1, "rm".into(), key("studio"), None, list(0));
        let before = page(&room);
        Self {
            log,
            seen,
            computers,
            at: 0,
            room,
            opening: 1,
            watch: None,
            reading: None,
            late: Vec::new(),
            answered: 0,
            before,
            new_beginnings: 0,
        }
    }

    fn head(&self) -> u64 {
        self.computers[self.at].head
    }

    fn events_after(&self, after: u64, most: usize) -> Vec<Value> {
        let events = self.log.iter().filter(|event| {
            let seq = seq_of(event);
            after < seq && seq <= self.head()
        });
        events.take(most).cloned().collect()
    }

    fn step(&mut self, random: &mut Random) {
        match random.below(24) {
            0..=2 => {
                let computer = &mut self.computers[random.below(2) as usize];
                computer.head = (computer.head + random.below(30)).min(EVENTS);
            }
            3 => {
                let computer = &mut self.computers[random.below(2) as usize];
                // Sometimes the list says nothing, and mostly it's behind.
                computer.listed = computer.head.saturating_sub(random.below(90));
            }
            4..=9 => self.answers(random),
            10..=14 => self.watches(random),
            15..=18 => self.the_person_scrolls(random),
            19 => {
                self.at = 1 - self.at;
                let computer = &self.computers[self.at];
                self.room.taken_over(key(computer.name), computer.listed);
                self.forget_questions();
            }
            20 => {
                if let Some((ticket, _)) = self.watch.take() {
                    self.room.watch_ended(ticket);
                    self.room.list_says(self.computers[self.at].listed);
                }
            }
            21 if random.once_in(6) => self.is_opened_again(random),
            _ => {
                // Something that nobody waits for any more changes nothing.
                if let Some((ask, answer)) = self.late.pop() {
                    let before = page(&self.room);
                    assert_eq!(self.room.answer(ask.ticket, &bytes(&answer)), Ok(false));
                    assert_eq!(self.room.notice(ask.ticket, &bytes(&answer)), Ok(false));
                    assert_eq!(before, page(&self.room));
                }
            }
        }
    }

    fn forget_questions(&mut self) {
        if let Some((ask, head)) = self.reading.take() {
            let answer = from(&self.log, head, &ask);
            self.late.push((ask, answer));
        }
        self.watch = None;
    }

    fn answers(&mut self, random: &mut Random) {
        let Some((ask, head)) = self.reading.take() else {
            let ask = self.room.next_read();
            self.reading = ask.map(|ask| (ask, self.head()));
            assert_eq!(self.room.next_read(), None, "one question at a time");
            return;
        };
        let (_, limit) = asks(&ask);
        match random.below(12) {
            0 => self.room.failed(ask.ticket),
            1 if limit > 1 => self.room.too_large(ask.ticket),
            2 => assert!(self.room.answer(ask.ticket, b"{\"events\":").is_err()),
            _ => {
                let answer = from(&self.log, head, &ask);
                self.answered = head;
                assert_eq!(self.room.answer(ask.ticket, &bytes(&answer)), Ok(true));
                self.late.push((ask, answer));
            }
        }
    }

    fn watches(&mut self, random: &mut Random) {
        if let Some(ask) = self.room.watch() {
            let (since, _) = asks(&ask);
            assert!(
                since <= self.head(),
                "a watch from beyond the end hears nothing"
            );
            self.watch = Some((ask.ticket, since));
        }
        let Some((ticket, at)) = self.watch else {
            return;
        };
        let events = self.events_after(at, 1 + random.below(50) as usize);
        let Some(last) = events.last() else {
            return;
        };
        let through = seq_of(last);
        let mut is_open = true;
        match random.below(10) {
            0 => {
                let told = self.room.notice(ticket, &bytes(&resync(through)));
                is_open = told.expect("a notice");
            }
            1 => {
                assert!(self.room.notice(ticket, b"[").is_err());
                is_open = false;
            }
            2 => {
                // Only something else has changed.
                let same = json!({"kind": "changes", "events": [], "servedSeq": at});
                assert_eq!(self.room.notice(ticket, &bytes(&same)), Ok(true));
                return;
            }
            _ => {
                let told = self.room.notice(ticket, &bytes(&notice(&events)));
                assert_eq!(told, Ok(true));
            }
        }
        self.watch = is_open.then_some((ticket, through));
        if !is_open {
            assert_eq!(self.room.watch(), None, "first it reads what it has missed");
        }
    }

    fn the_person_scrolls(&mut self, random: &mut Random) {
        let gaps: Vec<u64> = (self.before.rows.iter())
            .filter_map(|row| match row.key {
                RowKey::Gap(below) => Some(below),
                _ => None,
            })
            .collect();
        if random.once_in(4) {
            let seq = 1 + random.below(EVENTS);
            if let Way::Here(key) = self.room.go_to(seq) {
                assert!(page(&self.room).rows.iter().any(|row| row.key == key));
            }
        } else if !gaps.is_empty() {
            self.room.older(*random.one_of(&gaps));
        }
    }

    fn is_opened_again(&mut self, random: &mut Random) {
        let file = self.room.to_file();
        self.forget_questions();
        self.opening += 1;
        self.at = random.below(2) as usize;
        let computer = &self.computers[self.at];
        let in_list = InList {
            head: computer.listed,
            unread: Some(random.below(60)),
        };
        let key = key(computer.name);
        self.room = Room::open(self.opening, "rm".into(), key, file.as_deref(), in_list);
        self.before = page(&self.room);
    }

    /// Holds the page against the log and against the page before.
    fn check(&mut self) {
        let now = page(&self.room);
        self.nothing_is_missing_in_silence(&now);
        let had_events = self.before.rows.iter().any(|row| row.seq.is_some());
        let first = self.before.rows.iter().find_map(first_seq);
        if had_events && !now.rows.iter().any(|row| row.seq.is_some()) {
            // Only a computer that has none of all this may make the room begin anew.
            assert!(
                first.expect("an event") > self.answered,
                "everything is gone"
            );
            self.new_beginnings += 1;
        } else {
            nothing_has_moved(&self.before, &now);
        }
        self.before = now;
    }

    fn nothing_is_missing_in_silence(&self, page: &Page) {
        let keys: HashSet<&RowKey> = page.rows.iter().map(|row| &row.key).collect();
        assert_eq!(keys.len(), page.rows.len(), "a key is there twice");
        // The last number that was seen, or `None` behind a gap.
        let mut last = Some(0);
        for row in &page.rows {
            let (Some(first), Some(through)) = (first_seq(row), row.seq) else {
                last = if row.key == RowKey::New { last } else { None };
                continue;
            };
            assert!(first <= through && last.is_none_or(|last| last < first));
            if let Some(last) = last {
                let missing: Vec<_> = self.seen.range(last + 1..first).collect();
                assert!(missing.is_empty(), "{missing:?} missing before {first}");
            }
            if !matches!(row.what, Shown::Happened(_)) {
                assert!(self.seen.contains(&first) && first == through);
            }
            last = Some(through);
        }
    }

    /// Reads to the end and to the beginning, with nothing in the way any more.
    fn finish(&mut self) {
        // In the end the computer has whatever the other one had, or its rows would go on past its end.
        let head = self.computers.iter().map(|computer| computer.head).max();
        let head = head.expect("a computer");
        self.computers[self.at].head = head;
        if let Some((ask, _)) = self.reading.take() {
            self.room.failed(ask.ticket);
        }
        for round in 0.. {
            assert!(round < 1_000, "it never comes to an end");
            read_all(&mut self.room, &self.log, head);
            if let Some(ask) = self.room.watch() {
                self.watch = Some((ask.ticket, asks(&ask).0));
            }
            let (ticket, at) = self.watch.expect("a watch");
            let events = self.events_after(at, 50);
            if let Some(last) = events.last() {
                assert_eq!(self.room.notice(ticket, &bytes(&notice(&events))), Ok(true));
                self.watch = Some((ticket, seq_of(last)));
            }
            self.check();
            let gap = self.before.rows.iter().rev().find_map(|row| match row.key {
                RowKey::Gap(below) => Some(below),
                _ => None,
            });
            match gap {
                Some(gap) => self.room.older(gap),
                None if events.is_empty() => break,
                None => {}
            }
        }
        self.everything_is_there(head);
    }

    fn everything_is_there(&self, head: u64) {
        let last = self.before.rows.iter().rev().find_map(|row| row.seq);
        assert_eq!(
            last.unwrap_or(0),
            self.seen.range(..=head).last().copied().unwrap_or(0)
        );
        assert!(!self.before.is_behind);
        // Each agreement is at its post, once for each who agreed.
        let mut agreed: BTreeMap<u64, BTreeSet<String>> = BTreeMap::new();
        for event in self.log.iter().filter(|event| seq_of(event) <= head) {
            if event["kind"] == "signal" {
                let author = &event["author"];
                let id = author["agentId"].as_str().map(str::to_owned);
                let id = id.unwrap_or_else(|| {
                    format!("ag_{}", author["sessionId"].as_str().expect("a session"))
                });
                let to = event["targetSeq"].as_u64().expect("a number");
                agreed.entry(to).or_default().insert(id);
            }
        }
        for post in posts(&self.before) {
            let who = post
                .agreed
                .iter()
                .map(|agreement| match &agreement.author.who {
                    Who::You => "ag_operator".to_owned(),
                    Who::Member { fonso: Some(fonso) } => fonso.as_str().to_owned(),
                    other => panic!("nobody else is there: {other:?}"),
                });
            let who: Vec<String> = who.collect();
            let expected = agreed.remove(&post.seq).unwrap_or_default();
            assert_eq!(who.len(), expected.len(), "at {}", post.seq);
            assert_eq!(who.into_iter().collect::<BTreeSet<_>>(), expected);
        }
    }
}

fn first_seq(row: &Row) -> Option<u64> {
    match (&row.key, &row.what) {
        (RowKey::Event(seq), _) => Some(*seq),
        (_, Shown::Post(post)) => Some(post.seq),
        _ => None,
    }
}

/// Everything that was there stands where it stood, and rows come in only at the end or where a gap was.
fn nothing_has_moved(before: &Page, now: &Page) {
    let mut rest = now.rows.iter();
    let mut may_come_in = true;
    let last_before = before.rows.iter().rposition(|row| row.seq.is_some());
    for (index, old) in before.rows.iter().enumerate() {
        if old.seq.is_none() {
            // A gap can go or become smaller, and the line comes in once.
            may_come_in |= old.key != RowKey::New;
            continue;
        }
        let new = loop {
            let new = rest.next().expect("a row is gone");
            if new.key == old.key {
                break new;
            }
            let may = may_come_in || new.key == RowKey::New;
            assert!(may, "{:?} has come in before {:?}", new.key, old.key);
        };
        may_come_in = false;
        assert!(old.seq <= new.seq);
        assert!(old.seq == new.seq || Some(index) == last_before);
        if let (Shown::Post(old), Shown::Post(new)) = (&old.what, &new.what) {
            let is_first_unread = now.rows.iter().any(|row| row.key == RowKey::New);
            assert!(old.begins == new.begins || (new.begins && is_first_unread));
            assert!(old.ends == new.ends || Some(index) == last_before || is_first_unread);
            assert_eq!(old.answers.is_some(), new.answers.is_some());
            assert_eq!(old.words, new.words);
        }
    }
}

#[test]
fn a_random_room_hides_nothing_doubles_nothing_and_moves_nothing() {
    let (mut rows, mut beginnings) = (0, 0);
    cases(10, |random| {
        let mut world = World::new(random);
        for _ in 0..500 {
            world.step(random);
            world.check();
        }
        rows += world.before.rows.len();
        beginnings += world.new_beginnings;
        world.finish();
    });
    assert!(rows > 10 * 100, "the rooms are too small: {rows}");
    assert!(beginnings > 0, "no computer was ever too far behind");
}
