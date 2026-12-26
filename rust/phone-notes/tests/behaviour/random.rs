//! Everything at once: a person who writes, changes, sends, answers and marks, a file that changes, a Fonso and a second
//! device that write too, a Fonso that moves, a network that loses questions and answers, a storage that fails, an app that
//! ends at any moment, and a computer's clock that jumps.
//!
//! Each thing that the person writes has a word that stands nowhere else. So the world can count where it is. After every
//! single event the rules of [`World::check`] hold. In the end the world is well, everything is sent, and then each word
//! stands on the computer exactly once, and the page is the one of a new phone.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Mutex;

use phone_notes::*;
use serde_json::{Value, json};

use crate::computer::{Computer, Served, words_in};
use crate::support::*;

const HOUR: Millis = 60 * MINUTE;

#[derive(Clone, Debug, PartialEq, Eq)]
enum What {
    Note(NoteKey, Writes),
    Answer(DraftId),
}

/// Something that the person has written.
#[derive(Clone, Debug)]
struct Item {
    /// The word that stands nowhere else.
    word: String,
    what: What,
    /// The text as it was typed last.
    text: String,
    /// What was typed since the page has said that everything is kept, with the kept state first.
    since_kept: Vec<String>,
    was_kept: bool,
    /// The person has thrown it away, or has deleted the set it was in.
    is_given_up: bool,
}

enum Thing {
    Write(Write),
    /// The call reaches the computer now.
    Arrives(Call),
    Ends(CallId, CallEnd),
    /// The answer to the question, with the notes, reaches the computer now.
    Verdict(SetNumber, Option<String>),
    VerdictEnds(SetNumber, VerdictEnd),
    Standing(Standing),
    Text,
    MoveEnds,
    TellMove,
    /// It's asked now where the Fonso is.
    AsksPlace(PlaceId),
    /// The computer, and how often the Fonso has moved.
    IsPlaced(PlaceId, Option<(u32, i64)>),
}

struct World {
    random: Random,
    notes: Notes,
    storage: Storage,
    computer: Computer,
    /// The world's own time.
    now: Millis,
    /// What the phone's clock is ahead of it.
    steady: Millis,
    /// Writes go in order, and one of them at a time.
    writes: VecDeque<Write>,
    coming: Vec<(Millis, Thing)>,
    /// The file as it is on the computer.
    file: String,
    /// The file as the page shows it.
    shown: Option<Text>,
    items: Vec<Item>,
    /// So often the person has marked a note.
    marked: usize,
    /// Which answers to questions the computer has recorded.
    verdicts: BTreeMap<SetNumber, bool>,
    /// The review that each of these questions is about.
    questions: BTreeMap<SetNumber, ReviewId>,
    /// What the phone was told about the computer.
    told: (u32, Standing),
    is_open: bool,
    is_well: bool,
    count: u64,
    log: Vec<String>,
    /// The page as a screen has it that takes over only what is said to have changed.
    screen: Page,
    /// What this world has come across.
    seen: BTreeSet<&'static str>,
}

fn write_file(random: &mut Random) -> String {
    let words = ["lamp", "gate", "pier", "rope", "👩‍👩‍👧‍👦", "ש", "e\u{301}"];
    (0..12)
        .map(|line| {
            // Some lines are the same, so that a passage can stand twice.
            let line = if random.once_in(3) { 1 } else { line };
            format!("{line} says {}.\n", words[line % words.len()])
        })
        .collect()
}

impl World {
    fn new(case: u64) -> Self {
        let mut random = Random::new(case);
        let mut computer = Computer::new();
        computer.page = 1 + random.below(3);
        let file = write_file(&mut random);
        if random.once_in(2) {
            let notes = json!([{ "clientNoteId": "f", "kind": "question", "text": "Two?" }]);
            computer.begins(file_subject(&file), notes, fonso());
        }
        let storage = Storage::default();
        let (notes, output) = Notes::begin(storage.opening(&crate::support::file()), 0);
        assert_eq!(output.actions, []);
        let screen = notes.page().clone();
        Self {
            random,
            notes,
            storage,
            computer,
            now: 0,
            steady: 0,
            writes: VecDeque::new(),
            coming: Vec::new(),
            file,
            shown: None,
            items: Vec::new(),
            marked: 0,
            verdicts: BTreeMap::new(),
            questions: BTreeMap::new(),
            told: (0, Standing::Away),
            is_open: false,
            is_well: false,
            count: 0,
            log: Vec::new(),
            screen,
            seen: BTreeSet::new(),
        }
    }

