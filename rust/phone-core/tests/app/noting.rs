//! Documents, the notes that people write on them, and a Fonso who answers and moves.
//!
//! Each Fonso of the world has one document. The service with its reviews goes along when the Fonso moves, and the computer
//! that it has left knows nothing of them. Whatever the person writes has a word that stands nowhere else, so that in the end
//! it can be counted how often it has arrived.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::{Arc, Mutex};

use phone_core::phone_changes::Answer;
use phone_core::phone_documents::{Piece, Seen, Spot};
use phone_core::phone_feature::{Boxed, Event, Facts, Feature, Now, OpenReview, Order};
use phone_core::phone_notes::{
    Bar, CannotOpen, CannotShow, Count, Document, Draft, DraftId, Field, Marks, NotSent, NoteKey,
    Problem, ReviewId, RowIs, Stands, Version, VersionNote, Way, WayOut, Where, Writes,
};
use phone_core::phone_question::{Along, DocumentNotes, EarlierNotes, PhotosOf, WaitingNotes};
use phone_core::{
    Call, End, Kind, Leaves, Millis, NoteRow, NotesAbout, NotesNews, OnLeaving, OnNotes,
    OnQuestion, OpenNotes, OpenPage, OpenedNotes, PageInput, PageNumber, Selected, Sequence,
    ShownText, Signal, TextIs, VersionIs, VersionShows, View,
};
use serde_json::{Value, json};

use crate::asked::refused;
use crate::changing::Manner;
use crate::reviews::{Computer as Service, words_in};
use crate::support::{MINUTE, Random, SECOND};
use crate::truth::{At, Truth, key_of};
use crate::world::{World, member_of};

/// A Fonso's document, and the service that has the notes on it.
#[derive(Clone, Debug)]
pub struct Paper {
    pub service: Service,
    /// As it is now on the computer.
    pub text: String,
    /// How often its Fonso had moved when the service was asked last.
    epoch: i64,
}

/// Something that the person has written on a document.
#[derive(Clone, Debug)]
pub struct Item {
    /// The word that stands nowhere else.
    pub word: String,
    fonso: String,
    what: What,
    typed_at: Millis,
    /// Nobody promises that it's still there: the person has thrown it away, it went with a computer that isn't paired any
    /// more, or the app has ended before it could be written down. It must not arrive twice all the same.
    may_be_gone: bool,
}

#[derive(Clone, Debug)]
enum What {
    Note(NoteKey),
    Answer(DraftId),
}

/// The page of a document's notes, as the screen puts it together from what it gets.
#[derive(Clone, Debug)]
pub struct NotesPage {
    pub number: PageNumber,
    pub opened: OpenedNotes,
    pub about: NotesAbout,
    pub bar: Bar,
    pub order: Vec<NoteKey>,
    pub rows: BTreeMap<NoteKey, NoteRow>,
    pub versions: Vec<Version>,
    /// How many rows came with the last piece of news.
    pub new_rows: usize,
}

impl NotesPage {
    pub fn draw(page: &mut Option<Self>, news: NotesNews) {
        let new_rows = news.rows.len();
        if news.is_whole {
            *page = Some(Self {
                number: news.number,
                opened: news.opened,
                about: news.about,
                bar: news.bar,
                order: news.order.expect("everything is in it"),
                rows: BTreeMap::new(),
                versions: news.versions.expect("everything is in it"),
                new_rows,
            });
        } else {
            let page = page.as_mut().expect("the first one is whole");
            assert_eq!(
                page.number, news.number,
                "another page begins with everything"
            );
            page.opened = news.opened;
            page.about = news.about;
            page.bar = news.bar;
            page.new_rows = new_rows;
            page.order = news.order.unwrap_or_else(|| page.order.clone());
            page.versions = news.versions.unwrap_or_else(|| page.versions.clone());
        }
        let page = page.as_mut().expect("it's there");
        for row in news.rows {
            page.rows.insert(row.row.key.clone(), row);
        }
        page.rows.retain(|key, _| page.order.contains(key));
        assert_eq!(page.rows.len(), page.order.len(), "a row is missing");
        assert_eq!(page.bar.notes, page.order.len());
    }
}

pub fn path_of(fonso: &str) -> String {
    format!("/plans/{fonso}.md")
}

fn sum_of(text: &str) -> String {
    let Ok(seen) = Seen::read(&mut text.as_bytes());
    seen.sha256().to_owned()
}

fn subject(fonso: &str, text: &str) -> Value {
    json!({ "kind": "file", "path": path_of(fonso), "sha256": sum_of(text) })
}

fn write_file(random: &mut Random) -> String {
    let words = ["lamp", "gate", "pier", "rope", "👩‍👩‍👧‍👦", "ש", "e\u{301}"];
    let line = |line: usize| {
        // Some lines are the same, so that a passage can stand twice.
        let line = if random.once_in(3) { 1 } else { line };
        format!("{line} says **{}** twice.\n\n", words[line % words.len()])
    };
    (0..8).map(line).collect()
}

impl Paper {
    pub fn new(fonso: &str) -> Self {
        let mut paper = Self {
            service: Service::new(),
            text: String::new(),
            epoch: 1,
        };
        paper.service.name = format!("rv_{fonso}");
        paper.is_now("# Harbor\n\nWe ship in **three** weeks.\n\nThe pier needs two lamps.\n");
        paper
    }

    /// Somebody writes the file anew.
    pub fn is_now(&mut self, text: &str) {
        text.clone_into(&mut self.text);
        self.service.copies.insert(sum_of(text), text.to_owned());
    }

    fn has(&self, review: &str) -> bool {
        self.service.reviews.iter().any(|its| its.id == review)
    }
}

impl Truth {
    /// The Fonso asks for a verdict on its document, and has a question of its own on it.
    pub fn wants_a_verdict(&mut self, question: &str) {
        let (fonso, _, _) = self.open_question(question).expect("it was just asked");
        let fonso = fonso.clone();
        let paper = self.papers.get_mut(&fonso).expect("each Fonso has one");
        let notes = json!([{ "clientNoteId": "f", "kind": "question", "text": "Two or three?" }]);
        let author = json!({ "kind": "agent", "id": fonso });
        let subject = subject(&fonso, &paper.text);
        let review = paper.service.begins(subject, notes, author);
        paper.service.review(&review).agent = fonso;
        self.asked.reviews.insert(question.to_owned(), review);
    }

    /// A question's answer was recorded, and this round with it.
    pub fn takes_a_round_with_an_answer(&mut self, question: &str, round: &Value) {
        let review = self.asked.reviews.get(question).expect("it has a document");
        let mut papers = self.papers.values_mut();
        let paper = papers.find(|paper| paper.has(review)).expect("a review");
        paper.service.verdict(review, &round.to_string());
    }

