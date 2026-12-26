//! A phone for the tests: the pages with a clock, two screens that keep a copy, and short words for what computers say.
//! All names are invented.

use std::{collections::HashSet, fmt::Debug};

use phone_views::{
    ApprovalKey, Asked, BellFacts, BellOrder, Change, ComputerKey, Content, HomeFacts, HomeRow,
    Input, Keyed, ListChange, NeedsKey, NeedsRow, Now, Output, PairedComputer, Part, Reach, Saved,
    Speech, StoreAction, StyledText, ViewId, Views,
};
pub use serde_json::{Value, json as value};

pub const SECOND: i64 = 1_000;
pub const HOUR: i64 = 3_600 * SECOND;
pub const DAY: i64 = 24 * HOUR;
/// The time of day at which every test begins.
pub const START: i64 = 1_800_000_000_000;

/// A page as a screen keeps it: it gets batches and never sees the page itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen<R, F> {
    pub rows: Vec<R>,
    pub facts: F,
    pub revision: u64,
    /// How many rows the last batch has changed.
    pub drawn: usize,
}

impl<R: Keyed + Clone, F> Screen<R, F> {
    pub fn show(&mut self, change: ListChange<R>, facts: F, revision: u64) {
        assert!(revision > self.revision, "a revision came twice");
        self.revision = revision;
        self.facts = facts;
        match change {
            ListChange::Fresh(rows) => {
                self.drawn = rows.len();
                self.rows = rows;
            }
            ListChange::Changes(steps) => {
                self.drawn = steps.len();
                for step in steps {
                    self.step(step);
                }
            }
        }
        let keys: HashSet<&R::Key> = self.rows.iter().map(Keyed::key).collect();
        assert_eq!(keys.len(), self.rows.len(), "a key is on the page twice");
    }

    fn step(&mut self, step: Change<R>) {
        let place = |rows: &[R], key: &R::Key| {
            (rows.iter().position(|row| row.key() == key)).expect("the row is there")
        };
        match step {
            Change::Remove(key) => {
                self.rows.remove(place(&self.rows, &key));
            }
            Change::Put { after, row } => {
                let index = after.map_or(0, |after| place(&self.rows, &after) + 1);
                self.rows.insert(index, row);
            }
            Change::Replace(row) => {
                let index = place(&self.rows, row.key());
                self.rows[index] = row;
            }
        }
    }
}

pub struct Phone {
    pub views: Views,
    pub now: Now,
    pub home: Screen<HomeRow, HomeFacts>,
    pub bell: Screen<NeedsRow, BellFacts>,
    /// What the last input has given.
    pub output: Output,
    /// Everything that was to be stored so far.
    pub stored: Vec<StoreAction>,
}

impl Phone {
    /// A phone that is paired with these computers and hasn't reached them yet.
    pub fn starts(saved: Saved, computers: &[&str]) -> Self {
        let mut phone = Self {
            views: Views::new(saved),
            now: Now {
                steady: 0,
                real: START,
            },
            home: Screen {
                rows: Vec::new(),
                facts: HomeFacts::default(),
                revision: 0,
                drawn: 0,
            },
            bell: Screen {
                rows: Vec::new(),
                facts: BellFacts::default(),
                revision: 0,
                drawn: 0,
            },
            output: Output::default(),
            stored: Vec::new(),
        };
        phone.pairs(computers);
        phone
    }

    /// A phone that reaches all of its computers.
    pub fn with(computers: &[&str]) -> Self {
        let mut phone = Self::starts(Saved::default(), computers);
        for computer in computers {
            phone.reach(computer, Reach::Answering);
        }
        phone
    }

    pub fn handle(&mut self, input: Input) -> &mut Self {
        self.output = self.views.handle(input, self.now);
        self.stored.extend(self.output.store.iter().cloned());
        self
    }

    pub fn pairs(&mut self, computers: &[&str]) -> &mut Self {
        let paired = computers.iter().map(|key| paired(key)).collect();
        self.handle(Input::Computers(paired))
    }

    pub fn reach(&mut self, computer: &str, reach: Reach) -> &mut Self {
        let computer = computer.into();
        self.handle(Input::Reach { computer, reach })
    }

    pub fn begin(&mut self, computer: &str, part: Part) -> Asked {
        let begun = self.views.begin(&computer.into(), part);
        begun.expect("it's paired").asked
    }

    pub fn answer(&mut self, computer: &str, part: Part, asked: Asked, body: &Value) -> &mut Self {
        self.handle(Input::Answer {
            computer: computer.into(),
            part,
            asked,
            bodies: vec![body.to_string().into_bytes()],
        })
    }

    /// Reads a part, and gets the answer at once.
    pub fn reads(&mut self, computer: &str, part: Part, body: &Value) -> &mut Self {
        let asked = self.begin(computer, part);
        self.answer(computer, part, asked, body)
    }