    fn story(&self) -> String {
        let is_alone = std::env::var("PHONE_NOTES_CASE").is_ok();
        let lines = if is_alone { usize::MAX } else { 40 };
        self.log[self.log.len().saturating_sub(lines)..].join("\n")
    }

    fn name(&mut self, kind: &str) -> String {
        self.count += 1;
        format!("{kind}{}", self.count)
    }

    fn fails(&mut self, once_in: usize) -> bool {
        !self.is_well && self.random.once_in(once_in)
    }

    fn comes(&mut self, thing: Thing) {
        let delay = match self.random.below(10) {
            _ if self.is_well => 10,
            0..7 => self.random.between(0, 300),
            7..9 => self.random.between(0, 10 * SECOND),
            _ => self.random.between(0, 2 * MINUTE),
        };
        self.coming.push((self.now + delay, thing));
    }

    // ---- The phone.

    fn does(&mut self, event: Event) -> Vec<Changed> {
        self.notices(&event);
        self.log.push(format!("{} {event:?}", self.now));
        let now = self.now + self.steady;
        let output = self.notes.handle(event, now);
        self.takes_over(&output.changed);
        self.acts(output.actions);
        self.check();
        output.changed
    }

    fn notices(&mut self, event: &Event) {
        let page = self.notes.page();
        let has = |name: &str| {
            page.bar
                .way
                .as_ref()
                .is_some_and(|way| format!("{way:?}").starts_with(name))
        };
        let seen = match event {
            Event::Ended(_, CallEnd::Refused(refusal)) if refusal.code == "invalid_cursor" => {
                "a cursor was refused"
            }
            Event::Ended(_, CallEnd::Refused(refusal)) if refusal.code == "agent_move_frozen" => {
                "a set met a move"
            }
            Event::Ended(_, CallEnd::Answered(body))
                if String::from_utf8_lossy(body).contains("\"replayed\":true") =>
            {
                "a repeat was recognized"
            }
            Event::Place(_, Some(place))
                if place.computer.as_str() != format!("computer-{}", self.told.0) =>
            {
                "something was looked for on the new computer"
            }
            Event::VerdictEnded(_, VerdictEnd::Taken) if has("Unsure") => {
                "a doubt about an answer has ended"
            }
            Event::Open { review: Some(_) } => "opened from a review",
            Event::NotStored(_) => "the storage has failed",
            Event::TakeBack(_) => "taken back",
            Event::Delete(_) => "deleted",
            _ => return,
        };
        self.seen.insert(seen);
    }

    /// The screen draws only what is said to have changed, and then it has the whole page.
    fn takes_over(&mut self, changed: &[Changed]) {
        let page = self.notes.page();
        for changed in changed {
            match changed {
                Changed::Row(key) => {
                    match page.rows.get(key) {
                        Some(row) => self.screen.rows.insert(key.clone(), row.clone()),
                        None => self.screen.rows.remove(key),
                    };
                }
                Changed::Order => self.screen.order.clone_from(&page.order),
                Changed::Bar => self.screen.bar.clone_from(&page.bar),
                Changed::Kept => self.screen.kept = page.kept,
                Changed::Versions => self.screen.versions.clone_from(&page.versions),
                Changed::Around => {
                    self.screen.takes = page.takes;
                    self.screen.earlier = page.earlier;
                    self.screen.last_copy.clone_from(&page.last_copy);
                }
            }
        }
        assert!(
            self.screen == *page,
            "not everything was said: {changed:?}\n{}",
            self.story()
        );
    }

    fn acts(&mut self, actions: Vec<Action>) {
        for action in actions {
            self.log.push(format!("    -> {action:?}"));
            match action {
                Action::Write(write) => {
                    self.writes.push_back(write);
                    if self.writes.len() == 1 {
                        self.next_write();
                    }
                }
                Action::Call(call) => self.leaves(call),
                Action::HandOver {
                    number,
                    review_round,
                } => {
                    self.verdicts.insert(number.clone(), false);
                    self.comes(Thing::Verdict(number, review_round));
                }
                Action::AskPlace { number, .. } => self.comes(Thing::AsksPlace(number)),
                Action::VerdictStays(_) => {
                    self.seen.insert("a verdict stays");
                }
                Action::NotBegun { id, .. } => {
                    let key = NoteKey::of(&id);
                    let is_it =
                        |item: &Item| matches!(&item.what, What::Note(its, _) if *its == key);
                    self.items.retain(|item| !is_it(item));
                }
            }
        }
    }