    /// Whatever is asked or said about notes.
    pub fn serves_notes(&mut self, at: At, call: &Call) -> Answer {
        let params: Value = serde_json::from_str(&call.params).expect("it's JSON");
        if call.operation == "artifact.read_range" {
            return self.gives_out_a_copy(at, &params);
        }
        let path = params["subject"]["path"].as_str();
        let review = params["review"].as_str();
        let is_it = |(id, paper): &(&String, &mut Paper)| {
            path == Some(&path_of(id)) || review.is_some_and(|review| paper.has(review))
        };
        let Some((id, paper)) = self.papers.iter_mut().find(is_it) else {
            return refused("review_not_found");
        };
        let fonso = self.fonsos.get(id);
        if let Some(fonso) = fonso
            && fonso.epoch != paper.epoch
        {
            paper.epoch = fonso.epoch;
            paper.service.moves();
            paper.service.is_released = fonso.epoch % 2 == 0;
        }
        let is_change = matches!(call.operation, "review.create" | "review.round");
        if is_change && fonso.is_some_and(|fonso| fonso.at == at && fonso.goes_to.is_some()) {
            return refused("agent_move_frozen");
        }
        let served = if fonso.is_some_and(|fonso| fonso.at == at) {
            paper.service.serves(call.operation, &call.params)
        } else {
            (paper.service).serves_without_the_fonso(call.operation, &call.params)
        };
        match served {
            Ok(body) => Answer::Body(json!({ "result": body }).to_string().into_bytes()),
            Err(refusal) => Answer::Refused {
                code: refusal.code,
                detail: refusal.detail.map(String::into_bytes),
                message: None,
            },
        }
    }

    fn gives_out_a_copy(&self, at: At, params: &Value) -> Answer {
        let named = params["artifactId"].as_str().expect("a name");
        let version = named.strip_prefix("art-").expect("one of ours");
        let here = self.fonsos.iter().filter(|(_, fonso)| fonso.at == at);
        let mut copies = here.filter_map(|(id, _)| self.papers[id].service.copies.get(version));
        let Some(copy) = copies.next() else {
            return refused("artifact_unknown");
        };
        let number = |name: &str| params[name].as_u64().expect("a number") as usize;
        let (from, length) = (number("offset"), number("length"));
        assert!(
            length <= 1024 * 1024,
            "a computer gives out no more at once"
        );
        let bytes = &copy.as_bytes()[from.min(copy.len())..(from + length).min(copy.len())];
        Answer::Body(bytes.to_vec())
    }

    /// So often this word has arrived.
    pub fn arrived(&self, word: &str) -> usize {
        let all = self.papers.values();
        all.filter_map(|paper| paper.service.said.get(word)).sum()
    }
}

impl World {
    // What the person does

    pub fn on_notes(&mut self, input: OnNotes) {
        if let Some(page) = &self.screens.notes {
            let number = page.number;
            self.command(Kind::OnPage(number, PageInput::Notes(input)));
        }
    }

    pub fn open_notes(&mut self, fonso: &str) {
        self.open_page(OpenPage::Notes(OpenNotes::On(document(fonso))));
    }

    fn notes_page(&self) -> &NotesPage {
        self.screens.notes.as_ref().expect("the page is there")
    }

    /// The Fonso whose document is open.
    fn noted_fonso(&self) -> Option<String> {
        let page = self.screens.notes.as_ref()?;
        match &page.opened {
            OpenedNotes::On {
                document: Document::File { fonso, .. },
                ..
            } => Some(fonso.to_string()),
            _ => None,
        }
    }

    /// The app has loaded the document as it is now, and shows it.
    pub fn shows_the_document(&mut self, is_markdown: bool) {
        let Some(fonso) = self.noted_fonso() else {
            return;
        };
        let text = &self.truth.papers[&fonso].text;
        let version = sum_of(text);
        let folder = self.cache.path().join("documents");
        fs::create_dir_all(&folder).expect("it can be made");
        fs::write(folder.join(&version), text).expect("it can be written");
        self.core().shows_a_text(ShownText {
            file: version.as_str().into(),
            version: version.into(),
            is_markdown,
        });
    }

    fn new_word_for_a_note(&mut self) -> String {
        format!("{};", self.new_words("word").replace(' ', ""))
    }

    /// Begins a note and writes a word into it, if the page takes one.
    pub fn writes_a_note(&mut self, kind: Writes, on: Selected) -> Option<NoteKey> {
        let TextIs::Shown(version) = self.screens.notes.as_ref()?.about.text.clone() else {
            return None;
        };
        let id = DraftId::from(self.new_words("draft"));
        let key = NoteKey::of(&id);
        self.on_notes(OnNotes::Begin {
            id,
            kind,
            on,
            version,
        });
        self.settle();
        let page = self.screens.notes.as_ref()?;
        // The page says which row has begun, and only when one has.
        let begun = page.about.begun.as_ref().map(|(_, key)| key);
        let is_there = page.rows.contains_key(&key);
        assert_eq!(begun == Some(&key), is_there);
        // Without a row and without a reason, the page is one that the person has left already, or the app fetches nothing at the moment.
        if !is_there {
            return None;
        }
        let field = if kind == Writes::Change {
            Field::Wording(key.clone())
        } else {
            Field::Words(key.clone())
        };
        self.writes(What::Note(key.clone()), field);
        Some(key)
    }

    fn answers_a_note(&mut self, note: NoteKey) {
        let id = DraftId::from(self.new_words("draft"));
        let answer = OnNotes::Answer {
            id: id.clone(),
            note,
        };
        self.on_notes(answer);
        self.settle();
        let rows = self
            .screens
            .notes
            .iter()
            .flat_map(|page| page.rows.values());
        let mut answers = rows.flat_map(|row| &row.row.answers);
        if answers.any(|answer| answer.draft.as_ref() == Some(&id)) {
            self.writes(What::Answer(id.clone()), Field::Answer(id));
        }
    }

    fn writes(&mut self, what: What, field: Field) {
        let word = self.new_word_for_a_note();
        let item = Item {
            word: word.clone(),
            fonso: self.noted_fonso().expect("a document is open"),
            what,
            typed_at: self.now(),
            may_be_gone: false,
        };
        self.person.items.push(item);
        self.on_notes(OnNotes::Typed {
            field,
            edition: 0,
            text: word,
        });
    }

    pub fn sends_the_notes(&mut self) {
        self.on_notes(OnNotes::SheetClosed);
        self.on_notes(OnNotes::Send);
    }

    /// Goes to the notes on somebody's document, by the document itself or by a review.
    pub fn opens_some_notes(&mut self) {
        let ids: Vec<String> = self.truth.fonsos.keys().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let id = &ids[self.random.below(ids.len())];
        let reviews = self.truth.papers[id].service.reviews.iter();
        let reviews: Vec<ReviewId> = reviews.map(|review| review.id.as_str().into()).collect();
        if !reviews.is_empty() && self.random.once_in(3) {
            let review = reviews[self.random.below(reviews.len())].clone();
            let sender = self.random.below(self.computers.len());
            let sender = self.random.once_in(2).then(|| key_of(sender).into());
            let review = OpenNotes::Review { review, sender };
            self.open_page(OpenPage::Notes(review));
        } else {
            self.open_notes(id);
        }
        let span = self.random.between(0, 2 * SECOND);
        self.run(span);
        let is_markdown = self.random.once_in(2);
        self.shows_the_document(is_markdown);
    }

    /// The person stays with the notes, and now and then answers the question that wants a verdict on the document.
    pub fn goes_on_with_the_notes(&mut self) {
        let Some(fonso) = self.noted_fonso().filter(|_| self.view == View::Notes) else {
            return self.opens_some_notes();
        };
        let asked = self.truth.fonsos.get(&fonso).and_then(|fonso| {
            let mut questions = fonso.questions.keys();
            let reviews = &self.truth.asked.reviews;
            questions.find(|id| reviews.contains_key(*id)).cloned()
        });
        let Some(question) = asked.filter(|_| self.random.once_in(8)) else {
            return self.does_something_with_the_notes();
        };
        self.open_question(&question);
        let span = self.random.between(0, 2 * SECOND);
        self.run(span);
        if !self.person_is_on(View::Question) {
            return;
        }
        if self.random.once_in(6) {
            self.on_question(OnQuestion::WithoutNotes);
        }
        if self.truth.asked.takes_photos {
            self.adds_a_photo(PhotosOf::Answer, 20_000);
        }
        self.type_answer();
        let span = self.random.between(500, 900);
        self.run(span);
        self.send_the_answer();
    }

