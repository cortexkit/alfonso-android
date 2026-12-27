//! The state machine: takes an event, applies it, and then looks at what has to be done.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use phone_merge::{ComputerKey, Millis, Now};

use crate::confirmed::{Confirmed, RunFully};
use crate::events::{
    Answer, AskId, Call, Chat, Event, FileName, HandOver, Note, Order, Own, Page, Rank, Stored,
    ViewId, Write, WriteId,
};
use crate::folder::{Entry, Folder, unfinished};
use crate::kind::Facts;
use crate::limits::REPORT;
use crate::links::{Hunt, OpenChat};
use crate::opening::{Load, LoadId, Step};
use crate::turn::Turn;
use crate::web::WebLoad;

/// What the folder and the store hold at the start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// All files in the folder.
    pub files: Vec<FoundFile>,
    /// All notes, each with the name of its file.
    pub notes: Vec<(String, Note)>,
    /// The paired computers. What belongs to no other one goes.
    pub paired: Vec<ComputerKey>,
    /// What the last [`Order::RunFully`] has stored.
    pub run_fully: Confirmed,
}

/// A file in the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundFile {
    /// Its name.
    pub name: String,
    /// How many bytes it has. After an empty battery, a file can be there under its name and be shorter than it was.
    pub bytes: u64,
}

/// What a question is about.
#[derive(Clone, Debug)]
pub(crate) enum About {
    /// Which of these files of a chat's links are there.
    Files(Chat, Vec<Arc<str>>),
    /// Whether the artifact of a chat's link is there.
    Artifact(Chat, Arc<str>, Hunt),
    /// A small picture in a chat.
    Small(Chat, crate::PictureKey),
    /// A document that is loaded.
    Load(LoadId, Step),
    /// The bundle of a page of the web.
    Bundle(ViewId),
}

#[derive(Debug)]
pub(crate) struct Out {
    pub computer: ComputerKey,
    pub about: About,
    until: Millis,
}

/// A file that gets its name with a write that is under way. It's whole and right, so it's kept even if the page is
/// closed by now.
#[derive(Debug)]
pub(crate) struct Keeping {
    pub name: FileName,
    unfinished: FileName,
    entry: Entry,
}

/// Decides what is loaded of documents and pictures, what they are and what is kept. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Documents {
    pub(crate) turn: Turn,
    /// The paired computers, and whether each answers.
    pub(crate) computers: BTreeMap<ComputerKey, bool>,
    /// The computers that have said in this session that they give files only in small pieces.
    pub(crate) gives_small_pieces: HashSet<ComputerKey>,
    pub(crate) out: BTreeMap<AskId, Out>,
    pub(crate) chats: BTreeMap<Chat, OpenChat>,
    pub(crate) loads: BTreeMap<LoadId, Load>,
    /// The pages of the web that somebody has asked for, beside the documents that they are made of.
    pub(crate) webs: BTreeMap<ViewId, WebLoad>,
    pub(crate) run_fully: RunFully,
    pub(crate) questions: HashSet<Arc<str>>,
    pub(crate) own: HashMap<Arc<str>, Own>,
    pub(crate) folder: Folder,
    pub(crate) keeping: BTreeMap<WriteId, Keeping>,
    /// So many bytes are free on the phone.
    pub(crate) free: u64,
}