    fn next_write(&mut self) {
        if let Some(write) = self.writes.front().cloned() {
            let delay = if self.is_well {
                1
            } else {
                self.random.between(0, 200)
            };
            self.coming.push((self.now + delay, Thing::Write(write)));
        }
    }

    fn leaves(&mut self, call: Call) {
        let is_there = self.told.1 == Standing::Here;
        assert!(is_there, "nobody is there\n{}", self.story());
        if self.fails(6) {
            // It never gets there. The library knows it, or it doesn't.
            let end = if self.random.once_in(2) {
                CallEnd::DidNotRun
            } else {
                CallEnd::Unknown
            };
            return self.comes(Thing::Ends(call.number, end));
        }
        if self.fails(12) {
            // Nobody waits any more, and the computer does it nevertheless, later.
            self.comes(Thing::Ends(call.number, CallEnd::Unknown));
        }
        self.comes(Thing::Arrives(call));
    }

    fn serves(&mut self, call: &Call) -> Option<Served> {
        if call.computer.as_str() != format!("computer-{}", self.computer.place) {
            // The Fonso has moved. The old computer has nothing of it any more, or doesn't answer.
            self.computer.is_released = self.random.once_in(4);
            let is_silent = self.random.once_in(4);
            let (operation, params) = (call.request.operation(), call.request.params());
            let served = self.computer.serves_without_the_fonso(operation, params);
            return (!is_silent).then_some(served);
        }
        self.computer.refuses = if self.fails(8) {
            let codes = [
                "store_busy",
                "provider_unavailable",
                "something_new",
                "operator_route_required",
            ];
            let code = codes[self.random.below(codes.len())];
            Some((code.to_owned(), Value::Null))
        } else {
            None
        };
        let served = self
            .computer
            .serves(call.request.operation(), call.request.params());
        self.log.push(format!(
            "{} the computer: {:?} {} -> {}",
            self.now,
            call,
            call.request.params(),
            match &served {
                Ok(_) => "ok",
                Err(refusal) => &refusal.code,
            }
        ));
        Some(served)
    }

    fn happens(&mut self, thing: Thing) {
        match thing {
            Thing::Write(write) => {
                let first = self.writes.pop_front().expect("a write");
                assert_eq!(first.number, write.number);
                let number = write.number;
                let event = if self.fails(15) {
                    Event::NotStored(number)
                } else {
                    self.storage.takes(write.change);
                    Event::Stored(number)
                };
                self.next_write();
                self.does(event);
            }
            Thing::Arrives(call) => {
                let end = match self.serves(&call) {
                    None => CallEnd::DidNotRun,
                    Some(_) if self.fails(6) => CallEnd::Unknown,
                    Some(served) => end(served),
                };
                self.comes(Thing::Ends(call.number, end));
            }
            Thing::Ends(call, end) => {
                self.does(Event::Ended(call, end));
            }
            Thing::Verdict(number, round) => {
                let is_recorded = !self.fails(3);
                if is_recorded {
                    if let Some(round) = round {
                        let review = self.questions[&number].as_str().to_owned();
                        self.computer.verdict(&review, &round);
                    }
                    self.verdicts.insert(number.clone(), true);
                }
                let end = self.truth(&number);
                if self.fails(3) {
                    self.comes(Thing::VerdictEnds(number.clone(), VerdictEnd::Unknown));
                }
                self.comes(Thing::VerdictEnds(number, end));
            }
            Thing::VerdictEnds(number, end) => {
                self.does(Event::VerdictEnded(number, end));
            }
            Thing::Standing(standing) => {
                self.tells(standing);
            }
            Thing::Text => self.shows(),
            Thing::MoveEnds => {
                self.computer.is_moving = false;
                self.computer.moves();
                self.comes(Thing::TellMove);
            }
            Thing::TellMove => self.tells(Standing::Here),
            Thing::AsksPlace(number) => {
                let computer = &self.computer;
                let place = (computer.place, computer.moves);
                let place = (!self.fails(5)).then_some(place);
                self.comes(Thing::IsPlaced(number, place));
            }
            Thing::IsPlaced(number, place) => {
                let runs = place.map(|(place, moves)| RunsOn {
                    computer: format!("computer-{place}").as_str().into(),
                    moves: Some(moves),
                });
                let is_new = place.is_some_and(|(place, _)| place != self.told.0);
                self.does(Event::Place(number, runs));
                if is_new {
                    // What the machine has taken over, the caller finds out as well.
                    self.tells(Standing::Here);
                }
            }
        }
    }