    pub fn does_something_with_the_notes(&mut self) {
        if self.screens.notes.is_none() || !self.has_a_core() {
            return;
        }
        match self.random.below(24) {
            0..3 => {
                let is_markdown = self.random.once_in(2);
                self.shows_the_document(is_markdown);
            }
            3..10 => {
                let all = [Writes::Comment, Writes::Question, Writes::Change];
                let kind = self.random.one_of(&all);
                let block = self.random.below(9) as u64;
                let on = if kind != Writes::Change && self.random.once_in(5) {
                    Selected::Whole
                } else {
                    let letter = self.random.below(6) as u32;
                    Selected::Between(spot(block, letter), spot(block, letter + 7))
                };
                self.writes_a_note(kind, on);
            }
            10..13 => {
                let page = self.notes_page();
                let rows = page.rows.values().filter(|row| row.row.can_answer);
                let notes: Vec<NoteKey> = rows.map(|row| row.row.key.clone()).collect();
                if !notes.is_empty() {
                    let note = notes[self.random.below(notes.len())].clone();
                    self.answers_a_note(note);
                }
            }
            13 => {
                let rows = self.notes_page().rows.values();
                let mut rows = rows.filter(|row| row.row.can_mark);
                if let Some(note) = rows.next().map(|row| row.row.key.clone()) {
                    let mark = self.random.one_of(&[Marks::Done, Marks::Open]);
                    self.on_notes(OnNotes::Mark { note, mark });
                }
            }
            14..18 => self.sends_the_notes(),
            18 => {
                let fonso = self.noted_fonso();
                let items = self.person.items.iter().enumerate();
                let mut ours = items.filter(|(_, item)| Some(&item.fonso) == fonso.as_ref());
                if let Some((at, _)) = ours.next_back() {
                    let item = &mut self.person.items[at];
                    item.may_be_gone = true;
                    let draft = match item.what.clone() {
                        What::Note(key) => Draft::Note(key),
                        What::Answer(id) => Draft::Answer(id),
                    };
                    self.on_notes(OnNotes::Discard(draft));
                }
            }
            19 => match self.notes_page().bar.way.clone() {
                Some(Way::Waits {
                    number,
                    end: WayOut::Delete,
                    ..
                }) if self.random.once_in(4) => {
                    let fonso = self.noted_fonso();
                    // Only the core knows which notes are in the set that is deleted.
                    for item in &mut self.person.items {
                        item.may_be_gone |= Some(&item.fonso) == fonso.as_ref();
                    }
                    self.on_notes(OnNotes::Delete(number));
                }
                Some(Way::Waits { number, .. } | Way::NotChecked { number }) => {
                    self.on_notes(OnNotes::TakeBack(number));
                }
                _ => self.on_notes(OnNotes::TryNow),
            },
            20 | 21 => {
                let versions = &self.notes_page().versions;
                if !versions.is_empty() {
                    let numbers: Vec<u64> = versions.iter().map(|its| its.number).collect();
                    let number = self.random.one_of(&numbers);
                    let all = [VersionShows::AsItWas, VersionShows::Changes];
                    let shows = self.random.one_of(&all);
                    self.on_notes(OnNotes::OpenVersion {
                        number,
                        shows,
                        line: Some(3),
                    });
                }
            }
            22 => self.on_notes(OnNotes::CloseVersion),
            _ => {
                let new = self.notes_page().rows.values().find(|row| row.row.is_new);
                if let Some(note) = new.map(|row| row.row.key.clone()) {
                    self.on_notes(OnNotes::Saw(note));
                }
            }
        }
    }

    // What everybody else does

    /// The Fonso or the person's other device writes, the file changes, or the computers can't take notes because the Fonso
    /// is just about to move.
    pub fn somebody_else_writes(&mut self) {
        let ids: Vec<String> = self.truth.fonsos.keys().cloned().collect();
        if ids.is_empty() {
            return;
        }
        let id = ids[self.random.below(ids.len())].clone();
        let what = self.random.below(10);
        let nth = self.random.below(100);
        let is_fonso = self.random.once_in(2);
        let author = if is_fonso {
            json!({ "kind": "agent", "id": id })
        } else {
            json!({ "kind": "user" })
        };
        let file = write_file(&mut self.random);
        let paper = self.truth.papers.get_mut(&id).expect("each has one");
        let service = &mut paper.service;
        match what {
            0..3 => paper.is_now(&file),
            3 => service.is_moving ^= true,
            4 => {
                let notes = json!([{ "kind": "finding", "text": "A new review." }]);
                let review = service.begins(subject(&id, &paper.text), notes, author);
                service.review(&review).agent = id;
            }
            _ => {
                service.clock += 1;
                let at = service.clock;
                let Some(review) = service.reviews.last_mut() else {
                    return;
                };
                let ids = review.notes.iter().filter_map(|note| note["id"].as_str());
                let ids: Vec<String> = ids.map(str::to_owned).collect();
                if ids.is_empty() {
                    return;
                }
                let note = &ids[nth % ids.len()];
                if what == 9 {
                    review.marks(note, author, "done", Value::Null, at);
                } else {
                    review.answers(note, author, "Another answer.", at);
                }
                let review = ReviewId::from(review.id.as_str());
                if is_fonso && nth.is_multiple_of(3) {
                    self.signal(Signal::ReviewAlert(review));
                }
            }
        }
    }

    // What is looked at

    /// Fewer computers are paired. What was written for the Fonsos of the others is gone.
    pub fn notes_may_go(&mut self) {
        for item in &mut self.person.items {
            item.may_be_gone = true;
        }
    }

    /// The app has ended. It writes down what was typed after half a second.
    pub fn notes_without_an_app(&mut self) {
        for item in &mut self.person.items {
            item.may_be_gone |= self.settled_at < item.typed_at + SECOND;
        }
    }

    /// No word arrives twice, and none is called sent that hasn't arrived.
    pub fn check_the_notes(&self) {
        for item in &self.person.items {
            let count = self.truth.arrived(&item.word);
            assert!(count <= 1, "{item:?} has arrived {count} times");
        }
        let page = self
            .screens
            .notes
            .as_ref()
            .filter(|_| self.view == View::Notes);
        for row in page.iter().flat_map(|page| page.rows.values()) {
            let row = &row.row;
            let answers = row
                .answers
                .iter()
                .map(|answer| (&answer.text, answer.stands));
            let own = [Some(&row.text), row.wording.as_ref()]
                .into_iter()
                .flatten();
            for (text, stands) in own.map(|text| (text, row.stands)).chain(answers) {
                for word in words_in(text) {
                    let has_arrived = self.truth.arrived(&word) == 1;
                    assert!(has_arrived || stands != Stands::Sent, "{word} isn't sent");
                }
            }
        }
    }