impl Documents {
    /// Begins with what the folder and the store hold. No computer counts as answering before the first
    /// [`Answers`](Event::Answers).
    pub fn start(found: Found, now: Now) -> (Self, Vec<Order>) {
        let paired: HashSet<_> = found.paired.iter().collect();
        let files = found.files.into_iter().map(|file| (file.name, file.bytes));
        let (folder, gone) = Folder::start(files.collect(), found.notes, &paired);
        let is_paired = |name: &str| paired.iter().any(|key| key.as_str() == name);
        let run_fully = RunFully::read(&found.run_fully, is_paired);
        let mut documents = Self {
            turn: Turn::new(now),
            computers: found.paired.into_iter().map(|key| (key, false)).collect(),
            gives_small_pieces: HashSet::new(),
            out: BTreeMap::new(),
            chats: BTreeMap::new(),
            loads: BTreeMap::new(),
            webs: BTreeMap::new(),
            run_fully,
            questions: HashSet::new(),
            own: HashMap::new(),
            folder,
            keeping: BTreeMap::new(),
            free: 0,
        };
        documents.delete(gone);
        documents.settle();
        let orders = std::mem::take(&mut documents.turn.orders);
        (documents, orders)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Order> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.wake = None;
        self.turn.is_tick = event == Event::Tick;
        self.take(event);
        self.settle();
        std::mem::take(&mut self.turn.orders)
    }

    /// When [`Event::Tick`] is to be sent, on the steady clock, unless something else happens before. `None` if there is
    /// nothing to wait for. Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// What this page shows. `None` if it isn't open.
    pub fn page(&self, view: ViewId) -> Option<Page> {
        self.loads
            .get(&LoadId::Page(view))
            .map(|load| self.page_of(view, load))
    }

    /// What another app gets of this page's document. `None` if it isn't [ready](crate::State::Ready).
    pub fn hand_over(&self, view: ViewId) -> Option<HandOver> {
        self.loads.get(&LoadId::Page(view))?.hand_over()
    }

    /// How many bytes of documents wait in memory to be written. For tests, which count them.
    #[doc(hidden)]
    pub fn held(&self) -> u64 {
        self.loads.values().map(Load::held).sum()
    }