    fn truth(&self, number: &SetNumber) -> VerdictEnd {
        match self.verdicts.get(number) {
            Some(true) => VerdictEnd::Taken,
            _ => VerdictEnd::NotTaken,
        }
    }

    /// What somebody finds out who reads the question later. It can have been opened again after the answer, or have got one
    /// from somebody else.
    fn found_out(&mut self, number: &SetNumber) -> VerdictEnd {
        match self.random.below(4) {
            0 => VerdictEnd::Over,
            1 => VerdictEnd::Open,
            _ => self.truth(number),
        }
    }

    fn tells(&mut self, standing: Standing) {
        self.told = (self.computer.place, standing);
        self.does(Event::Computer {
            computer: format!("computer-{}", self.computer.place).as_str().into(),
            standing,
        });
    }

    fn shows(&mut self) {
        let text = text(&self.file);
        self.shown = Some(text.clone());
        self.does(Event::Text(text));
    }

    fn opens(&mut self) {
        self.is_open = true;
        // From an alert or a question the page opens with a review that isn't always the newest.
        let reviews: Vec<ReviewId> = (self.computer.reviews.iter())
            .map(|review| review.id.as_str().into())
            .collect();
        let named = self.random.one_of(&reviews).cloned();
        let named = named.filter(|_| !self.is_well && self.random.once_in(4));
        let review = named.and_then(|review| {
            let request = FromReview::request(&review);
            let answer = (self.computer).serves(request.operation(), request.params());
            FromReview::read(&review, &end(answer)).ok()
        });
        self.does(Event::Open { review });
        self.comes(Thing::Text);
    }

    /// The app ends without a word, and what wasn't stored is gone.
    fn restarts(&mut self) {
        self.log.push(format!("{} ---- the app ends", self.now));
        self.writes.clear();
        // What has left arrives, but nobody hears of it.
        let coming = std::mem::take(&mut self.coming);
        let mut arrive = Vec::new();
        for (at, thing) in coming {
            match thing {
                Thing::Arrives(call) => arrive.push(call),
                Thing::MoveEnds => self.coming.push((at, thing)),
                _ => {}
            }
        }
        for call in arrive {
            if self.random.once_in(2) {
                let _ = self.serves(&call);
            }
        }
        if self.random.once_in(3) {
            // The phone was switched off, and its steady clock begins anew.
            self.steady = -self.now;
        }
        let now = self.now + self.steady;
        let (notes, output) = Notes::begin(self.storage.opening(&file()), now);
        self.notes = notes;
        self.screen = self.notes.page().clone();
        self.seen.insert("the app has ended");
        self.told.1 = Standing::Away;
        self.shown = None;
        self.is_open = false;
        // The words are what the storage has.
        let mut items = std::mem::take(&mut self.items);
        items.retain_mut(|item| {
            let there = self.on_the_page(&item.word);
            let is_taken = self.on_the_computer(&item.word) > 0;
            if item.is_given_up {
                // The storage hasn't heard of it, so it's there again.
                item.is_given_up = there.is_none();
            }
            let Some((text, _)) = there else {
                assert!(
                    is_taken || !item.was_kept || item.is_given_up,
                    "{item:?} is lost\n{}",
                    self.story()
                );
                return is_taken || item.is_given_up;
            };
            assert!(
                item.since_kept.contains(&text) || item.text == text,
                "{item:?} came back as {text}\n{}",
                self.story()
            );
            item.text = text;
            item.since_kept = vec![item.text.clone()];
            true
        });
        self.items = items;
        self.acts(output.actions);
        // Whoever has the question reads it, and says what became of its answer.
        if let Some(Way::Unsure { number, .. }) = &self.notes.page().bar.way {
            let number = number.clone();
            let end = self.found_out(&number);
            self.comes(Thing::VerdictEnds(number, end));
        }
        self.comes(Thing::Standing(Standing::Here));
        self.opens();
    }

    // ---- What has to be true at every moment.

    /// Every word on the page with the text around it, and how it stands there.
    fn page_words(&self) -> BTreeMap<String, (String, Stands)> {
        let mut words = BTreeMap::new();
        let mut add = |text: &str, stands: Stands| {
            for word in words_in(text) {
                words.insert(word, (text.to_owned(), stands));
            }
        };
        for row in self.notes.page().rows.values() {
            for answer in &row.answers {
                add(&answer.text, answer.stands);
            }
            for text in [Some(&row.text), row.wording.as_ref()]
                .into_iter()
                .flatten()
            {
                add(text, row.stands);
            }
        }
        words
    }