    /// The world is well. The person looks at each document and sends what is there. Then every word has arrived, unless its
    /// Fonso is where the phone can't reach it: there it still stands on the page. Says how many were looked for.
    pub fn check_what_was_written(&mut self) -> usize {
        for paper in self.truth.papers.values_mut() {
            paper.service.is_moving = false;
        }
        let there: BTreeSet<String> = (self.person.items.iter())
            .map(|item| item.fonso.clone())
            .filter(|fonso| self.truth.fonsos.contains_key(fonso))
            .collect();
        let mut looked_for = 0;
        for fonso in there {
            let is_reachable = self.is_paired(self.truth.fonsos[&fonso].at);
            self.open_notes(&fonso);
            self.run(5 * SECOND);
            self.shows_the_document(false);
            self.run(5 * SECOND);
            for _ in 0..3 {
                self.sends_the_notes();
                self.run(6 * MINUTE);
            }
            let page = self.notes_page();
            let bar = &page.bar;
            if is_reachable {
                assert_eq!(bar.on_their_way, Count::default(), "{bar:?}");
                assert_eq!(bar.to_send, Count::default(), "{bar:?}");
            }
            let mut on_the_page = String::new();
            for row in page.rows.values().map(|row| &row.row) {
                on_the_page.push_str(&row.text);
                on_the_page.push_str(row.wording.as_deref().unwrap_or_default());
                (row.answers.iter()).for_each(|answer| on_the_page.push_str(&answer.text));
            }
            let items = self.person.items.iter();
            for item in items.filter(|item| item.fonso == fonso && !item.may_be_gone) {
                looked_for += 1;
                let count = self.truth.arrived(&item.word);
                let waits = !is_reachable && on_the_page.contains(&item.word);
                assert!(count == 1 || waits, "{item:?} is lost: {bar:?}");
            }
        }
        self.show(View::Home);
        self.run(MINUTE);
        looked_for
    }
}

fn document(fonso: &str) -> Document {
    Document::File {
        fonso: fonso.into(),
        path: path_of(fonso),
    }
}

fn spot(block: u64, letter: u32) -> Spot {
    Spot {
        piece: Piece { block, text: 0 },
        letter,
    }
}

const ON_LINE_3: fn() -> Selected = || Selected::Between(spot(3, 0), spot(3, u32::MAX));

/// Two computers, a Fonso with a document on each, and the notes of the first one are open.
pub fn at_a_document() -> (World, String) {
    let mut world = World::new(2, 1);
    let mut fonso = String::new();
    world.change_truth(|truth| {
        truth.notes = true;
        fonso = truth.hire(0);
        truth.hire(1);
    });
    world.open();
    world.run(MINUTE);
    opens(&mut world, &fonso);
    (world, fonso)
}

fn opens(world: &mut World, fonso: &str) {
    world.open_notes(fonso);
    world.run(2 * SECOND);
    world.shows_the_document(false);
    world.run(2 * SECOND);
}

fn count(notes: usize, answers: usize) -> Count {
    Count {
        notes,
        answers,
        marks: 0,
    }
}

#[test]
fn a_note_goes_from_the_selection_to_the_receipt() {
    let (mut world, fonso) = at_a_document();
    let key = world
        .writes_a_note(Writes::Comment, ON_LINE_3())
        .expect("a note");
    world.run(SECOND);
    let page = world.notes_page();
    assert_eq!(page.bar.to_send, count(1, 0));
    let row = &page.rows[&key];
    assert_eq!(
        row.row.quote.as_deref(),
        Some("We ship in **three** weeks.")
    );
    assert_eq!(row.tint.len(), 1, "it's tinted where it was marked");
    world.sends_the_notes();
    world.run(5 * SECOND);
    let page = world.notes_page();
    assert_eq!(page.rows[&key].row.stands, Stands::Sent);
    assert!(page.bar.is_sent);
    let service = &world.truth.papers[&fonso].service;
    let changes = service
        .served
        .iter()
        .filter(|(name, _)| name == "review.create");
    assert_eq!(changes.count(), 1);
    // It waits only for other notes on this document, and nothing else waits for it.
    let lane = Sequence::document(&document(&fonso).key());
    assert_eq!(world.person.lanes_of_notes, [lane]);
    world.check_the_notes();
}

/// The words are drawn without the stars, and the note quotes them with these.
#[test]
fn a_selection_in_markdown_is_quoted_as_it_stands_in_the_file() {
    let (mut world, _) = at_a_document();
    world.shows_the_document(true);
    world.run(SECOND);
    let on = Selected::Between(spot(1, 8), spot(1, 22));
    let key = world.writes_a_note(Writes::Comment, on).expect("a note");
    let row = &world.notes_page().rows[&key];
    assert_eq!(row.row.quote.as_deref(), Some("in **three** weeks"));
    let [tint] = &row.tint[..] else {
        panic!("one piece: {:?}", row.tint);
    };
    assert_eq!(tint.letters, 8..22);
}

/// The app ends after each single step between the tap and the receipt, and nobody opens the document again.
#[test]
fn wherever_the_app_ends_the_notes_arrive_once_and_without_a_page() {
    let mut steps = 0;
    loop {
        let (mut world, _) = at_a_document();
        world.writes_a_note(Writes::Comment, ON_LINE_3());
        world.run(2 * SECOND);
        let item = world.person.items[0].word.clone();
        world.sends_the_notes();
        let mut left = steps;
        while left > 0 && !world.notes_page().bar.is_sent {
            left -= 1;
            // One step at a time, and the network in between.
            world.half_settle(1);
            if left % 4 == 0 {
                let now = world.now();
                world.run(20);
                assert_eq!(world.now(), now + 20);
            }
        }
        let was_sent = world.notes_page().bar.is_sent;
        world.person.open = None;
        world.view = View::Home;
        world.end_core();
        world.open();
        world.run(MINUTE);
        let arrived = world.truth.arrived(&item);
        assert!(arrived <= 1, "after {steps} steps: {arrived} times");
        if arrived == 0 {
            // The tap itself hasn't reached the storage. The note is a draft.
            let fonso = world.person.items[0].fonso.clone();
            opens(&mut world, &fonso);
            assert_eq!(world.notes_page().bar.to_send, count(1, 0), "{steps}");
            assert!(!was_sent);
        }
        if was_sent {
            break;
        }
        steps += 1;
        assert!(steps < 200, "it never arrives");
    }
    assert!(steps > 10, "only {steps}");
}

/// The first set gets no answer. The document of another computer doesn't wait for it at all, and one of the same computer
/// only until that call has ended, because a computer gets one change after the other.
#[test]
fn a_set_without_an_answer_holds_up_no_other_document() {
    for (at, wait) in [(1, 5 * SECOND), (0, 32 * SECOND)] {
        let (mut world, first) = at_a_document();
        let mut other = String::new();
        world.change_truth(|truth| other = truth.hire(at));
        world.manners.insert(0, Manner::Vanishes);
        world.writes_a_note(Writes::Comment, Selected::Whole);
        world.sends_the_notes();
        world.run(SECOND);
        world.manners.clear();
        opens(&mut world, &other);
        world.writes_a_note(Writes::Comment, Selected::Whole);
        world.sends_the_notes();
        world.run(wait);
        let [one, two] = &world.person.items[..] else {
            panic!("two notes");
        };
        assert_eq!((&one.fonso, &two.fonso), (&first, &other));
        assert_eq!(world.truth.arrived(&two.word), 1);
        let one = one.word.clone();
        world.run(2 * MINUTE);
        assert_eq!(world.truth.arrived(&one), 1, "it goes once more by itself");
    }
}

/// The person sends and leaves the app at once. It stays connected until the notes are there.
#[test]
fn notes_go_when_the_app_is_left_right_after_the_tap() {
    let (mut world, _) = at_a_document();
    world.delay = 2 * SECOND;
    world.writes_a_note(Writes::Comment, Selected::Whole);
    world.sends_the_notes();
    world.go_back();
    world.run(MINUTE);
    assert_eq!(world.truth.arrived(&world.person.items[0].word), 1);
    assert_eq!(world.tally.links, 2, "over the connections of before");
}