    pub fn notice(&mut self, computer: &str, part: Part, body: &Value) -> &mut Self {
        self.handle(Input::Notice {
            computer: computer.into(),
            part,
            body: body.to_string().into_bytes(),
        })
    }

    pub fn restores(
        &mut self,
        computer: &str,
        part: Part,
        body: &[u8],
        last_answer: i64,
    ) -> &mut Self {
        self.handle(Input::Restored {
            computer: computer.into(),
            part,
            body: body.to_vec(),
            last_answer,
        })
    }

    /// Time goes by, and nothing else happens.
    pub fn waits(&mut self, span: i64) -> &mut Self {
        self.now.steady += span;
        self.now.real += span;
        self.handle(Input::Tick)
    }

    /// Sleeps until the moment that the last output has named.
    pub fn sleeps(&mut self) -> &mut Self {
        let wake_at = self.output.wake_at.expect("a moment to wake at");
        self.waits(wake_at - self.now.steady)
    }

    /// The screens take what is new. Returns how many batches there were.
    pub fn draws(&mut self) -> usize {
        let mut batches = 0;
        // The list of rooms has a test world of its own, in the crate of the work loop.
        let _ = self.views.take(ViewId::Rooms);
        for view in [ViewId::Home, ViewId::NeedsYou] {
            let Some(batch) = self.views.take(view.clone()) else {
                continue;
            };
            batches += 1;
            assert_eq!(batch.view, view);
            match batch.content {
                Content::Home(rows, facts) => self.home.show(rows, facts, batch.revision),
                Content::NeedsYou(rows, facts) => self.bell.show(rows, facts, batch.revision),
                _ => {
                    unreachable!("it isn't asked for here")
                }
            }
            assert_eq!(self.views.take(batch.view), None, "a second batch waits");
        }
        batches
    }

    /// The row of a Fonso on the home page as it is now.
    pub fn fonso(&mut self, fonso: &str) -> HomeRow {
        self.draws();
        (self.home.rows.iter())
            .find(|row| row.fonso.as_str() == fonso)
            .cloned()
            .expect("the Fonso is on the page")
    }

    pub fn dock(&mut self) -> Vec<&str> {
        self.draws();
        self.home
            .rows
            .iter()
            .map(|row| row.fonso.as_str())
            .collect()
    }

    /// The row of the bell with this id, whatever it is.
    pub fn need(&mut self, id: &str) -> NeedsRow {
        self.draws();
        (self.bell.rows.iter())
            .find(|row| id_of(&row.key) == id)
            .cloned()
            .expect("it's in the bell")
    }

    /// The ids in the bell from top to bottom.
    pub fn needs(&mut self) -> Vec<&str> {
        self.draws();
        self.bell.rows.iter().map(|row| id_of(&row.key)).collect()
    }

    /// Whether the last output wants this part to be read.
    pub fn wants(&self, computer: &str, part: Part) -> bool {
        self.output.read_anew.contains(&(computer.into(), part))
    }

    /// The last body that was stored of a part, and how many there were.
    pub fn stored_part(&self, computer: &str, wanted: Part) -> (usize, Vec<u8>) {
        let bodies = self.stored.iter().filter_map(|action| match action {
            StoreAction::Part {
                computer: its,
                part,
                body,
            } if its.as_str() == computer && *part == wanted => Some(body.clone()),
            _ => None,
        });
        let bodies: Vec<_> = bodies.collect();
        (bodies.len(), bodies.last().cloned().unwrap_or_default())
    }
}

/// What a Fonso says of itself, without a link in it.
pub fn says(words: &str) -> Speech {
    Speech::Words(StyledText::plain(words).into())
}

fn id_of(key: &NeedsKey) -> &str {
    match key {
        NeedsKey::Approval(key) => key.id.as_str(),
        NeedsKey::Question(id) => id.as_str(),
        NeedsKey::Feature(key) => &key.code,
    }
}

pub fn card_key(computer: &str, id: &str) -> NeedsKey {
    NeedsKey::Approval(ApprovalKey {
        computer: computer.into(),
        id: id.into(),
    })
}

/// A computer whose name and box id are made from its key.
pub fn paired(key: &str) -> PairedComputer {
    PairedComputer {
        key: ComputerKey::from(key),
        name: format!("{key}'s name"),
        box_id: Some(box_of(key).as_str().into()),
    }
}

pub fn box_of(key: &str) -> String {
    format!("box-{key}")
}

/// `row` with the members of `more` in it.
pub fn with(mut row: Value, more: Value) -> Value {
    let more = more.as_object().expect("an object").clone();
    row.as_object_mut().expect("an object").extend(more);
    row
}

pub fn name(fonso: &str) -> Value {
    value!({
        "agentId": fonso, "displayName": fonso.to_uppercase(), "tag": "", "labels": [], "role": "head",
    })
}