    fn on_the_page(&self, word: &str) -> Option<(String, Stands)> {
        self.page_words().remove(word)
    }

    fn on_the_computer(&self, word: &str) -> usize {
        self.computer.said.get(word).copied().unwrap_or(0)
    }

    fn check(&mut self) {
        let page = self.notes.page();
        assert_eq!(page.bar.notes, page.order.len());
        assert_eq!(page.order.len(), page.rows.len());
        assert!(page.order.iter().all(|key| page.rows.contains_key(key)));
        let is_kept = page.kept == Kept::Yes;
        let on_the_page = self.page_words();
        let record = self.storage.written.as_ref().filter(|_| is_kept);
        let record = record.map(|record| String::from_utf8_lossy(record.bytes()).into_owned());
        // Each tap marks at most once, whatever is repeated.
        assert!(self.computer.marked <= self.marked, "{}", self.story());
        let mut wrong = None;
        for at in 0..self.items.len() {
            let item = &self.items[at];
            let count = self.on_the_computer(&item.word);
            if count > 1 {
                wrong = Some(format!("{item:?} was sent {count} times"));
            }
            if item.is_given_up {
                continue;
            }
            match on_the_page.get(&item.word) {
                Some((text, stands)) => {
                    if *text != item.text {
                        wrong = Some(format!("{item:?} is shown as {text}"));
                    }
                    if *stands == Stands::Sent && count == 0 {
                        wrong = Some(format!("{item:?} isn't sent"));
                    }
                    let is_in = |record: &String| record.contains(&item.text);
                    if *stands == Stands::Draft && is_kept && !record.as_ref().is_some_and(is_in) {
                        wrong = Some(format!("{item:?} isn't kept"));
                    }
                }
                // It can be in another review than the one that is shown.
                None if count == 0 => wrong = Some(format!("{item:?} is nowhere")),
                None => {}
            }
        }
        if let Some(wrong) = wrong {
            panic!("{wrong}\n{:?}\n{}", self.notes.page().bar, self.story());
        }
        if is_kept {
            for item in &mut self.items {
                item.was_kept = true;
                item.since_kept = vec![item.text.clone()];
            }
        }
    }

    // ---- What a person does.

    fn types(&mut self, at: usize) {
        let item = &mut self.items[at];
        item.text.push('x');
        item.since_kept.push(item.text.clone());
        let text = item.text.clone();
        let field = match &item.what {
            What::Note(key, Writes::Change) => Field::Wording(key.clone()),
            What::Note(key, _) => Field::Words(key.clone()),
            What::Answer(id) => Field::Answer(id.clone()),
        };
        self.does(Event::Typed {
            field,
            edition: 0,
            text,
        });
    }

    /// Whether this can be changed now.
    fn is_draft(&self, item: &Item) -> bool {
        !item.is_given_up
            && (self.on_the_page(&item.word)).is_some_and(|(_, stands)| stands == Stands::Draft)
    }

    fn begins(&mut self, what: What, begin: Event, at_first: String) {
        let word = at_first.clone();
        self.does(begin);
        // From its first word on it must never be lost.
        let item = Item {
            word,
            what: what.clone(),
            text: at_first.clone(),
            since_kept: vec![at_first],
            was_kept: false,
            is_given_up: false,
        };
        let is_begun = match &what {
            What::Note(key, _) => self.notes.page().rows.contains_key(key),
            What::Answer(id) => (self.notes.page().rows.values()).any(|row| {
                row.answers
                    .iter()
                    .any(|answer| answer.draft.as_ref() == Some(id))
            }),
        };
        if !is_begun {
            return;
        }
        let field = match &what {
            What::Note(key, Writes::Change) => Field::Wording(key.clone()),
            What::Note(key, _) => Field::Words(key.clone()),
            What::Answer(id) => Field::Answer(id.clone()),
        };
        let text = item.text.clone();
        self.items.push(item);
        self.log.push(format!("{} {field:?} {text}", self.now));
        let now = self.now + self.steady;
        let output = self.notes.handle(
            Event::Typed {
                field,
                edition: 0,
                text,
            },
            now,
        );
        self.takes_over(&output.changed);
        self.acts(output.actions);
        self.check();
    }