/// Hundreds of notes stand on the page, and one more letter sends one row.
#[test]
fn one_letter_more_is_one_row() {
    let (mut world, fonso) = at_a_document();
    let paper = world.truth.papers.get_mut(&fonso).expect("it's there");
    let note = |number| json!({ "kind": "comment", "text": format!("Note {number}") });
    let notes: Vec<Value> = (0..300).map(note).collect();
    let author = json!({ "kind": "agent", "id": fonso });
    let review = (paper.service).begins(subject(&fonso, &paper.text), notes.into(), author);
    paper.service.review(&review).agent.clone_from(&fonso);
    opens(&mut world, &fonso);
    let key = world
        .writes_a_note(Writes::Comment, ON_LINE_3())
        .expect("a note");
    world.run(SECOND);
    assert_eq!(world.notes_page().rows.len(), 301);
    let field = Field::Words(key);
    let text = "Two weeks, not three".to_owned();
    world.on_notes(OnNotes::Typed {
        field,
        edition: 0,
        text,
    });
    world.settle();
    assert_eq!(world.notes_page().new_rows, 1);
}

/// After the Fonso has moved, the old computer says that it knows nothing of the review. That isn't the last word.
#[test]
fn notes_follow_their_fonso_to_another_computer() {
    for has_heard in [false, true] {
        let (mut world, fonso) = at_a_document();
        world.writes_a_note(Writes::Comment, Selected::Whole);
        world.sends_the_notes();
        world.run(5 * SECOND);
        world.writes_a_note(Writes::Comment, Selected::Whole);
        let moves = |truth: &mut Truth| {
            let its = truth.fonsos.get_mut(&fonso).expect("it's there");
            its.at = 1;
            its.epoch += 1;
        };
        if has_heard {
            world.change_truth(moves);
        } else {
            // Nobody tells it, so the phone finds out by the refusal.
            moves(&mut world.truth);
        }
        world.sends_the_notes();
        world.run(30 * SECOND);
        for item in &world.person.items {
            assert_eq!(world.truth.arrived(&item.word), 1, "{has_heard}");
        }
    }
}

#[test]
fn an_alert_opens_the_document_of_its_review() {
    let (mut world, fonso) = at_a_document();
    let key = world
        .writes_a_note(Writes::Question, ON_LINE_3())
        .expect("a note");
    world.sends_the_notes();
    world.run(5 * SECOND);
    let service = &mut world
        .truth
        .papers
        .get_mut(&fonso)
        .expect("it's there")
        .service;
    let review = ReviewId::from(service.newest().id.as_str());
    let author = json!({ "kind": "agent", "id": fonso });
    service
        .newest()
        .answers("n1", author, "Two weeks it is.", 1_800_000_000_000);

    // The document is open: the answer is read at once.
    world.signal(Signal::ReviewAlert(review.clone()));
    world.run(SECOND);
    assert_eq!(world.notes_page().rows[&key].row.answers.len(), 1);
    assert!(world.notes_page().rows[&key].row.is_new);
    assert_eq!(world.notes_page().bar.new_answers, 1);

    // It isn't, and the review is all that the alert says. Without a network the phone knows it from what it has kept.
    for has_network in [true, false] {
        world.show(View::Home);
        world.end_core();
        if !has_network {
            world.vanish(0, 0);
            world.vanish(1, 0);
        }
        world.open();
        world.open_page(OpenPage::Notes(OpenNotes::Review {
            review: review.clone(),
            sender: Some(key_of(0).into()),
        }));
        world.run(5 * SECOND);
        assert_eq!(
            world.noted_fonso().as_deref(),
            Some(&*fonso),
            "{has_network}"
        );
        assert_eq!(world.notes_page().about.begins_at, Some(key.clone()));
        assert_eq!(world.notes_page().rows[&key].row.answers.len(), 1);
    }

    // Nobody has it any more.
    world.come_back(0);
    world.come_back(1);
    world.run(MINUTE);
    world.open_page(OpenPage::Notes(OpenNotes::Review {
        review: "rv_nobody".into(),
        sender: None,
    }));
    world.run(5 * SECOND);
    let gone = OpenedNotes::Cannot(CannotOpen::Gone);
    assert_eq!(world.notes_page().opened, gone);
}

/// A feature that only listens to the facts.
pub struct Listener(pub Arc<Mutex<Arc<Facts>>>);

impl Feature for Listener {
    const NAME: &'static str = "listener";
    const CHANGES: &'static [(&'static str, &'static str)] = &[];
    const KEEPS: usize = 0;
    type Open = ();
    type Input = ();
    type Page = ();

    fn new(_: phone_core::phone_feature::Random) -> Self {
        Self(Arc::default())
    }

    fn hears(&mut self, _: Event<(), ()>, facts: &Arc<Facts>, _: Now) -> Vec<Order<(), ()>> {
        *self.0.lock().expect("nobody panics with it") = facts.clone();
        Vec::new()
    }

    fn wake_at(&self) -> Option<Millis> {
        None
    }
}

#[test]
fn the_features_know_which_review_is_on_the_screen_and_which_questions_wait() {
    let heard: Arc<Mutex<Arc<Facts>>> = Arc::default();
    let its = heard.clone();
    let mut world = World::new(2, 1);
    world.features = Arc::new(move || vec![Boxed::new(Listener(its.clone()))]);
    let (mut fonso, mut question) = (String::new(), String::new());
    world.change_truth(|truth| {
        truth.notes = true;
        fonso = truth.hire(0);
        // A question can be about the document, and then that has a review from the beginning.
        truth.notes = false;
        question = truth.ask(&fonso);
        truth.notes = true;
    });
    world.open();
    world.run(MINUTE);
    let facts = || heard.lock().expect("nobody panics with it").clone();
    let waits = (fonso.as_str().into(), question.as_str().into());
    assert_eq!(*facts().questions, [waits]);
    assert_eq!(facts().open_review, None);

    // The document has no review before something is sent.
    opens(&mut world, &fonso);
    assert_eq!(facts().open_review, None);
    world.writes_a_note(Writes::Question, ON_LINE_3());
    world.sends_the_notes();
    world.run(5 * SECOND);
    let paper = world.truth.papers.get_mut(&fonso).expect("it's there");
    let review = paper.service.newest().id.clone();
    let is_open = |answered_at| {
        Some(OpenReview {
            computer: key_of(0).into(),
            fonso: fonso.as_str().into(),
            review: review.as_str().into(),
            answered_at,
        })
    };
    assert_eq!(facts().open_review, is_open(None));

    // The answer counts from when it stands on the page, with the moment that the computer has for it.
    let at = 1_800_000_000_000;
    let author = json!({ "kind": "agent", "id": fonso });
    let paper = world.truth.papers.get_mut(&fonso).expect("it's there");
    paper
        .service
        .newest()
        .answers("n1", author, "Two weeks it is.", at);
    world.signal(Signal::ReviewAlert(review.as_str().into()));
    world.run(SECOND);
    assert_eq!(facts().open_review, is_open(Some(at)));
    world.go_back();
    world.run(SECOND);
    assert_eq!(facts().open_review, None);
    world.go_front();
    world.run(SECOND);
    assert_eq!(facts().open_review, is_open(Some(at)));
    world.show(View::Home);
    world.run(SECOND);
    assert_eq!(facts().open_review, None);
}