    /// The questions that wait for an answer. For tests.
    #[doc(hidden)]
    pub fn asking(&self) -> Vec<AskId> {
        self.out.keys().copied().collect()
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Answers(computer) => {
                self.end_session(&computer);
                self.computers.insert(computer.clone(), true);
                self.links_can_be_asked(&computer);
                self.loads_go_on(&computer);
                self.webs_go_on(&computer);
            }
            Event::Silent(computer) => {
                if let Some(answers) = self.computers.get_mut(&computer) {
                    *answers = false;
                    self.end_session(&computer);
                }
            }
            Event::Unpaired(computer) => self.unpaired(&computer),
            Event::SignedOut => self.signed_out(),
            Event::Clear => {
                let gone = self.folder.clear_but(&self.looked_at());
                self.delete(gone);
            }

            Event::Rows(chat, rows) => self.rows(chat, rows),
            Event::Left(chat) => self.left(&chat),
            Event::Questions(questions) => self.questions_are(questions),
            Event::Own(own) => self.own_are(own),

            Event::Open(view, opening) => {
                self.close(view);
                self.loads.insert(LoadId::Page(view), Load::new(opening));
            }
            Event::OpenLink(view, opening, words) => {
                self.close(view);
                self.loads
                    .insert(LoadId::Page(view), Load::new(opening).said_as(words));
            }
            Event::Load(view) => {
                if let Some(load) = self.loads.get_mut(&LoadId::Page(view)) {
                    load.wants_all = true;
                }
            }
            Event::Needs(view, at, length) => self.needs(view, at, length),
            Event::Free(bytes) => self.free = bytes,
            Event::Again(view) => self.again(view),
            Event::ShowNewer(view) => self.show_newer(view),
            Event::Close(view) => self.close(view),

            Event::Page(view) => self.show_web(view),
            Event::NeedsFile(view, file) => self.needs_file(view, file),
            Event::RunFully(view) => self.runs_fully(view),

            Event::Answered(ask, answer) => self.answered(ask, answer),
            Event::Looked(look, seen) => self.looked(look, seen),
            Event::Read(number, contents) => self.manifest_read(number, contents),
            Event::Stored(write, is_there) => self.stored(write, is_there),
            Event::FileGone(name) => self.file_gone(&name),
            Event::Tick => {}
        }
    }

    // Questions

    pub(crate) fn answers(&self, computer: &ComputerKey) -> bool {
        self.computers.get(computer) == Some(&true)
    }

    pub(crate) fn ask(
        &mut self,
        computer: &ComputerKey,
        call: Call,
        time: Millis,
        rank: Rank,
        about: About,
    ) -> AskId {
        let ask = AskId(self.turn.number());
        self.turn.order(Order::Ask {
            ask,
            computer: computer.clone(),
            call,
            time,
            rank,
        });
        let until = self.turn.after(time + REPORT);
        // It hasn't come, of course, but the machine has to be woken for it.
        self.turn.has_come(until);
        let out = Out {
            computer: computer.clone(),
            about,
            until,
        };
        self.out.insert(ask, out);
        ask
    }

    /// Gives up the questions about these things.
    pub(crate) fn forget(&mut self, is_over: impl Fn(&Out) -> bool) {
        for (ask, _) in self.out.extract_if(.., |_, out| is_over(out)) {
            self.turn.orders.push(Order::Forget(ask));
        }
    }

    fn answered(&mut self, ask: AskId, answer: Option<Answer>) {
        if let Some(out) = self.out.remove(&ask) {
            self.ended(ask, out, answer, false);
        }
    }

    /// Everything that was asked in the session is over. It says nothing about what was asked for.
    fn end_session(&mut self, computer: &ComputerKey) {
        // It can be a newer one when it's back.
        self.gives_small_pieces.remove(computer);
        let over: Vec<_> = (self.out)
            .extract_if(.., |_, out| out.computer == *computer)
            .collect();
        for (ask, out) in over {
            self.ended(ask, out, None, true);
        }
    }

    fn ended(&mut self, ask: AskId, out: Out, answer: Option<Answer>, session_is_over: bool) {
        match out.about {
            About::Files(chat, paths) => {
                self.files_answered(&chat, &paths, answer, session_is_over)
            }
            About::Artifact(chat, id, hunt) => {
                self.artifact_answered(chat, id, hunt, answer, session_is_over);
            }
            About::Small(chat, key) => self.small_answered(&chat, key, answer, session_is_over),
            About::Load(id, step) => {
                self.with_load(id, |documents, load| {
                    documents.load_answered(id, load, ask, step, answer);
                });
            }
            About::Bundle(view) => self.bundle_answered(view, answer),
        }
    }

    /// Lends a page's load out, so that it and everything else can change together.
    pub(crate) fn with_load(&mut self, id: LoadId, does: impl FnOnce(&mut Self, &mut Load)) {
        if let Some(mut load) = self.loads.remove(&id) {
            does(self, &mut load);
            self.loads.insert(id, load);
        }
    }

    // The folder

    /// A new unfinished file.
    pub(crate) fn unfinished(&mut self) -> FileName {
        unfinished(self.turn.number())
    }

    /// Writes a piece. With `keep`, it's the last one, and the file gets its name.
    pub(crate) fn write(
        &mut self,
        file: &FileName,
        at: u64,
        bytes: Vec<u8>,
        keep: Option<(FileName, Entry)>,
    ) -> WriteId {
        let number = WriteId(self.turn.number());
        let keep = keep.map(|(name, entry)| {
            let note = self.keeps(number, file, &name, entry);
            (name, note)
        });
        self.turn.order(Order::Write(Write {
            number,
            file: Arc::clone(file),
            at,
            bytes,
            keep,
        }));
        number
    }

    /// Gives a whole file its name.
    pub(crate) fn keep(&mut self, file: &FileName, name: FileName, entry: Entry) -> WriteId {
        let number = WriteId(self.turn.number());
        let note = self.keeps(number, file, &name, entry);
        self.turn.order(Order::Keep {
            number,
            file: Arc::clone(file),
            name,
            note,
        });
        number
    }

    fn keeps(
        &mut self,
        number: WriteId,
        file: &FileName,
        name: &FileName,
        mut entry: Entry,
    ) -> Note {
        let note = self.folder.note(&mut entry, self.turn.now.real);
        let keeping = Keeping {
            name: Arc::clone(name),
            unfinished: Arc::clone(file),
            entry,
        };
        self.keeping.insert(number, keeping);
        note
    }

    fn stored(&mut self, write: WriteId, is_there: bool) {
        if let Some(keeping) = self.keeping.remove(&write) {
            if !is_there {
                self.turn.order(Order::Delete(vec![keeping.unfinished]));
            } else if keeping.entry.places.is_empty() && self.folder.get(&keeping.name).is_none() {
                // Its computer was unpaired meanwhile.
                self.turn.order(Order::Delete(vec![keeping.name]));
            } else {
                self.folder.insert(keeping.name, keeping.entry);
            }
        }
        self.small_stored(write, is_there);
        self.load_stored(write, is_there);
    }

    /// Whether this file is just getting its name.
    pub(crate) fn is_being_kept(&self, name: &str) -> bool {
        self.keeping.values().any(|keeping| *keeping.name == *name)
    }

    /// A document that the phone has already, wherever it came from: the same checksum means the same bytes.
    pub(crate) fn has(&self, sha256: &str) -> Option<(Stored, Facts)> {
        if let Some(own) = self.own.get(sha256) {
            return Some((Stored::Own(Arc::clone(&own.path)), own.facts));
        }
        let (name, facts) = self.folder.whole(sha256)?;
        Some((Stored::Folder(name), facts))
    }

    /// Notes that a file was opened now, at this place.
    pub(crate) fn opened(&mut self, name: &FileName, place: Option<crate::folder::Place>) {
        let note = self.folder.opened(name, place, self.turn.now.real);
        self.note(name, note);
    }

    /// Notes that a page of the web has this file, found at this place.
    pub(crate) fn listed(&mut self, name: &FileName, place: crate::folder::Place) {
        let note = self.folder.listed(name, place);
        self.note(name, note);
    }

    /// Notes which files a page of the web has. This one is its list.
    pub(crate) fn lists(&mut self, name: &FileName, files: Vec<FileName>) {
        let note = self.folder.lists(name, files);
        self.note(name, note);
    }

    /// Notes that a file was shown in a row of a chat.
    pub(crate) fn shown_in_a_row(&mut self, name: &FileName) {
        let note = self.folder.shown(name, self.turn.now.real);
        self.note(name, note);
    }

    fn note(&mut self, name: &FileName, note: Option<Note>) {
        if let Some(note) = note {
            self.turn.order(Order::Note(Arc::clone(name), note));
        }
    }

    /// Deletes files that are no longer among the finished ones.
    pub(crate) fn delete(&mut self, names: Vec<FileName>) {
        if names.is_empty() {
            return;
        }
        for chat in self.chats.values_mut() {
            chat.files_are_gone(&names);
        }
        self.turn.order(Order::Delete(names));
    }

    /// The files that somebody looks at, or that a question is about. One that is just getting its name is among them:
    /// deleting an older one of the same name now would delete the new one.
    fn looked_at(&self) -> HashSet<FileName> {
        let mut held = HashSet::new();
        held.extend(
            self.keeping
                .values()
                .map(|keeping| Arc::clone(&keeping.name)),
        );
        for load in self.loads.values() {
            held.extend(load.holds().cloned());
        }
        for chat in self.chats.values() {
            chat.holds(&mut held);
        }
        held
    }

    /// Makes room for what is there and for what is coming.
    pub(crate) fn tidy(&mut self) {
        self.make_room(0);
    }

    /// The same, when so many more bytes are about to be written.
    pub(crate) fn make_room(&mut self, more: u64) {
        let loads: u64 = self.loads.values().map(Load::needs).sum();
        let kept: u64 = self
            .keeping
            .values()
            .map(|keeping| keeping.entry.bytes)
            .sum();
        let coming = loads + kept + more;
        if self.folder.is_untidy(coming) {
            let gone = self.folder.tidy(&self.looked_at(), coming);
            self.delete(gone);
        }
    }

    pub(crate) fn file_gone(&mut self, name: &FileName) {
        if self
            .keeping
            .values()
            .any(|keeping| keeping.unfinished == *name)
        {
            // It has another name by now, and everybody hears of it in a moment.
            return;
        }
        let was_there = self.folder.remove(name);
        let views: Vec<_> = (self.loads.iter())
            .filter(|(_, load)| load.shows(&Stored::Folder(Arc::clone(name))))
            .map(|(view, _)| *view)
            .collect();
        if was_there || !views.is_empty() {
            // Something may still lie under its name.
            for chat in self.chats.values_mut() {
                chat.file_has_vanished(name, &mut self.turn);
            }
            if self.is_being_kept(name) {
                // It has just been written once more, and nothing that comes now may delete it.
                for chat in self.chats.values_mut() {
                    chat.files_are_gone(std::slice::from_ref(name));
                }
            } else {
                self.delete(vec![Arc::clone(name)]);
            }
        }
        for view in views {
            self.with_load(view, |documents, load| documents.has_vanished(view, load));
        }
    }

    // The ends

    fn unpaired(&mut self, computer: &ComputerKey) {
        self.computers.remove(computer);
        self.gives_small_pieces.remove(computer);
        // What a page has asked for ends with the page.
        self.forget(|out| out.computer == *computer && !matches!(out.about, About::Load(..)));
        let chats = self.chats.keys().filter(|chat| chat.computer == *computer);
        for chat in chats.cloned().collect::<Vec<_>>() {
            self.left(&chat);
        }
        for keeping in self.keeping.values_mut() {
            let places = &mut keeping.entry.places;
            places.retain(|place| place.computer != computer.as_str());
        }
        for (name, note) in self.folder.unpaired(computer) {
            self.turn.order(Order::Note(name, note));
        }
        self.unpaired_pages(computer);
        self.unpaired_webs(computer);
        let stored = self.run_fully.unpaired(computer);
        self.turn.orders.extend(stored.map(Order::RunFully));
    }

    fn signed_out(&mut self) {
        self.forget(|_| true);
        for view in self.webs.keys().copied().collect::<Vec<_>>() {
            self.close_web(view);
        }
        self.computers.clear();
        self.gives_small_pieces.clear();
        self.chats.clear();
        self.loads.clear();
        self.questions.clear();
        self.own.clear();
        self.keeping.clear();
        self.folder.clear();
        self.turn.order(Order::DeleteEverything);
        let stored = self.run_fully.clear();
        self.turn.orders.extend(stored.map(Order::RunFully));
    }

    /// Looks at everything and does what is due. A second look at the same moment finds nothing.
    fn settle(&mut self) {
        let turn = &mut self.turn;
        let lost: Vec<_> = (self.out)
            .extract_if(.., |_, out| turn.is_overdue(out.until))
            .collect();
        for (ask, out) in lost {
            self.ended(ask, out, None, false);
        }
        self.drive_loads();
        self.drive_webs();
        // Room is made before the first byte of something new is written.
        self.tidy();
        self.write_loads();
        self.drive_loads();
        self.drive_webs();
        self.ask_for_links();
        self.ask_for_small();
        self.tell();
    }

    fn tell(&mut self) {
        for (chat, open) in &mut self.chats {
            let rows = open.changed_rows();
            if !rows.is_empty() {
                self.turn.order(Order::Rows(chat.clone(), rows));
            }
        }
        for id in self.loads.keys().copied().collect::<Vec<_>>() {
            let LoadId::Page(view) = id else { continue };
            let load = &self.loads[&id];
            let page = self.page_of(view, load);
            if load.is_news(&page) {
                self.turn.order(Order::Page(view, page.clone()));
                if let Some(load) = self.loads.get_mut(&id) {
                    load.told = Some(page);
                }
            }
        }
    }
}