    fn a_row(&mut self, fits: impl Fn(&Row) -> bool) -> Option<NoteKey> {
        let keys: Vec<NoteKey> = (self.notes.page().notes())
            .filter(|row| fits(row))
            .map(|row| row.key.clone())
            .collect();
        self.random.one_of(&keys).cloned()
    }

    fn person(&mut self) {
        match self.random.below(30) {
            0..7 => {
                let Some(shown) = self.shown.clone().filter(|_| self.is_open) else {
                    return;
                };
                let id = DraftId::from(self.name("d"));
                let word = self.name("word") + ";";
                let lines: Vec<&str> = shown.text().split_inclusive('\n').collect();
                let line = self.random.below(lines.len());
                let start: usize = lines[..line].iter().map(|line| line.len()).sum();
                let end = start + lines[line].len() - 1;
                let kind =
                    [Writes::Comment, Writes::Question, Writes::Change][self.random.below(3)];
                let on = if kind != Writes::Change && self.random.once_in(5) {
                    On::Whole
                } else {
                    On::Passage(start..end)
                };
                let begin = Event::Begin {
                    id: id.clone(),
                    kind,
                    on,
                    version: shown.version().clone(),
                };
                self.begins(What::Note(NoteKey::of(&id), kind), begin, word);
            }
            7..10 => {
                let Some(note) = self.a_row(|row| row.can_answer) else {
                    return;
                };
                let id = DraftId::from(self.name("a"));
                let word = self.name("word") + ";";
                let begin = Event::Answer {
                    id: id.clone(),
                    note,
                };
                self.begins(What::Answer(id), begin, word);
            }
            10..12 => {
                let Some(note) = self.a_row(|row| row.can_mark && row.own_mark.is_none()) else {
                    return;
                };
                let mark = [Marks::Done, Marks::Open][self.random.below(2)];
                self.marked += 1;
                self.does(Event::Mark { note, mark });
            }
            12..18 => {
                let drafts: Vec<usize> = (0..self.items.len())
                    .filter(|at| self.is_draft(&self.items[*at]))
                    .collect();
                if let Some(at) = self.random.one_of(&drafts).copied() {
                    self.types(at);
                }
            }
            18 => {
                let drafts: Vec<usize> = (0..self.items.len())
                    .filter(|at| self.is_draft(&self.items[*at]))
                    .collect();
                if let Some(at) = self.random.one_of(&drafts).copied() {
                    self.items[at].is_given_up = true;
                    let draft = match self.items[at].what.clone() {
                        What::Note(key, _) => Draft::Note(key),
                        What::Answer(id) => Draft::Answer(id),
                    };
                    self.does(Event::Discard(draft));
                }
            }
            19..22 => {
                self.does(Event::SheetClosed);
            }
            22..25 => {
                let number = self.name("s").into();
                self.does(Event::Send(number));
            }
            25 => {
                // Two questions can be about one document, so it's not always the review on the page.
                let all: Vec<ReviewId> = (self.computer.reviews.iter())
                    .map(|review| review.id.as_str().into())
                    .collect();
                if let Some(review) = self.random.one_of(&all).cloned() {
                    let number = SetNumber::from(self.name("v"));
                    self.questions.insert(number.clone(), review.clone());
                    self.does(Event::Verdict {
                        number,
                        question: "ask_harbor".into(),
                        review,
                    });
                }
            }
            26 => match self.notes.page().bar.way.clone() {
                Some(Way::Waits {
                    number,
                    end: WayOut::Delete,
                    ..
                }) if self.random.once_in(4) => self.deletes(number),
                Some(Way::Waits { number, .. } | Way::NotChecked { number }) => {
                    self.does(Event::TakeBack(number));
                }
                _ => {}
            },
            27 => {
                if let Some(note) = self.a_row(|row| row.is_new) {
                    self.does(Event::Saw(note.clone()));
                    assert!(!self.notes.page().rows[&note].is_new);
                }
            }
            28 if self.is_open => {
                self.is_open = false;
                self.does(Event::Close);
            }
            28 => self.opens(),
            _ => {
                let is_shown = self.random.once_in(2);
                self.does(Event::Shown(is_shown));
            }
        }
    }

