//! A phone around the machine: a storage, a clock, and a computer that answers at once or when the test wants it.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

use phone_notes::*;
use serde_json::{Value, json};

use crate::computer::{Computer, FONSO, Served};

pub const SECOND: Millis = 1_000;
pub const MINUTE: Millis = 60 * SECOND;
pub const PATH: &str = "/plans/harbor.md";
pub const TEXT: &str =
    "# Harbor\n\nWe ship in three weeks.\n\nThe pier needs two lamps.\n\nThe pier needs a gate.\n";

/// The checksum that the tests give a text. It only has to be another one for another text.
pub fn version(text: &str) -> Arc<str> {
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for byte in text.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01B3);
    }
    format!("{hash:064x}").into()
}

pub fn text(text: &str) -> Text {
    Text::new(version(text), text)
}

pub fn file() -> Document {
    Document::File {
        fonso: FONSO.into(),
        path: PATH.to_owned(),
    }
}

pub fn attachment() -> Document {
    Document::Attachment {
        question: "ask_harbor".into(),
        artifact: "art_plan".to_owned(),
    }
}

pub fn file_subject(text: &str) -> Value {
    json!({ "kind": "file", "path": PATH, "sha256": &*version(text) })
}

pub fn fonso() -> Value {
    json!({ "kind": "agent", "id": FONSO })
}

pub fn person() -> Value {
    json!({ "kind": "user" })
}

/// Everything that is on the phone's storage for one document.
#[derive(Clone, Default)]
pub struct Storage {
    pub written: Option<Record>,
    pub reviews: BTreeMap<ReviewId, Record>,
}

impl Storage {
    pub fn takes(&mut self, change: Change) {
        match change {
            Change::Written(record) => self.written = record,
            Change::Review {
                review,
                record: Some(record),
            } => {
                self.reviews.insert(review, record);
            }
            Change::Review { review, .. } => {
                self.reviews.remove(&review);
            }
        }
    }

    pub fn opening(&self, document: &Document) -> Opening {
        Opening {
            document: document.clone(),
            written: self.written.clone(),
            reviews: self.reviews.values().cloned().collect(),
        }
    }
}

pub struct Phone {
    pub notes: Notes,
    pub storage: Storage,
    pub computer: Computer,
    pub now: Millis,
    /// What the machine wants done, in its order.
    pub waiting: VecDeque<Action>,
    /// Everything that it has ever wanted, but for the writes and calls.
    pub said: Vec<Action>,
    pub changed: Vec<Changed>,
    pub writes: usize,
    pub document: Document,
    /// The computer of the Fonso, as the phone was told last.
    told: u32,
    /// So often it was asked where the Fonso is.
    pub places: usize,
    /// Nobody can say where the Fonso is.
    pub is_lost: bool,
    /// The version that was shown last.
    shown: Option<Text>,
    count: u64,
}

impl Phone {
    /// A phone without anything on it.
    pub fn new(document: Document, computer: Computer) -> Self {
        Self::with(document, computer, Storage::default())
    }

    pub fn with(document: Document, computer: Computer, storage: Storage) -> Self {
        let now = 1_000_000;
        let (notes, output) = Notes::begin(storage.opening(&document), now);
        let mut phone = Self {
            notes,
            storage,
            computer,
            now,
            waiting: output.actions.into(),
            said: Vec::new(),
            changed: Vec::new(),
            writes: 0,
            document,
            told: 0,
            places: 0,
            is_lost: false,
            shown: None,
            count: 0,
        };
        phone.settles();
        phone
    }

    /// The page of the usual file is open, and its computer is there and has answered.
    pub fn reading(computer: Computer) -> Self {
        let mut phone = Self::new(file(), computer);
        phone.opens(TEXT);
        phone
    }

    pub fn opens(&mut self, shown: &str) {
        self.does(Event::Open { review: None });
        self.does(Event::Text(text(shown)));
        self.is(Standing::Here);
        self.settles();
    }

    /// The app ends without a word, and begins anew.
    pub fn restarts(self) -> Self {
        let now = self.now;
        let mut phone = Self::with(self.document, self.computer, self.storage);
        phone.now = now;
        phone.count = self.count;
        phone
    }