/// An answer about names that has read this far in the common log.
pub fn names(log_position: i64, rows: &[Value]) -> Value {
    value!({
        "agents": rows, "generation": 1, "incarnation": "run", "logPosition": log_position,
        "token": format!("run:{log_position}"), "unchanged": false,
    })
}

pub fn place(fonso: &str, status: &str, epoch: i64) -> Value {
    value!({
        "agent_id": fonso, "status": status, "known": true, "stale": false, "epoch": epoch,
        "holder": null, "holder_name": null, "cut_id": null, "read_at_ms": 700,
    })
}

pub fn here(fonso: &str, epoch: i64) -> Value {
    place(fonso, "held_here", epoch)
}

/// "On this paired computer."
pub fn on(fonso: &str, epoch: i64, computer: &str) -> Value {
    let elsewhere = place(fonso, "held_elsewhere", epoch);
    with(elsewhere, value!({ "holder_box": box_of(computer) }))
}

pub fn places(rows: &[Value]) -> Value {
    value!({ "agents": rows })
}

/// A Fonso that runs, and about which its computer can't say more.
pub fn runs(fonso: &str) -> Value {
    value!({
        "agentId": fonso, "activity": "unknown",
        "residence": {"harness": "opencode", "session": format!("ses-{fonso}"), "state": "active"},
    })
}

pub fn busy(fonso: &str) -> Value {
    with(
        runs(fonso),
        value!({"activity": "busy", "activityAtMs": START}),
    )
}

/// It takes no turns, although it should.
pub fn held(state: &str, code: &str) -> Value {
    value!({"status": {"state": state, "code": code, "text": "It says why."}})
}

pub fn idle(fonso: &str, since: i64) -> Value {
    with(
        runs(fonso),
        value!({"activity": "idle", "activityAtMs": since}),
    )
}

pub fn fleet(rows: &[Value]) -> Value {
    value!({ "agents": rows, "token": "t:1", "unchanged": false })
}

/// What a watch of the fleet begins with.
pub fn resync(rows: &[Value]) -> Value {
    value!({ "kind": "resync", "cursor": "run:1", "final": true, "agents": rows })
}

pub fn patch(rows: &[Value]) -> Value {
    value!({ "kind": "changes", "cursor": "run:2", "final": true, "agents": rows })
}

/// A question that has waited since `asked_at` seconds.
pub fn ask(id: &str, fonso: &str, asked_at: i64) -> Value {
    value!({
        "requestID": id, "question": format!("{id}?"), "askerAgentID": fonso, "blocking": false,
        "askedAt": START - DAY + asked_at * SECOND,
    })
}

pub fn card(id: &str, fonso: &str) -> Value {
    value!({
        "elicitationId": id, "state": "pending", "title": format!("Allow {id}"), "kind": "consent",
        "subject": {"agentId": fonso, "headAgentId": fonso}, "createdAtMs": START - HOUR,
    })
}

pub fn cards(rows: &[Value]) -> Value {
    value!({ "records": rows, "revision": "r:1" })
}

/// Reads all parts of a computer, with nothing that waits.
pub fn settle(phone: &mut Phone, computer: &str, log_position: i64, fonsos: &[&str]) {
    let of = |row: &dyn Fn(&str) -> Value| fonsos.iter().map(|its| row(its)).collect::<Vec<_>>();
    phone
        .reads(computer, Part::Names, &names(log_position, &of(&name)))
        .reads(computer, Part::Places, &places(&of(&|its| here(its, 1))))
        .reads(computer, Part::Fleet, &fleet(&of(&runs)))
        .reads(computer, Part::Questions, &value!([]))
        .reads(computer, Part::Approvals, &cards(&[]))
        .reads(computer, Part::Rooms, &value!({"rooms": []}));
}

/// A phone with one computer on which everything was read.
pub fn studio(fonsos: &[&str]) -> Phone {
    let mut phone = Phone::with(&["studio"]);
    settle(&mut phone, "studio", 1, fonsos);
    phone.draws();
    phone
}

pub fn newest_first(phone: &mut Phone) {
    phone.handle(Input::BellOrder(BellOrder::NewestFirst));
}

/// Random numbers that are the same in every run (SplitMix64).
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, end: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % end as u64) as usize
    }

    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn one_of<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    pub fn some_of<T: Clone>(&mut self, items: &[T]) -> Vec<T> {
        let mut some = items.to_vec();
        some.retain(|_| !self.once_in(3));
        self.shuffle(&mut some);
        some
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            items.swap(index, self.below(index + 1));
        }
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

/// Fails with both pages if they differ, row by row, because a whole page is too long to read.
pub fn assert_same_rows<R: Debug + PartialEq>(one: &[R], other: &[R], what: &str) {
    for (index, (one, other)) in one.iter().zip(other).enumerate() {
        assert_eq!(one, other, "{what}, row {index}");
    }
    assert_eq!(one.len(), other.len(), "{what}");
}