    /// What was in the set isn't on the page any more, unless the review shows it.
    fn deletes(&mut self, number: SetNumber) {
        let on_their_way = |world: &Self| -> Vec<bool> {
            (world.items.iter())
                .map(|item| {
                    let there = world.on_the_page(&item.word);
                    there.is_some_and(|(_, stands)| stands == Stands::OnItsWay)
                })
                .collect()
        };
        let before = on_their_way(self);
        // Which ones it were is only known afterwards. Until then none of them counts.
        for (item, was_on_its_way) in self.items.iter_mut().zip(&before) {
            item.is_given_up |= was_on_its_way;
        }
        self.does(Event::Delete(number));
        for (at, is_on_its_way) in on_their_way(self).into_iter().enumerate() {
            if is_on_its_way {
                self.items[at].is_given_up = false;
            }
        }
    }

    // ---- What everybody else does.

    fn world(&mut self) {
        match self.random.below(16) {
            0..3 => {
                let standing = if self.random.once_in(3) {
                    Standing::Away
                } else {
                    Standing::Here
                };
                self.tells(standing);
            }
            3 => {
                self.file = write_file(&mut self.random);
                self.comes(Thing::Text);
            }
            4..8 => {
                let at = self.computer.clock + 1;
                self.computer.clock = at;
                let nth = self.computer.reviews.len();
                if nth == 0 {
                    return;
                }
                let place = self.random.below(nth);
                let author = if self.random.once_in(3) {
                    person()
                } else {
                    fonso()
                };
                let review = &mut self.computer.reviews[place];
                let ids: Vec<String> = (review.notes.iter())
                    .filter_map(|note| note["id"].as_str().map(str::to_owned))
                    .collect();
                let Some(id) = self.random.one_of(&ids) else {
                    return;
                };
                if self.random.once_in(3) {
                    let (state, reason) = match author["kind"].as_str() {
                        Some("agent") => ("wont_fix", json!("It's a name.")),
                        _ => ("done", Value::Null),
                    };
                    review.marks(id, author, state, reason, at);
                } else {
                    review.answers(id, author, "Another answer.", at);
                }
            }
            8 => {
                let id = self.name("tablet");
                let round = json!({ "notes": [{ "clientNoteId": id, "kind": "comment", "text": "From the tablet." }] });
                if let Some(review) = self.computer.reviews.last() {
                    let review = review.id.clone();
                    self.computer.verdict(&review, &round.to_string());
                }
            }
            9 if self.random.once_in(4) => {
                let notes = json!([{ "kind": "finding", "text": "A new review." }]);
                self.computer
                    .begins(file_subject(&self.file), notes, fonso());
            }
            10 if !self.computer.is_moving => {
                self.computer.is_moving = true;
                if self.random.once_in(2) {
                    self.comes(Thing::Standing(Standing::Moving));
                }
                self.comes(Thing::MoveEnds);
            }
            11 => {
                // The computer's clock is set.
                self.computer.clock += self.random.between(-HOUR, HOUR);
            }
            12 => {
                // The phone sleeps for a while.
                self.now += self.random.between(0, HOUR);
            }
            13..15 => {
                self.does(Event::Alert);
            }
            _ => {
                self.does(Event::TryNow);
            }
        }
    }

    // ---- The time.

    fn step(&mut self) {
        if self.random.once_in(20) {
            // It changes nothing, but the whole page is built anew. So nothing was forgotten when only a part was.
            let changed = self.does(Event::Saw("nobody".into()));
            let is_old = |changed: &Changed| matches!(changed, Changed::Row(_) | Changed::Order);
            assert!(!changed.iter().any(is_old), "{changed:?}\n{}", self.story());
        }
        let next = (self.coming.iter().enumerate())
            .min_by_key(|(_, (at, _))| *at)
            .map(|(place, (at, _))| (*at, place));
        let wake = self.notes.wake_at().map(|at| at - self.steady);
        match (next, wake) {
            (Some((at, place)), wake) if wake.is_none_or(|wake| at <= wake.max(self.now)) => {
                self.now = self.now.max(at);
                let (_, thing) = self.coming.swap_remove(place);
                self.happens(thing);
            }
            (_, Some(wake)) => {
                self.now = self.now.max(wake);
                self.does(Event::Tick);
            }
            _ => self.now += SECOND,
        }
    }

    fn lives(&mut self, steps: usize) {
        self.comes(Thing::Standing(Standing::Here));
        self.opens();
        for _ in 0..steps {
            match self.random.below(120) {
                0..35 => {
                    self.now += self.random.between(0, 600);
                    self.person();
                }
                35..45 => self.world(),
                45 => self.restarts(),
                _ => self.step(),
            }
        }
    }