    pub fn does(&mut self, event: Event) -> Output {
        if let Event::Text(text) = &event {
            self.shown = Some(text.clone());
        }
        let output = self.notes.handle(event, self.now);
        self.waiting.extend(output.actions.iter().cloned());
        self.changed.extend(output.changed.iter().cloned());
        output
    }

    pub fn is(&mut self, standing: Standing) {
        self.told = self.computer.place;
        let computer = format!("computer-{}", self.computer.place);
        self.does(Event::Computer {
            computer: computer.as_str().into(),
            standing,
        });
    }

    /// The storage and the computer answer everything at once, until nothing waits any more.
    pub fn settles(&mut self) {
        while let Some(action) = self.waiting.pop_front() {
            match action {
                Action::Write(write) => self.stores(write),
                Action::Call(call) => {
                    let served = self.serves(&call);
                    self.ends(&call, served);
                }
                Action::AskPlace { number, .. } => self.is_placed(number),
                other => self.said.push(other),
            }
        }
    }

    /// Says where the Fonso is, and then how that computer stands.
    fn is_placed(&mut self, number: PlaceId) {
        self.places += 1;
        let place = format!("computer-{}", self.computer.place);
        let place = (!self.is_lost).then(|| RunsOn {
            computer: place.as_str().into(),
            moves: Some(self.computer.moves),
        });
        self.does(Event::Place(number, place));
        if !self.is_lost && self.told != self.computer.place {
            self.is(Standing::Here);
        }
    }

    pub fn stores(&mut self, write: Write) {
        self.writes += 1;
        self.storage.takes(write.change);
        self.does(Event::Stored(write.number));
    }

    pub fn serves(&mut self, call: &Call) -> Served {
        assert_eq!(call.request.service(), "prefrontal");
        let (operation, params) = (call.request.operation(), call.request.params());
        if call.computer.as_str() == format!("computer-{}", self.computer.place) {
            self.computer.serves(operation, params)
        } else {
            self.computer.serves_without_the_fonso(operation, params)
        }
    }

    pub fn ends(&mut self, call: &Call, served: Served) {
        self.does(Event::Ended(call.number, end(served)));
    }

    /// Only the storage answers. It gives back the calls, which are out now.
    pub fn stores_all(&mut self) -> Vec<Call> {
        let mut calls = Vec::new();
        while let Some(action) = self.waiting.pop_front() {
            match action {
                Action::Write(write) => self.stores(write),
                Action::Call(call) => calls.push(call),
                Action::AskPlace { number, .. } => self.is_placed(number),
                other => self.said.push(other),
            }
        }
        calls
    }

    /// The one call that is out.
    pub fn call(&mut self) -> Call {
        let mut calls = self.stores_all();
        assert_eq!(calls.len(), 1, "{calls:?}");
        calls.remove(0)
    }

    /// Time passes, with a tick whenever the machine wants one.
    pub fn waits(&mut self, span: Millis) {
        self.passes(span, true);
    }

    /// The same, but the computer doesn't answer.
    pub fn waits_alone(&mut self, span: Millis) -> Vec<Call> {
        self.passes(span, false)
    }

    fn passes(&mut self, span: Millis, settles: bool) -> Vec<Call> {
        let end = self.now + span;
        let mut calls = Vec::new();
        while let Some(at) = self.notes.wake_at().filter(|at| *at <= end) {
            assert!(
                at > self.now || !settles || self.waiting.is_empty(),
                "it wants to be woken again and again"
            );
            self.now = at.max(self.now);
            self.does(Event::Tick);
            if settles {
                self.settles();
            } else {
                calls.extend(self.stores_all());
            }
        }
        self.now = end;
        calls
    }

    pub fn name(&mut self, kind: &str) -> String {
        self.count += 1;
        format!("{kind}-{}", self.count)
    }

    // ---- What a person does.

    /// Marks the only place of these words, and writes a note on it.
    pub fn writes(&mut self, kind: Writes, on: &str, words: &str) -> NoteKey {
        let shown = self.shown();
        let start = shown.text().find(on).expect("the passage");
        let on = On::Passage(start..start + on.len());
        self.writes_on(kind, on, words)
    }