/// Only the review is known, and nobody can say whose it is. Its Fonso goes from the second computer to the first one while they
/// are asked, so both can say that they don't have it.
#[test]
fn a_review_that_passes_by_while_the_computers_are_asked_is_found() {
    for after in (0..=600).step_by(50) {
        let (mut world, _) = at_a_document();
        world.show(View::Home);
        let mut fonso = String::new();
        world.change_truth(|truth| fonso = truth.hire(1));
        world.run(MINUTE);
        let paper = world.truth.papers.get_mut(&fonso).expect("it has one");
        let about = subject(&fonso, "One line.");
        let author = json!({ "kind": "agent", "id": fonso });
        let notes = json!([{ "clientNoteId": "n", "kind": "comment", "text": "Look." }]);
        let review = paper.service.begins(about, notes, author);
        world.open_page(OpenPage::Notes(OpenNotes::Review {
            review: review.as_str().into(),
            sender: None,
        }));
        world.run(after);
        world.change_truth(|truth| truth.arrives(&fonso, 0));
        world.run(10 * SECOND);
        let is_open = matches!(world.notes_page().opened, OpenedNotes::On { .. });
        assert!(is_open, "after {after}: {:?}", world.notes_page().opened);
    }
}

#[test]
fn an_earlier_version_is_loaded_once_and_shows_what_has_changed() {
    let (mut world, fonso) = at_a_document();
    let old = world.truth.papers[&fonso].text.clone();
    world.writes_a_note(Writes::Comment, ON_LINE_3());
    world.sends_the_notes();
    world.run(5 * SECOND);
    let paper = world.truth.papers.get_mut(&fonso).expect("it's there");
    paper.is_now(&old.replace("three", "two"));
    // Another core knows no text any more.
    world.end_core();
    world.open();
    opens(&mut world, &fonso);
    let versions = world.notes_page().versions.clone();
    assert_eq!(versions.len(), 1);
    let was = Where::Lines { first: 3, last: 3 };
    assert_eq!(versions[0].notes[0].place, was);

    let looks = |world: &World| world.tally.looks.get("artifact.read_range").copied();
    let state = |world: &mut World, shows| {
        let number = versions[0].number;
        world.on_notes(OnNotes::OpenVersion {
            number,
            shows,
            line: None,
        });
        world.run(SECOND);
        let page = world.screens.version.clone().expect("the sheet");
        page.open.expect("it's open").state
    };
    let VersionIs::Rows {
        count,
        window,
        notes,
    } = state(&mut world, VersionShows::AsItWas)
    else {
        panic!("rows");
    };
    assert_eq!((count, window.rows.len(), notes.len()), (5, 5, 1));
    assert!(window.rows[2].is_noted);
    assert_eq!(looks(&world), Some(1));
    let VersionIs::Rows { window, .. } = state(&mut world, VersionShows::Changes) else {
        panic!("rows");
    };
    let changed = window
        .rows
        .iter()
        .filter(|row| !matches!(row.is, RowIs::Same { .. }));
    let changed: Vec<_> = changed.map(|row| (row.is, row.text.as_str())).collect();
    let expected = [
        (RowIs::Gone(3), "We ship in **three** weeks."),
        (RowIs::New(3), "We ship in **two** weeks."),
    ];
    assert_eq!(changed, expected);
    assert_eq!(looks(&world), Some(1), "it's loaded once");
    // The document goes back to what it was while the sheet is open.
    world
        .truth
        .papers
        .get_mut(&fonso)
        .expect("it's there")
        .is_now(&old);
    world.shows_the_document(false);
    world.run(SECOND);
    let page = world.screens.version.clone().expect("the sheet");
    assert_eq!(page.open.expect("it's open").state, VersionIs::Unchanged);
}

/// Three megabytes come in pieces, and a copy that isn't what it claims to be is never shown.
#[test]
fn a_large_copy_comes_in_pieces_and_is_checked() {
    for is_damaged in [false, true] {
        let (mut world, fonso) = at_a_document();
        let paper = world.truth.papers.get_mut(&fonso).expect("it's there");
        let long = "A line of the plan that says little.\n".repeat(19_000);
        paper.is_now(&format!("{long}{long}{long}{long}").replacen("little", "nothing", 1));
        let short = paper.text.lines().count();
        world.shows_the_document(false);
        world.run(SECOND);
        world.writes_a_note(Writes::Comment, ON_LINE_3());
        world.sends_the_notes();
        world.run(5 * SECOND);
        let paper = world.truth.papers.get_mut(&fonso).expect("it's there");
        if is_damaged {
            for copy in paper.service.copies.values_mut() {
                *copy = copy.replace("nothing", "notsing");
            }
        }
        paper.is_now("Another plan.\n");
        world.end_core();
        world.open();
        opens(&mut world, &fonso);
        let number = world.notes_page().versions[0].number;
        world.on_notes(OnNotes::OpenVersion {
            number,
            shows: VersionShows::AsItWas,
            line: None,
        });
        world.run(10 * SECOND);
        assert_eq!(world.tally.looks["artifact.read_range"], 3);
        let page = world.screens.version.clone().expect("the sheet");
        let state = page.open.expect("it's open").state;
        if is_damaged {
            assert_eq!(
                state,
                VersionIs::Cannot {
                    reason: CannotShow::Mismatch,
                    can_pass: false
                }
            );
        } else {
            assert!(short > 20_000);
            let VersionIs::TooLong { notes } = state else {
                panic!("{state:?}");
            };
            let [VersionNote { place, .. }] = notes[..] else {
                panic!("one note");
            };
            assert_eq!(place, Where::Lines { first: 3, last: 3 });
        }
    }
}

// With a question's answer

/// A question about the document of the first Fonso is open, and the person has notes on it.
fn at_a_question(answers: usize) -> (World, String) {
    let (mut world, fonso) = at_a_document();
    let mut question = String::new();
    world.change_truth(|truth| {
        question = truth.ask(&fonso);
        truth.wants_a_verdict(&question);
    });
    opens(&mut world, &fonso);
    world.writes_a_note(Writes::Comment, ON_LINE_3());
    world.writes_a_note(Writes::Change, ON_LINE_3());
    for _ in 0..answers {
        let note = world
            .notes_page()
            .rows
            .values()
            .find(|row| row.row.can_answer);
        let note = note.expect("the Fonso has asked").row.key.clone();
        world.answers_a_note(note);
    }
    world.run(SECOND);
    world.open_question(&question);
    world.run(3 * SECOND);
    (world, question)
}

fn along(world: &World) -> Along {
    let document = world.question().document.as_ref();
    document.expect("it's about a document").along.clone()
}

fn approves(world: &mut World) {
    world.on_question(OnQuestion::Chose {
        question: None,
        option: "Staging".to_owned(),
    });
    world.run(SECOND);
    world.send_the_answer();
    world.run(10 * SECOND);
}

fn all_arrived(world: &World) -> Vec<usize> {
    let items = world.person.items.iter();
    items.map(|item| world.truth.arrived(&item.word)).collect()
}