    /// Everything works from now on, and the person sends what is there.
    fn is_well(&mut self) {
        self.log.push(format!("{} ---- all is well", self.now));
        if self.notes.page().bar.not_sent.is_some() {
            self.seen.insert("something was refused");
        }
        let gone = |row: &&std::sync::Arc<Row>| row.is_gone;
        if self.notes.page().notes().find(gone).is_some() {
            self.seen
                .insert("something is written on a note of another review");
        }
        self.is_well = true;
        // What the phone would have been told of an earlier state is of no interest any more.
        (self.coming).retain(|(_, thing)| !matches!(thing, Thing::Standing(_)));
        while self.computer.is_moving {
            self.step();
        }
        self.computer.refuses = None;
        self.passes(MINUTE);
        self.tells(Standing::Here);
        self.opens();
        self.passes(10 * MINUTE);
        if let Some(Way::Unsure { number, .. }) = self.notes.page().bar.way.clone() {
            let end = self.found_out(&number);
            self.does(Event::VerdictEnded(number, end));
            self.passes(MINUTE);
        }
        self.does(Event::SheetClosed);
        for _ in 0..3 {
            let number = self.name("s").into();
            self.does(Event::Send(number));
            self.passes(MINUTE);
        }
    }

    fn passes(&mut self, span: Millis) {
        let end = self.now + span;
        let mut steps = 0;
        while self.now < end {
            steps += 1;
            assert!(steps < 5_000, "it never rests\n{}", self.story());
            self.step();
        }
    }

    fn ends_well(&mut self) {
        let page = self.notes.page().clone();
        let story = self.story();
        let bar = &page.bar;
        assert_eq!(bar.on_their_way, Count::default(), "{bar:?}\n{story}");
        assert_eq!(bar.to_send, Count::default(), "{bar:?}\n{story}");
        for item in &self.items {
            let count = self.on_the_computer(&item.word);
            if item.is_given_up {
                assert!(count <= 1, "{item:?}\n{story}");
            } else {
                assert_eq!(count, 1, "{item:?}\n{story}");
            }
        }
        // A new phone shows the same, but for what only this one can know: what was seen, and which one of two equal
        // places was meant.
        let mut other = Phone::new(file(), std::mem::take(&mut self.computer));
        other.opens(&self.file);
        let plain = |page: &Page| -> Vec<Row> {
            let mut rows: Vec<Row> = page.notes().map(|row| (**row).clone()).collect();
            for row in &mut rows {
                row.is_new = false;
                row.answers
                    .iter_mut()
                    .for_each(|answer| answer.is_new = false);
                let quote = row.quote.as_deref().unwrap_or("\0");
                if self.file.matches(quote).count() > 1 {
                    row.place = Spot::NotInThisVersion;
                    row.before = None;
                }
            }
            rows.sort_by_key(|row| (row.place != Spot::NotInThisVersion, row.key.clone()));
            rows
        };
        let (one, new) = (plain(&page), plain(other.page()));
        for (one, new) in one.iter().zip(&new) {
            assert_eq!(one, new, "{story}");
        }
        assert_eq!(one.len(), new.len(), "{story}");
        assert!(self.storage.written.is_none(), "{story}");
        self.computer = other.computer;
        self.does(Event::Close);
        self.passes(MINUTE);
        assert!(self.notes.is_over(), "{}", self.story());
        assert_eq!(self.notes.wake_at(), None);
    }
}

#[test]
fn whatever_happens_every_word_arrives_once() {
    let seen = Mutex::new(BTreeSet::new());
    let words = Mutex::new(0);
    cases("whatever_happens", 60, |case| {
        let mut world = World::new(case);
        world.lives(1_500);
        world.is_well();
        world.ends_well();
        seen.lock().expect("no panic").extend(world.seen);
        *words.lock().expect("no panic") += world.items.len();
    });
    if std::env::var("PHONE_NOTES_CASE").is_ok() {
        return;
    }
    // A world in which nothing happens would prove nothing.
    let expected = [
        "a cursor was refused",
        "a doubt about an answer has ended",
        "a repeat was recognized",
        "a set met a move",
        "a verdict stays",
        "deleted",
        "opened from a review",
        "something is written on a note of another review",
        "something was looked for on the new computer",
        "something was refused",
        "taken back",
        "the app has ended",
        "the storage has failed",
    ];
    let seen = seen.into_inner().expect("no panic");
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), expected);
    let words = words.into_inner().expect("no panic");
    assert!(words > 1_000, "{words}");
}