    pub fn writes_on(&mut self, kind: Writes, on: On, words: &str) -> NoteKey {
        let id = DraftId::from(self.name("d"));
        let version = self.shown().version().clone();
        self.does(Event::Begin {
            id: id.clone(),
            kind,
            on,
            version,
        });
        let key = NoteKey::of(&id);
        let field = match kind {
            Writes::Change => Field::Wording(key.clone()),
            _ => Field::Words(key.clone()),
        };
        self.types(field, words);
        self.does(Event::SheetClosed);
        key
    }

    pub fn types(&mut self, field: Field, text: &str) -> Output {
        self.does(Event::Typed {
            edition: 0,
            field,
            text: text.to_owned(),
        })
    }

    pub fn answers(&mut self, note: &NoteKey, words: &str) -> DraftId {
        let id = DraftId::from(self.name("a"));
        self.does(Event::Answer {
            id: id.clone(),
            note: note.clone(),
        });
        self.types(Field::Answer(id.clone()), words);
        self.does(Event::SheetClosed);
        id
    }

    pub fn marks(&mut self, note: &NoteKey, mark: Marks) {
        self.does(Event::Mark {
            note: note.clone(),
            mark,
        });
    }

    pub fn sends(&mut self) -> SetNumber {
        let number = SetNumber::from(self.name("s"));
        self.does(Event::Send(number.clone()));
        number
    }

    // ---- What is on the page.

    pub fn page(&self) -> &Page {
        self.notes.page()
    }

    pub fn bar(&self) -> &Bar {
        &self.page().bar
    }

    pub fn row(&self, key: &NoteKey) -> &Row {
        (self.page().rows.get(key)).unwrap_or_else(|| panic!("{key} is on the page"))
    }

    /// The words of all notes in their order.
    pub fn words(&self) -> Vec<&str> {
        self.page().notes().map(|row| &*row.text).collect()
    }

    pub fn shown(&self) -> Text {
        self.shown.clone().expect("a text")
    }
}

pub fn end(served: Served) -> CallEnd {
    match served {
        Ok(answer) => CallEnd::Answered(json!({ "result": answer }).to_string().into_bytes()),
        Err(refusal) => CallEnd::Refused(refusal),
    }
}

pub fn count(notes: usize, answers: usize, marks: usize) -> Count {
    Count {
        notes,
        answers,
        marks,
    }
}

/// Numbers that look random and are the same in each run.
pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }

    pub fn below(&mut self, end: usize) -> usize {
        (self.number() % end as u64) as usize
    }

    fn number(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// True once in `times`.
    pub fn once_in(&mut self, times: usize) -> bool {
        self.below(times) == 0
    }

    pub fn between(&mut self, least: Millis, most: Millis) -> Millis {
        least + self.below((most - least + 1) as usize) as Millis
    }

    pub fn one_of<'a, T>(&mut self, all: &'a [T]) -> Option<&'a T> {
        (!all.is_empty()).then(|| &all[self.below(all.len())])
    }
}

/// Runs a test with many random cases on a few threads. A failing one says how it's run again alone.
///
/// `PHONE_NOTES_CASES` asks for another number of them, for a longer search than fits into every test run.
pub fn cases(test: &str, count: u64, run: impl Fn(u64) + Sync) {
    struct Repeat<'a>(&'a str, u64);
    impl Drop for Repeat<'_> {
        fn drop(&mut self) {
            if std::thread::panicking() {
                eprintln!(
                    "repeat this case: PHONE_NOTES_CASE={} cargo test --offline -p phone-notes {}",
                    self.1, self.0
                );
            }
        }
    }
    let number = |name| {
        let number = std::env::var(name).ok();
        number.map(|number| number.parse::<u64>().expect("a number"))
    };
    if let Some(only) = number("PHONE_NOTES_CASE") {
        return run(only);
    }
    let count = number("PHONE_NOTES_CASES").unwrap_or(count);
    const THREADS: u64 = 4;
    std::thread::scope(|scope| {
        for first in 0..THREADS {
            let run = &run;
            scope.spawn(move || {
                for case in (first..count).step_by(THREADS as usize) {
                    let _repeat = Repeat(test, case);
                    run(case);
                }
            });
        }
    });
}