/// The answer to the Fonso's note can't be in the same call. It goes first.
#[test]
fn notes_go_with_an_answer_and_the_page_says_so_before() {
    for (answers, ends) in [(0, false), (1, false), (1, true)] {
        let (mut world, question) = at_a_question(answers);
        assert_eq!(along(&world), Along::Go(count(2, answers)));
        if ends {
            // The app has ended since, and nobody has opened the document.
            world.end_core();
            world.open();
            world.run(5 * SECOND);
            assert_eq!(along(&world), Along::Go(count(2, answers)));
        }
        approves(&mut world);
        assert_eq!(all_arrived(&world), vec![1; 2 + answers]);
        let done = world.truth.asked.done.iter();
        let done = done.filter(|(_, name, _)| name.starts_with("ask") || name.starts_with("rev"));
        let done: Vec<_> = done.map(|(_, name, params)| (*name, params)).collect();
        let (last, params) = done.last().expect("an answer");
        assert_eq!(*last, "ask.persist_answer");
        assert_eq!(
            params["reviewRound"]["notes"].as_array().map(Vec::len),
            Some(2)
        );
        assert_eq!(done.len(), 1 + answers);
        assert!(world.truth.asked.ended.contains_key(&question));
    }
}

#[test]
fn a_verdict_takes_its_photos_along_beside_the_notes() {
    let (mut world, question) = at_a_question(1);
    world.truth.asked.takes_photos = true;
    // The question's row has changed, and in the next session the computer says how it takes photos.
    world.change_truth(|_| {});
    world.break_sessions(0);
    world.run(10 * SECOND);
    let photos = [90_000, 200_000].map(|size| world.adds_a_photo(PhotosOf::Answer, size));
    world.run(SECOND);
    approves(&mut world);
    world.run(10 * SECOND);
    assert_eq!(all_arrived(&world), [1; 3]);
    let done = world.truth.asked.done.iter();
    let mut answers = done.filter(|(_, name, _)| *name == "ask.persist_answer");
    let (.., params) = answers.next().expect("an answer");
    assert_eq!(
        params["reviewRound"]["notes"].as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(params["attachments"].as_array().map(Vec::len), Some(2));
    let sent = photos.map(|photo| world.digest_of_photo(&photo));
    assert_eq!(world.truth.asked.said[0].photos, sent);
    assert!(world.truth.asked.ended.contains_key(&question));
    world.check_all_photos();
}

#[test]
fn when_what_goes_first_is_refused_the_answer_and_the_notes_stay() {
    let (mut world, question) = at_a_question(1);
    let refusal = ("invalid_state".to_owned(), Value::Null);
    for paper in world.truth.papers.values_mut() {
        paper.service.refuses = Some(refusal.clone());
    }
    approves(&mut world);
    assert_eq!(all_arrived(&world), [0, 0, 0]);
    assert!(world.truth.open_question(&question).is_some());
    let Along::NotSent { count: stays, .. } = along(&world) else {
        panic!("{:?}", along(&world));
    };
    assert_eq!(stays, count(2, 1));
    // "Answer without the notes" sends nothing by itself.
    world.on_question(OnQuestion::WithoutNotes);
    world.run(5 * SECOND);
    assert_eq!(along(&world), Along::Stay(count(2, 1)));
    assert!(world.truth.open_question(&question).is_some());
    world.send_the_answer();
    world.run(5 * SECOND);
    assert!(world.truth.open_question(&question).is_none());
    assert_eq!(all_arrived(&world), [0, 0, 0]);
    let fonso = world.person.items[0].fonso.clone();
    opens(&mut world, &fonso);
    assert_eq!(
        world.notes_page().bar.to_send,
        count(2, 1),
        "they're drafts"
    );
}

/// Nobody knows whether the answer was recorded, and then the app ends. The question says it.
#[test]
fn after_a_doubt_and_the_end_of_the_app_the_question_says_what_became_of_the_notes() {
    for (manner, arrives) in [(Manner::LosesTheAnswer, true), (Manner::Vanishes, false)] {
        let (mut world, _) = at_a_question(0);
        world.manners.insert(0, manner);
        approves(&mut world);
        world.manners.clear();
        world.person.open = None;
        world.view = View::Home;
        world.end_core();
        world.open();
        world.run(MINUTE);
        assert_eq!(all_arrived(&world), [usize::from(arrives); 2]);
        let fonso = world.person.items[0].fonso.clone();
        opens(&mut world, &fonso);
        let expected = if arrives { count(0, 0) } else { count(2, 0) };
        assert_eq!(world.notes_page().bar.to_send, expected);
        assert_eq!(world.notes_page().bar.way, None);
        world.check_the_notes();
    }
}

/// The question has gone along with its Fonso, and the answer with its notes goes after them.
#[test]
fn an_answer_with_notes_follows_its_fonso() {
    let (mut world, question) = at_a_question(0);
    // Nobody tells it, so the phone finds out by the refusal.
    let fonso = world.person.items[0].fonso.clone();
    let its = world.truth.fonsos.get_mut(&fonso).expect("it's there");
    its.at = 1;
    its.epoch += 1;
    approves(&mut world);
    world.run(10 * SECOND);
    assert_eq!(all_arrived(&world), [1, 1]);
    assert_eq!(world.truth.asked.ended[&question].at, 1);
}

/// The page says that it waits, and nothing of the notes goes without the answer.
#[test]
fn an_answer_with_notes_waits_until_its_fonso_has_arrived() {
    let (mut world, question) = at_a_question(0);
    let fonso = world.person.items[0].fonso.clone();
    world.change_truth(|truth| truth.moves_on(&fonso, 1, false));
    approves(&mut world);
    let sending = world.question().sending.expect("it's on its way");
    assert!(sending.waits_for_a_move && sending.can_be_taken_back);
    assert_eq!(all_arrived(&world), [0, 0]);
    world.change_truth(|truth| truth.moves_on(&fonso, 1, false));
    world.run(15 * SECOND);
    assert_eq!(all_arrived(&world), [1, 1]);
    assert_eq!(world.truth.asked.ended[&question].at, 1);
}

/// Taken back, the notes are drafts again, and they can go with the next answer.
#[test]
fn notes_come_back_with_an_answer_that_is_taken_back() {
    let (mut world, question) = at_a_question(0);
    let fonso = world.person.items[0].fonso.clone();
    world.change_truth(|truth| truth.moves_on(&fonso, 1, false));
    approves(&mut world);
    world.on_question(OnQuestion::Recall);
    world.run(SECOND);
    assert_eq!(world.question().sending, None);
    assert_eq!(along(&world), Along::Go(count(2, 0)));
    // The move is given up, and the same computer takes both.
    world.change_truth(|truth| truth.moves_on(&fonso, 1, true));
    world.run(5 * SECOND);
    assert!(world.truth.open_question(&question).is_some());
    approves(&mut world);
    assert_eq!(all_arrived(&world), [1, 1]);
    assert_eq!(world.truth.asked.ended[&question].at, 0);
}

// Notes on a version that was replaced

fn attached(question: &str, artifact: &str) -> Document {
    Document::Attachment {
        question: question.into(),
        artifact: artifact.to_owned(),
    }
}

/// A question of the first computer's Fonso with this document, on which the person has written two notes and one without words.
fn with_notes_on_an_attachment() -> (World, String) {
    let (mut world, fonso) = at_a_document();
    let mut question = String::new();
    world.change_truth(|truth| {
        question = truth.ask(&fonso);
        let attached = json!([{ "kind": "file", "artifactId": "art_1", "title": "plan.md" }]);
        truth.asked.attachments.insert(question.clone(), attached);
    });
    world.run(SECOND);
    let on = attached(&question, "art_1");
    world.open_page(OpenPage::Notes(OpenNotes::On(on)));
    world.run(SECOND);
    let text = "We ship in three weeks.\n";
    let version = sum_of(text);
    let folder = world.cache.path().join("documents");
    fs::create_dir_all(&folder).expect("it can be made");
    fs::write(folder.join(&version), text).expect("it can be written");
    world.core().shows_a_text(ShownText {
        file: version.as_str().into(),
        version: version.as_str().into(),
        is_markdown: false,
    });
    world.run(SECOND);
    for words in ["Two weeks", "Who does it?", " "] {
        let id = DraftId::from(world.new_words("draft"));
        let field = Field::Words(NoteKey::of(&id));
        world.on_notes(OnNotes::Begin {
            id,
            kind: Writes::Comment,
            on: Selected::Whole,
            version: version.as_str().into(),
        });
        let text = words.to_owned();
        world.on_notes(OnNotes::Typed {
            field,
            edition: 0,
            text,
        });
        world.settle();
    }
    world.open_question(&question);
    world.run(2 * SECOND);
    (world, question)
}

/// The Fonso changes what hangs on its question.
fn attaches(world: &mut World, question: &str, attachments: Value) {
    world.change_truth(|truth| {
        let its = truth.fonsos.values_mut();
        let mut its = its.filter_map(|fonso| fonso.questions.get_mut(question));
        *its.next().expect("it's open") += 1;
        (truth.asked.attachments).insert(question.to_owned(), attachments);
    });
    world.run(2 * SECOND);
}

fn waiting_on(artifact: &str, here: usize, earlier: Option<(usize, &str)>) -> WaitingNotes {
    WaitingNotes {
        documents: vec![DocumentNotes {
            artifact: artifact.to_owned(),
            here: count(here, 0),
            earlier: earlier.map(|(notes, opens)| EarlierNotes {
                count: count(notes, 0),
                opens: opens.to_owned(),
            }),
        }],
        on_removed: count(0, 0),
    }
}

/// Without this their notes would look lost: they stay with the version on which they were written, and that one isn't on the
/// question any more.
#[test]
fn the_page_of_a_question_says_that_notes_wait_on_a_version_that_was_replaced() {
    let (mut world, question) = with_notes_on_an_attachment();
    assert_eq!(world.question().waiting, waiting_on("art_1", 2, None));

    let new = json!([{ "kind": "file", "artifactId": "art_2", "title": "plan.md",
        "earlier": [{ "artifactId": "art_1", "byteCount": 24 }] }]);
    attaches(&mut world, &question, new);
    let on_the_old_one = waiting_on("art_2", 0, Some((2, "art_1")));
    assert_eq!(world.question().waiting, on_the_old_one);
    // Nobody has opened the document since the start of the app, and no computer is asked.
    world.end_core();
    world.open();
    world.open_question(&question);
    world.run(2 * SECOND);
    assert_eq!(world.question().waiting, on_the_old_one);

    attaches(&mut world, &question, json!([]));
    let removed = |notes| WaitingNotes {
        documents: Vec::new(),
        on_removed: count(notes, 0),
    };
    assert_eq!(world.question().waiting, removed(2));

    // The tap opens the old version with its notes, and the person deletes one.
    let on = attached(&question, "art_1");
    world.open_page(OpenPage::Notes(OpenNotes::On(on)));
    world.run(SECOND);
    let key = world.notes_page().order[0].clone();
    world.on_notes(OnNotes::Discard(Draft::Note(key)));
    world.settle();
    world.open_question(&question);
    world.settle();
    assert_eq!(world.question().waiting, removed(1));
}

/// The notes go with their computer. When it's paired again, its question must not count notes that nobody has any more.
#[test]
fn notes_that_went_with_their_computer_arent_counted_when_it_comes_back() {
    let (mut world, question) = with_notes_on_an_attachment();
    world.end_core();
    world.open();
    world.run(MINUTE);
    world.join(member_of([1]));
    world.run(MINUTE);
    world.join(member_of([0, 1]));
    world.run(MINUTE);
    world.open_question(&question);
    world.run(2 * SECOND);
    assert!(world.question().about.is_some());
    assert_eq!(world.question().waiting, WaitingNotes::default());
}

// Unpairing

#[test]
fn the_leaving_screen_does_not_call_a_note_on_its_way_lost() {
    let (mut world, _) = at_a_document();
    world.writes_a_note(Writes::Comment, ON_LINE_3());
    world.manners.insert(0, Manner::Slow(20 * SECOND));
    world.sends_the_notes();
    world.run(SECOND);
    world.writes_a_note(Writes::Comment, Selected::Whole);
    world.command(Kind::Leave(OnLeaving::Ask));
    world.settle();
    let app = world.screens.app.as_ref().unwrap();
    let [notes] = app.leaving.as_ref().unwrap().lost.notes.as_slice() else {
        panic!("one document");
    };
    assert_eq!(
        (notes.drafts, notes.on_their_way),
        (count(1, 0), count(1, 0))
    );

    world.report(phone_core::Report::AccountEnded(
        phone_core::AccountEnd::DeviceRemoved,
    ));
    world.run(5 * SECOND);
    let signed_out = world.screens.app.as_ref().unwrap().signed_out.unwrap();
    assert_eq!((signed_out.notes, signed_out.changes), (1, 1));
}

#[test]
fn before_a_computer_goes_its_unsent_notes_are_named_and_then_they_are_gone() {
    let (mut world, fonso) = at_a_document();
    world.writes_a_note(Writes::Comment, ON_LINE_3());
    world.writes_a_note(Writes::Comment, Selected::Whole);
    let other = world.truth.fonsos.keys().find(|id| **id != fonso).cloned();
    let other = other.expect("there are two");
    opens(&mut world, &other);
    world.writes_a_note(Writes::Comment, Selected::Whole);
    world.settle();
    // The last word was typed in this very moment.
    world.command_at(0, Kind::Unpair(OnLeaving::Ask));
    world.settle();
    let facts = world
        .screens
        .app
        .as_ref()
        .and_then(|app| app.leaving.clone());
    let facts = facts.expect("the page before it");
    assert_eq!(facts.what, Leaves::Computer(key_of(0).into()));
    let [lost] = &facts.lost.notes[..] else {
        panic!("{:?}", facts.lost);
    };
    assert_eq!(lost.document, Some(document(&fonso)));
    assert_eq!((lost.drafts, lost.on_their_way), (count(2, 0), count(0, 0)));

    let id = world.command_at(0, Kind::Unpair(OnLeaving::Yes));
    world.run(5 * SECOND);
    assert_eq!(world.screens.ends.get(&id), Some(&End::Done));
    opens(&mut world, &other);
    assert_eq!(
        world.notes_page().bar.to_send,
        count(1, 0),
        "that's another one"
    );
    opens(&mut world, &fonso);
    assert_eq!(world.notes_page().bar.to_send, count(0, 0));
}

/// Only a refusal about a note stands at it, and then it's a draft again.
#[test]
fn a_refused_set_comes_back_with_its_reason() {
    let (mut world, fonso) = at_a_document();
    world.writes_a_note(Writes::Comment, ON_LINE_3());
    let service = &mut world
        .truth
        .papers
        .get_mut(&fonso)
        .expect("it's there")
        .service;
    service.limit = 3;
    world.sends_the_notes();
    world.run(5 * SECOND);
    let bar = &world.notes_page().bar;
    assert_eq!(bar.to_send, count(1, 0));
    let Some(NotSent {
        problem: Problem::TooLong { limit: Some(3), .. },
        is_marked: true,
    }) = &bar.not_sent
    else {
        panic!("{bar:?}");
    };
}
