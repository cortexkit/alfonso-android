//! A small world around the crate: computers with files, artifacts and pictures, a network, a storage, and a person who
//! opens and closes. After every event it looks whether the promises hold.
//!
//! The computers answer as the recorded samples of their services do. Nothing here asks the crate what is right: a shown document is
//! compared byte for byte with everything that its computer ever had there.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use phone_documents::*;
use phone_merge::{ComputerKey, Millis, Now};
use serde_json::{Value, json};

use crate::support::{MIB, REAL, sha};

/// A document, with what the world wants to know of it again and again.
pub struct Doc {
    bytes: Vec<u8>,
    pub sum: String,
    pub is_package: bool,
}

impl From<Vec<u8>> for Doc {
    fn from(bytes: Vec<u8>) -> Self {
        Self {
            sum: sha(&bytes),
            is_package: memchr::memmem::find(&bytes, b"AndroidManifest.xml").is_some(),
            bytes,
        }
    }
}

impl std::ops::Deref for Doc {
    type Target = Vec<u8>;

    fn deref(&self) -> &Vec<u8> {
        &self.bytes
    }
}

/// A file on a computer.
#[derive(Default)]
pub struct Versions {
    /// `None` while it's missing.
    pub now: Option<Arc<Doc>>,
    /// Everything that was ever there.
    pub ever: Vec<Arc<Doc>>,
    /// The computer doesn't give it out, and says so.
    pub is_secret: bool,
}

pub struct Artifact {
    pub title: String,
    pub bytes: Arc<Doc>,
    pub is_sealed: bool,
    /// It's only a link, to this address.
    pub leads: Option<String>,
    pub mime: String,
}

#[derive(Default)]
pub struct Computer {
    pub is_up: bool,
    pub files: BTreeMap<String, Versions>,
    pub artifacts: BTreeMap<String, Artifact>,
    /// What is in its chats by a checksum.
    pub media: BTreeMap<String, Arc<Doc>>,
    /// It makes pictures smaller that a Fonso has sent. Not every computer does.
    pub makes_sent_smaller: bool,
    /// It gives files only in pieces of 32 KB, and doesn't know the call for large ones.
    pub is_older: bool,
    /// Files get another version each time a piece of them is read.
    pub changes_while_read: bool,
    /// The pages of the web that it can seal, by what is asked for: a path, or an artifact.
    pub sites: BTreeMap<String, Site>,
    /// Artifacts of which other bytes come than the computer has announced.
    pub damaged: BTreeSet<String>,
}

/// A page of the web and what lies beside it. The page itself is the document of the same name.
#[derive(Clone)]
pub struct Site {
    /// The path of the page in its manifest.
    pub entry: String,
    pub beside: Vec<(String, Arc<Doc>)>,
    pub network: &'static str,
    pub omitted: Vec<(&'static str, &'static str)>,
    /// The computer refuses it with this code.
    pub refusal: Option<&'static str>,
    /// What is wrong with the manifest.
    pub fault: Option<Fault>,
}

/// How a manifest breaks a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    TooLarge,
    BadPath,
    NotListed,
    TooManyFiles,
}

/// A bundle that a computer has given out.
pub struct Served {
    /// What was asked for.
    pub params: Value,
    pub manifest: String,
    pub is_good: bool,
    /// The path, the type, the content and the artifact of each file. The types have the number of
    /// the bundle in them, so each file says which bundle it belongs to.
    pub files: Vec<(String, String, Arc<Doc>, String)>,
}

/// A page of the web and what is beside it.
pub fn site(beside: &[(&str, &str)]) -> Site {
    let doc = |text: &str| Arc::new(Doc::from(text.as_bytes().to_vec()));
    Site {
        entry: "index.html".into(),
        beside: (beside.iter())
            .map(|(path, text)| ((*path).to_owned(), doc(text)))
            .collect(),
        network: "yes",
        omitted: Vec::new(),
        refusal: None,
        fault: None,
    }
}

/// What becomes of the next call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Good,
    Lost,
    Nonsense,
    /// The service is just starting.
    NotNow,
}

#[derive(Clone, Debug)]
pub struct Asked {
    pub ask: AskId,
    pub computer: ComputerKey,
    pub call: Call,
    pub until: Millis,
    pub rank: Rank,
}

/// What was done since the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub statuses: usize,
    pub stats: usize,
    pub pieces: usize,
    pub small: usize,
    pub links: usize,
    pub writes: usize,
    pub written: usize,
    pub notes: usize,
    pub pages: usize,
    pub rows: usize,
    /// Bundles that were asked for.
    pub bundles: usize,
    /// The most bytes that ever waited in memory after an event.
    pub held: u64,
}

pub struct World {
    pub documents: Documents,
    pub now: Millis,
    pub computers: BTreeMap<ComputerKey, Computer>,
    pub paired: BTreeSet<ComputerKey>,

    pub asked: Vec<Asked>,
    /// Finished writes that the crate hasn't heard of yet.
    pub written: Vec<(WriteId, bool)>,
    /// Files that were read as a whole.
    pub looked: Vec<(WriteId, Option<Seen>)>,
    /// Files that were read for the crate.
    pub read: Vec<(WriteId, Option<Contents>)>,
    /// Files that have got their name, by the one that they had before.
    renamed: BTreeMap<String, String>,
    /// Files that didn't get their length, so nothing can be written to them.
    too_short: BTreeSet<String>,
    /// Files that have had their length from the start.
    lengthened: BTreeSet<String>,
    pub disk: BTreeMap<String, Vec<u8>>,
    pub notes: BTreeMap<String, Note>,
    pub is_full: bool,
    /// Files that Android has deleted and that nobody has missed yet.
    pub lost: BTreeSet<String>,

    next_view: u64,
    pub views: BTreeMap<ViewId, Opening>,
    pub pages: HashMap<ViewId, Page>,
    pub chats: BTreeMap<Chat, Vec<Row>>,
    pub work: Work,

    /// The views whose page of the web somebody has asked for.
    pub webs: BTreeSet<ViewId>,
    /// Every bundle that was ever given out.
    pub served: Vec<Served>,
    /// The files that pages wait for, and since when.
    pub waits: BTreeMap<(ViewId, u64), Millis>,
    /// How the waits have ended.
    pub got: Vec<(ViewId, u64, Option<Stored>)>,
    pub run_fully: Confirmed,
}

pub fn computer(number: usize) -> ComputerKey {
    format!("key-of-{number}").into()
}

pub fn chat(number: usize) -> Chat {
    Chat {
        computer: computer(number),
        harness: "opencode2".into(),
        session: format!("ses_{number}").into(),
    }
}

pub fn row(id: &str, text: &str, pictures: Vec<Picture>) -> Row {
    Row {
        id: id.into(),
        on_screen: true,
        links: links(text).into(),
        pictures: pictures.into(),
    }
}

pub fn photo(sha256: &str) -> Picture {
    Picture {
        key: PictureKey::Checksum(sha256.into()),
        size: Some((1280, 720)),
        bytes: None,
        is_video: false,
    }
}

pub fn sent(artifact: &str, bytes: Option<u64>) -> Picture {
    Picture {
        key: PictureKey::Sent {
            artifact: artifact.into(),
            message: "msg_1".into(),
        },
        size: Some((1280, 720)),
        bytes,
        is_video: false,
    }
}

impl World {
    /// So many paired computers, all of them answering.
    pub fn new(computers: usize) -> Self {
        let mut world = Self::silent(computers);
        for number in 0..computers {
            world.up(number);
        }
        world
    }

    pub fn silent(computers: usize) -> Self {
        let paired: BTreeSet<_> = (0..computers).map(computer).collect();
        let found = Found {
            paired: paired.iter().cloned().collect(),
            ..Found::default()
        };
        let (documents, orders) = Documents::start(found, at(0));
        assert_eq!(orders, []);
        Self {
            documents,
            now: 0,
            computers: (paired.iter().cloned())
                .map(|key| (key, Computer::default()))
                .collect(),
            paired,
            asked: Vec::new(),
            written: Vec::new(),
            looked: Vec::new(),
            renamed: BTreeMap::new(),
            too_short: BTreeSet::new(),
            lengthened: BTreeSet::new(),
            disk: BTreeMap::new(),
            notes: BTreeMap::new(),
            is_full: false,
            lost: BTreeSet::new(),
            next_view: 0,
            views: BTreeMap::new(),
            pages: HashMap::new(),
            chats: BTreeMap::new(),
            work: Work::default(),
            read: Vec::new(),
            webs: BTreeSet::new(),
            served: Vec::new(),
            waits: BTreeMap::new(),
            got: Vec::new(),
            run_fully: Confirmed::default(),
        }
    }

    // What the computers have

    pub fn has(&mut self, number: usize, path: &str, bytes: impl Into<Vec<u8>>) {
        let bytes = Arc::new(Doc::from(bytes.into()));
        let computer = self.computers.get_mut(&computer(number)).expect("there");
        let file = computer.files.entry(path.to_owned()).or_default();
        file.now = Some(Arc::clone(&bytes));
        file.ever.push(bytes);
    }

    pub fn has_artifact(
        &mut self,
        number: usize,
        id: &str,
        title: &str,
        bytes: impl Into<Vec<u8>>,
    ) {
        let artifact = Artifact {
            title: title.to_owned(),
            bytes: Arc::new(Doc::from(bytes.into())),
            is_sealed: true,
            leads: None,
            mime: "application/octet-stream".to_owned(),
        };
        let computer = self.computers.get_mut(&computer(number)).expect("there");
        computer.artifacts.insert(id.to_owned(), artifact);
    }

    pub fn has_media(&mut self, number: usize, bytes: impl Into<Vec<u8>>) -> String {
        let bytes = Arc::new(Doc::from(bytes.into()));
        let sum = bytes.sum.clone();
        let computer = self.computers.get_mut(&computer(number)).expect("there");
        computer.media.insert(sum.clone(), bytes);
        sum
    }

    // What happens

    pub fn event(&mut self, event: Event) {
        let orders = self.documents.handle(event, at(self.now));
        self.does(orders);
        self.check();
    }

    pub fn up(&mut self, number: usize) {
        self.set_up(number, true);
        self.event(Event::Answers(computer(number)));
    }

    pub fn down(&mut self, number: usize) {
        self.set_up(number, false);
        self.event(Event::Silent(computer(number)));
    }

    fn set_up(&mut self, number: usize, is_up: bool) {
        let key = computer(number);
        self.asked.retain(|asked| asked.computer != key);
        self.computers.get_mut(&key).expect("there").is_up = is_up;
    }

    pub fn wait(&mut self, time: Millis) {
        let end = self.now + time;
        while let Some(at) = self.documents.wake_at().filter(|at| *at <= end) {
            assert!(at >= self.now, "it wants to be woken in the past");
            self.now = at;
            self.event(Event::Tick);
            assert!(
                self.documents.wake_at() != Some(self.now),
                "it wants to be woken again at once"
            );
        }
        self.now = end;
    }

    /// The same with questions that come up meanwhile and get no answer.
    pub fn wait_with_answers(&mut self, time: Millis) {
        let end = self.now + time;
        loop {
            let wake = self.documents.wake_at();
            let late = self.asked.iter().map(|asked| asked.until).min();
            let next = [wake, late]
                .into_iter()
                .flatten()
                .min()
                .filter(|at| *at <= end);
            let Some(at) = next else { break };
            self.now = self.now.max(at);
            match self.asked.iter().position(|asked| asked.until <= self.now) {
                Some(at) => self.answer(at, Fate::Lost),
                None => self.event(Event::Tick),
            }
        }
        self.now = end;
    }

    pub fn open(&mut self, source: Source) -> ViewId {
        self.open_at(source, None)
    }

    pub fn open_at(&mut self, source: Source, line: Option<u64>) -> ViewId {
        let within = match &source {
            Source::File { computer: at, .. } => {
                let number = (0..self.computers.len()).find(|number| computer(*number) == *at);
                Within::Chat(chat(number.expect("there")))
            }
            _ => Within::Elsewhere,
        };
        self.open_as(Opening {
            source,
            name: None,
            mime: None,
            line,
            within,
            artifact_is_page: None,
        })
    }

    pub fn open_as(&mut self, opening: Opening) -> ViewId {
        self.open_as_said(opening, None)
    }

    pub fn open_as_said(&mut self, opening: Opening, words: Option<&str>) -> ViewId {
        self.next_view += 1;
        let view = ViewId(self.next_view);
        self.views.insert(view, opening.clone());
        let event = match words {
            Some(words) => Event::OpenLink(view, opening, words.into()),
            None => Event::Open(view, opening),
        };
        self.event(event);
        view
    }

    pub fn open_file(&mut self, number: usize, path: &str) -> ViewId {
        self.open(Source::File {
            computer: computer(number),
            path: path.into(),
        })
    }

    pub fn open_artifact(&mut self, number: usize, id: &str) -> ViewId {
        self.open(Source::Artifact {
            computer: computer(number),
            id: id.into(),
        })
    }

    pub fn close(&mut self, view: ViewId) {
        self.views.remove(&view);
        self.pages.remove(&view);
        self.webs.remove(&view);
        self.event(Event::Close(view));
    }

    /// The person wants to see the page of the web, or tries again.
    pub fn show(&mut self, view: ViewId) {
        self.webs.insert(view);
        self.event(Event::Page(view));
    }

    pub fn needs(&mut self, view: ViewId, file: u64) {
        self.waits.entry((view, file)).or_insert(self.now);
        self.event(Event::NeedsFile(view, file));
    }

    pub fn rows(&mut self, number: usize, rows: Vec<Row>) {
        self.chats.insert(chat(number), rows.clone());
        self.event(Event::Rows(chat(number), rows));
    }

    pub fn leave(&mut self, number: usize) {
        self.chats.remove(&chat(number));
        self.event(Event::Left(chat(number)));
    }

    /// The question at this place in the list gets its answer.
    pub fn answer(&mut self, at: usize, fate: Fate) {
        let asked = self.asked.remove(at);
        let answer = match fate {
            Fate::Good => Some(self.serve(&asked)),
            Fate::Lost => None,
            Fate::Nonsense => Some(Answer::Body(b"{\"result\":[1,2]}".to_vec())),
            Fate::NotNow => Some(Answer::Refused("provider_unavailable".into())),
        };
        self.event(Event::Answered(asked.ask, answer));
    }

    /// Everything that is on its way ends well, and everything that follows from it.
    pub fn all_ends(&mut self) {
        while self.one_ends() {}
    }

    pub fn one_ends(&mut self) -> bool {
        if !self.written.is_empty() {
            let (write, is_there) = self.written.remove(0);
            self.event(Event::Stored(write, is_there));
        } else if !self.looked.is_empty() {
            let (look, seen) = self.looked.remove(0);
            self.event(Event::Looked(look, seen));
        } else if !self.read.is_empty() {
            let (read, contents) = self.read.remove(0);
            self.event(Event::Read(read, contents));
        } else if !self.asked.is_empty() {
            self.answer(0, Fate::Good);
        } else {
            return false;
        }
        true
    }

    /// The app ends and starts again. What was half written stays half written.
    pub fn start_anew(&mut self) {
        let files = self.disk.iter().map(|(name, bytes)| FoundFile {
            name: name.clone(),
            bytes: bytes.len() as u64,
        });
        let found = Found {
            files: files.collect(),
            notes: self
                .notes
                .iter()
                .map(|(name, note)| (name.clone(), note.clone()))
                .collect(),
            paired: self.paired.iter().cloned().collect(),
            run_fully: self.run_fully.clone(),
        };
        self.read.clear();
        self.webs.clear();
        self.waits.clear();
        self.got.clear();
        self.asked.clear();
        self.written.clear();
        self.looked.clear();
        self.renamed.clear();
        self.lengthened.clear();
        self.too_short.clear();
        self.views.clear();
        self.pages.clear();
        self.chats.clear();
        self.lost.clear();
        let (documents, orders) = Documents::start(found, at(self.now));
        self.documents = documents;
        self.does(orders);
        assert!(self.disk.keys().all(|name| self.notes.contains_key(name)));
        for key in self.paired.clone() {
            if self.computers[&key].is_up {
                self.event(Event::Answers(key));
            }
        }
    }

    // What the crate orders

    fn does(&mut self, orders: Vec<Order>) {
        for order in orders {
            match order {
                Order::Ask {
                    ask,
                    computer,
                    call,
                    time,
                    rank,
                } => {
                    assert!(
                        self.computers[&computer].is_up,
                        "a silent computer is asked"
                    );
                    match call.operation {
                        "operator.file_status" => self.work.statuses += 1,
                        "artifact.stat" => self.work.stats += 1,
                        "artifact.get" => self.work.links += 1,
                        "page.bundle" => self.work.bundles += 1,
                        "session.media" if call.params.contains("thumb") => self.work.small += 1,
                        _ => self.work.pieces += 1,
                    }
                    self.asked.push(Asked {
                        ask,
                        computer,
                        call,
                        until: self.now + time,
                        rank,
                    });
                }
                Order::Forget(ask) => {
                    let before = self.asked.len();
                    self.asked.retain(|asked| asked.ask != ask);
                    assert!(self.asked.len() < before, "nobody has asked that");
                }
                Order::Write(write) => self.write(write),
                Order::Lengthen(file, length) => {
                    let file = file.to_string();
                    if !self.is_full {
                        self.disk
                            .entry(file.clone())
                            .or_default()
                            .resize(length as usize, 0xEE);
                        self.lengthened.insert(file);
                    } else {
                        self.too_short.insert(file);
                    }
                }
                Order::Look(look, file) => {
                    let seen = self
                        .disk
                        .get(&*file)
                        .map(|bytes| Seen::read(&mut &bytes[..]).expect("it can be read"));
                    self.looked.push((look, seen));
                }
                Order::Keep {
                    number,
                    file,
                    name,
                    note,
                } => {
                    let bytes = self.disk.get(&*file).filter(|_| !self.is_full).cloned();
                    let is_there = bytes.is_some();
                    if let Some(bytes) = bytes {
                        assert_eq!(*name, *sha(&bytes));
                        self.renamed.insert(file.to_string(), name.to_string());
                        self.disk.remove(&*file);
                        self.disk.insert(name.to_string(), bytes);
                        self.notes.insert(name.to_string(), note);
                        self.lost.remove(&*name);
                    }
                    self.written.push((number, is_there));
                }
                Order::Read(number, stored) => {
                    let Stored::Folder(name) = stored else {
                        panic!("it's in the folder")
                    };
                    let bytes = self.disk.get(&*name).cloned();
                    self.read.push((number, bytes.map(Contents)));
                }
                Order::File { view, file, stored } => {
                    let since = self.waits.remove(&(view, file));
                    assert!(since.is_some(), "nobody waits for it");
                    if let Some(stored) = &stored {
                        self.is_the_right_file(view, file, stored);
                    }
                    self.got.push((view, file, stored));
                }
                Order::RunFully(confirmed) => self.run_fully = confirmed,
                Order::Note(name, note) => {
                    self.work.notes += 1;
                    if self.disk.contains_key(&*name) || self.lost.contains(&*name) {
                        self.notes.insert(name.to_string(), note);
                    } else {
                        panic!("a note without a file: {name}");
                    }
                }
                Order::Delete(names) => {
                    for name in names {
                        self.disk.remove(&*name);
                        self.notes.remove(&*name);
                        self.lost.remove(&*name);
                    }
                }
                Order::DeleteEverything => {
                    self.disk.clear();
                    self.notes.clear();
                    self.lost.clear();
                }
                Order::Rows(chat, rows) => {
                    assert!(!rows.is_empty() && self.chats.contains_key(&chat));
                    self.work.rows += rows.len();
                }
                Order::Page(view, page) => {
                    assert!(self.views.contains_key(&view), "a page that isn't open");
                    assert_ne!(self.pages.get(&view), Some(&page), "nothing new");
                    self.work.pages += 1;
                    self.pages.insert(view, page);
                }
            }
        }
        self.work.held = self.work.held.max(self.documents.held());
    }

    fn write(&mut self, write: Write) {
        self.work.writes += 1;
        self.work.written += write.bytes.len();
        let name = write.file.to_string();
        assert!(name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.'));
        let has_its_length = self.lengthened.contains(&name);
        let file = self.disk.entry(name.clone()).or_default();
        if write.at == 0 && !has_its_length {
            file.clear();
        }
        let at = write.at as usize;
        let end = at + write.bytes.len();
        let fits = if has_its_length {
            end <= file.len()
        } else {
            file.len() == at
        };
        let is_there = !self.is_full && fits && !self.too_short.contains(&name);
        if is_there {
            if has_its_length {
                file[at..end].copy_from_slice(&write.bytes);
            } else {
                file.extend(write.bytes);
            }
            if let Some((name_now, note)) = write.keep {
                let bytes = self.disk.remove(&name).expect("just written");
                assert!(name_now.ends_with("-small") || *name_now == *sha(&bytes));
                self.disk.insert(name_now.to_string(), bytes);
                self.notes.insert(name_now.to_string(), note);
                self.lost.remove(&*name_now);
            }
        }
        self.written.push((write.number, is_there));
    }

    // What the computers answer

    fn serve(&mut self, asked: &Asked) -> Answer {
        let params: Value = serde_json::from_str(&asked.call.params).expect("an object");
        let computer = self.computers.get_mut(&asked.computer).expect("there");
        let result = match (asked.call.service, asked.call.operation) {
            ("prefrontal", "operator.file_status") => computer.file_status(&params),
            ("prefrontal", "operator.file_read") => computer.file_read(&params),
            ("prefrontal", "operator.file_read_range") => match computer.file_read_range(&params) {
                Ok(bytes) => return Answer::Body(bytes),
                Err(code) => Err(code),
            },
            ("prefrontal", "artifact.stat") => computer.stat(&params),
            ("prefrontal", "artifact.get") => computer.get(&params),
            ("prefrontal", "page.bundle") => {
                let number = self.served.len();
                computer
                    .seal(&params, number, REAL + self.now)
                    .map(|(reply, served)| {
                        self.served.extend(served);
                        reply
                    })
            }
            ("prefrontal", "artifact.read_range") => match computer.read_range(&params) {
                Ok(bytes) => return Answer::Body(bytes),
                Err(code) => Err(code),
            },
            ("occipital", "session.media") => computer.session_media(&params),
            (service, operation) => panic!("{service} has no {operation}"),
        };
        match result {
            Ok(result) => Answer::Body(json!({ "result": result }).to_string().into_bytes()),
            Err(code) => Answer::Refused(code.to_owned()),
        }
    }

    // The promises

    pub fn check(&self) {
        self.nothing_is_loaded_for_nobody();
        self.what_is_shown_was_there();
        self.the_folder_is_small_enough();
        self.places_are_right();
        self.pages_are_right();
        self.waits_are_right();
    }

    /// What a computer is asked for the page of this view.
    fn params_of_the_page(&self, view: ViewId) -> Option<Value> {
        let opening = self.views.get(&view)?;
        Some(match (&opening.source, &opening.within) {
            (Source::File { path, .. }, Within::Chat(chat)) => {
                json!({ "harness": *chat.harness, "session": *chat.session, "path": **path })
            }
            (Source::Artifact { id, .. }, Within::Question(ask)) => {
                json!({ "ask": **ask, "artifact": **id })
            }
            (
                Source::Attachment {
                    question, index, ..
                },
                _,
            ) => {
                json!({ "ask": **question, "artifact": index.to_string() })
            }
            (Source::Artifact { id, .. }, _) => json!({ "artifact": **id }),
            _ => return None,
        })
    }

    /// The bundle that this view shows, found by the types of its files, which no other bundle has.
    pub fn bundle_of(&self, view: ViewId) -> Option<(&Served, WebPage)> {
        let WebState::There(page) = self.documents.page(view)?.web?.state else {
            return None;
        };
        let files = page.files.all();
        let is_it = |served: &&Served| {
            let listed = served.files.iter();
            served.files.len() == files.len()
                && listed.zip(files).all(|((path, mime, doc, _), file)| {
                    *path == *file.path && *mime == *file.mime && doc.len() as u64 == file.size
                })
        };
        let served = self.served.iter().find(is_it);
        Some((served.expect("nobody has sealed such a page"), page))
    }

    fn pages_are_right(&self) {
        for view in &self.webs {
            let Some((served, page)) = self.bundle_of(*view) else {
                continue;
            };
            assert!(served.is_good, "a broken manifest is shown");
            assert_eq!(
                Some(&served.params),
                self.params_of_the_page(*view).as_ref()
            );
            let files = page.files.all();
            assert!(files.iter().any(|file| file.number == page.entry));
            for file in files {
                let found = self.documents.file_of(*view, &format!("/{}", file.path));
                assert_eq!(found, Some(file.number));
            }
            assert_eq!(self.documents.file_of(*view, "/../index.html"), None);
            assert_eq!(self.documents.file_of(*view, "/nobody.js"), None);
        }
        for view in self.views.keys().filter(|view| !self.webs.contains(view)) {
            let web = self.documents.page(*view).expect("it's open").web;
            assert!(web.is_none_or(|web| web.state == WebState::NotAsked));
        }
    }

    fn waits_are_right(&self) {
        for ((view, _), since) in &self.waits {
            assert!(self.webs.contains(view), "a closed page still waits");
            assert!(
                self.now - since <= 30_000
                    || self.documents.wake_at().is_some_and(|at| at <= self.now)
            );
        }
    }

    /// A page gets this file. It has to be the one that its manifest names, byte for byte.
    fn is_the_right_file(&self, view: ViewId, number: u64, stored: &Stored) {
        let (served, page) = self.bundle_of(view).expect("it's there");
        let mut files = page.files.all().iter();
        let at = files.position(|file| file.number == number);
        let (path, _, doc, _) = &served.files[at.expect("it's one of its files")];
        let Stored::Folder(name) = stored else {
            panic!("it's in the folder")
        };
        if !self.lost.contains(&**name) {
            assert!(self.disk[&**name] == ***doc, "{path} has other bytes");
        }
    }

    fn nothing_is_loaded_for_nobody(&self) {
        let known: BTreeSet<_> = self.documents.asking().into_iter().collect();
        let mine: BTreeSet<_> = self.asked.iter().map(|asked| asked.ask).collect();
        assert_eq!(known, mine);
        let mut files: BTreeMap<_, usize> = BTreeMap::new();
        let mut small: BTreeMap<_, usize> = BTreeMap::new();
        let mut parts: BTreeMap<_, Vec<u64>> = BTreeMap::new();
        let asked_for: Vec<_> = (self.webs.iter())
            .filter_map(|view| self.params_of_the_page(*view))
            .collect();
        let is_of_a_page = |id: &Value| {
            let mut served = self.served.iter();
            served.any(|served| {
                let mut files = served.files.iter();
                asked_for.contains(&served.params)
                    && (served.manifest == *id || files.any(|(.., artifact)| artifact == id))
            })
        };
        for asked in &self.asked {
            let params: Value = serde_json::from_str(&asked.call.params).expect("an object");
            let has_chat = self
                .chats
                .keys()
                .any(|chat| chat.computer == asked.computer);
            let is_open = |is_it: &dyn Fn(&Source) -> bool| {
                self.views.values().filter(|one| is_it(&one.source)).count()
            };
            match asked.call.operation {
                "operator.file_status" => assert!(has_chat),
                "operator.file_read" | "operator.file_read_range" => {
                    let views = is_open(
                        &|source| matches!(source, Source::File { path, .. } if **path == params["path"]),
                    );
                    assert!(views > 0, "a file is loaded for nobody");
                    if params["maxBytes"] != 0 {
                        let out = files.entry(params["path"].to_string()).or_default();
                        // One large piece is as much as three small ones may be at once.
                        *out += if params.get("length").is_some() { 3 } else { 1 };
                        assert!(*out <= 3 * views, "too many pieces at once");
                    }
                }
                "page.bundle" => assert!(asked_for.contains(&params), "nobody wants the page"),
                "artifact.read_range" | "artifact.stat" if is_of_a_page(&params["artifactId"]) => {
                    let bytes = params["length"].as_u64().unwrap_or(0);
                    parts.entry(&asked.computer).or_default().push(bytes);
                }
                "session.media" if params["size"] == "full" => {
                    let views = is_open(
                        &|source| matches!(source, Source::Media { sha256, .. } if **sha256 == params["sha256"]),
                    );
                    assert!(views > 0, "a picture is loaded for nobody");
                }
                "session.media" => {
                    assert!(has_chat);
                    let out = small.entry(&asked.computer).or_default();
                    *out += 1;
                    assert!(*out <= 2, "too many small pictures at once");
                }
                _ => {
                    let views = is_open(&|source| match source {
                        Source::Artifact { id, .. } => {
                            **id == params["artifactId"] || **id == params["artifact_id"]
                        }
                        Source::Attachment { question, .. } => **question == params["requestID"],
                        _ => false,
                    });
                    assert!(
                        views > 0 || !self.chats.is_empty(),
                        "an artifact is loaded for nobody"
                    );
                }
            }
        }
        for lengths in parts.values() {
            assert!(lengths.len() <= 4, "too many files of pages at once");
            assert!(
                lengths.iter().sum::<u64>() <= MIB as u64,
                "they fill the line"
            );
        }
        if self.views.is_empty() && self.chats.is_empty() {
            assert!(self.asked.is_empty());
        }
    }

    /// All bytes that this source ever had.
    fn ever(&self, source: &Source) -> Vec<Arc<Doc>> {
        match source {
            Source::File { computer, path } => {
                let files = &self.computers[computer].files;
                files
                    .get(&**path)
                    .map(|file| file.ever.clone())
                    .unwrap_or_default()
            }
            Source::Artifact { id, .. } => (self.computers.values())
                .filter_map(|one| one.artifacts.get(&**id))
                .map(|artifact| Arc::clone(&artifact.bytes))
                .collect(),
            Source::Attachment { .. } => Vec::new(),
            // The checksum is the document, whichever computer had it.
            Source::Media { sha256, .. } => (self.computers.values())
                .filter_map(|one| one.media.get(&**sha256))
                .cloned()
                .collect(),
        }
    }

    fn what_is_shown_was_there(&self) {
        for (view, opening) in &self.views {
            let page = self.documents.page(*view).expect("it's open");
            let ever = self.ever(&opening.source);
            match &page.state {
                State::Ready {
                    file,
                    kind,
                    growing,
                    ..
                } => {
                    let Stored::Folder(name) = file else { continue };
                    if self.lost.contains(&**name) {
                        continue;
                    }
                    let shown = self
                        .disk
                        .get(&**name)
                        .unwrap_or_else(|| panic!("{name} is gone: {page:?} {opening:?}"));
                    assert_eq!(page.loaded, shown.len() as u64);
                    let other = self.documents.hand_over(*view).expect("it's ready");
                    // The name is the checksum, and `write` has looked whether that's true.
                    let had = ever.iter().find(|one| {
                        if *growing {
                            one.starts_with(shown)
                        } else {
                            one.sum == **name
                        }
                    });
                    let had = had.unwrap_or_else(|| {
                        panic!("{:?} never had these {} bytes", opening.source, shown.len())
                    });
                    if had.is_package && had.len() == shown.len() {
                        assert_eq!(*kind, Kind::AppPackage);
                        assert!(!other.may_be_opened, "a package is offered to be opened");
                    }
                    assert!(!other.name.contains(['/', '\\', '\n']));
                    assert_ne!(other.mime, "application/vnd.android.package-archive");
                }
                State::Playing { file, there, .. } => {
                    assert!(self.documents.hand_over(*view).is_none());
                    let Stored::Folder(name) = file else {
                        panic!("it's in the folder")
                    };
                    // What the player may read is what the computer has, at its place.
                    // A player that has it open doesn't notice its new name.
                    let name = self.renamed.get(&**name).map_or(&**name, |name| name);
                    let Some(shown) = self.disk.get(name) else {
                        // On a full storage it was never made, and the first write says so.
                        assert!(there.is_empty() || self.lost.contains(name));
                        continue;
                    };
                    let had = ever.iter().find(|one| Some(one.len() as u64) == page.size);
                    let had = had.expect("a video of this length");
                    for part in there {
                        let part = part.start as usize..part.end as usize;
                        assert!(shown[part.clone()] == had[part], "other bytes are played");
                    }
                }
                State::Large { may_be_opened, .. } => {
                    assert!(self.documents.hand_over(*view).is_none());
                    let all_are = !ever.is_empty() && ever.iter().all(|one| one.is_package);
                    assert!(
                        !all_are || !may_be_opened,
                        "a package is offered to be opened"
                    );
                }
                _ => assert!(self.documents.hand_over(*view).is_none()),
            }
            if let Some(size) = page.size {
                assert!(page.loaded <= size);
            }
        }
    }

    fn the_folder_is_small_enough(&self) {
        let all: usize = self.disk.values().map(Vec::len).sum();
        if all <= 50 * MIB {
            return;
        }
        // Only what somebody looks at just now may stand above the limit, and what is coming for them.
        let held: usize = (self.views.keys())
            .filter_map(|view| match self.documents.page(*view)?.state {
                State::Ready {
                    file: Stored::Folder(name),
                    ..
                } => self.disk.get(&*name).map(Vec::len),
                State::Playing { .. } => self.documents.page(*view)?.size.map(|size| size as usize),
                _ => self
                    .pages
                    .get(view)
                    .map(|page| page.loaded as usize + 2 * MIB),
            })
            .sum();
        let bundles = self.webs.iter().map(|view| {
            let params = self.params_of_the_page(*view);
            let served = self
                .served
                .iter()
                .filter(|one| Some(&one.params) == params.as_ref());
            let bytes = |one: &Served| one.files.iter().map(|(_, _, doc, _)| doc.len()).sum();
            served.map(bytes).max().unwrap_or(0)
        });
        let held = held + bundles.sum::<usize>();
        assert!(
            all <= held.max(50 * MIB),
            "{all} bytes in the folder, {held} of them in use"
        );
    }

    fn places_are_right(&self) {
        for (chat, rows) in &self.chats {
            let computer = &self.computers[&chat.computer];
            for row in rows {
                for link in row.links.iter() {
                    let opens = self.documents.opens(chat, &link.target);
                    if let (Target::File { path, .. }, Opens::Document { .. }) =
                        (&link.target, &opens)
                    {
                        let file = computer.files.get(&**path);
                        assert!(file.is_some_and(|file| !file.ever.is_empty() && !file.is_secret));
                    }
                }
                for picture in row.pictures.iter() {
                    let small = self.documents.small(chat, &row.id, picture);
                    if let Shows::Picture(Stored::Folder(name)) = small.shows {
                        assert!(self.lost.contains(&*name) || self.disk.contains_key(&*name));
                    }
                }
            }
        }
    }

    // For the tests

    pub fn page(&self, view: ViewId) -> Page {
        let page = self.documents.page(view).expect("it's open");
        let told = &self.pages[&view];
        assert_eq!(told.state, page.state, "the page wasn't told");
        page
    }

    /// The bytes that this page shows.
    pub fn shown(&self, view: ViewId) -> &[u8] {
        match self.page(view).state {
            State::Ready {
                file: Stored::Folder(name),
                ..
            } => &self.disk[&*name],
            other => panic!("it isn't ready: {other:?}"),
        }
    }

    pub fn trouble(&self, view: ViewId) -> Trouble {
        match self.page(view).state {
            State::Failed { trouble, .. } => trouble,
            other => panic!("it's all right: {other:?}"),
        }
    }

    pub fn web(&self, view: ViewId) -> WebState {
        self.page(view).web.expect("it's a page of the web").state
    }

    /// The page that can be drawn.
    pub fn drawn(&self, view: ViewId) -> WebPage {
        match self.web(view) {
            WebState::There(page) => page,
            other => panic!("it isn't there: {other:?}"),
        }
    }

    pub fn site(&mut self, number: usize, named: &str) -> &mut Site {
        let computer = self.computers.get_mut(&computer(number)).expect("there");
        computer
            .sites
            .entry(named.to_owned())
            .or_insert_with(|| site(&[]))
    }

    pub fn opens(&self, number: usize, address: &str) -> Opens {
        self.documents.opens(&chat(number), &Target::of(address))
    }

    pub fn is_chip(&self, number: usize, address: &str) -> bool {
        matches!(self.opens(number, address), Opens::Document { .. })
    }

    pub fn small(&self, number: usize, row: &str, picture: &Picture) -> Small {
        self.documents.small(&chat(number), &row.into(), picture)
    }

    pub fn params(&self, at: usize) -> Value {
        serde_json::from_str(&self.asked[at].call.params).expect("an object")
    }
}

pub fn at(steady: Millis) -> Now {
    Now {
        steady,
        real: REAL + steady,
    }
}

fn sealed(title: &str, mime: &str, bytes: Arc<Doc>) -> Artifact {
    Artifact {
        title: title.to_owned(),
        bytes,
        is_sealed: true,
        leads: None,
        mime: mime.to_owned(),
    }
}

type Said = Result<Value, &'static str>;

impl Computer {
    fn file_status(&self, params: &Value) -> Said {
        let paths = params["paths"].as_array().expect("a list");
        assert!((1..=32).contains(&paths.len()), "{} paths", paths.len());
        let one = |path: &Value| {
            let file = self.files.get(path.as_str().expect("a text"));
            match file {
                Some(file) if file.is_secret => {
                    json!({ "error": { "code": "path_denied", "message": "path is protected" } })
                }
                Some(Versions {
                    now: Some(bytes), ..
                }) => {
                    json!({ "status": "exists", "size": bytes.len(), "mtimeMs": 1 })
                }
                _ => json!({ "status": "missing" }),
            }
        };
        Ok(json!({ "entries": paths.iter().map(one).collect::<Vec<_>>() }))
    }

    fn file_read(&mut self, params: &Value) -> Said {
        let path = params["path"].as_str().expect("a text");
        let file = self.files.get_mut(path).ok_or("file_missing")?;
        if file.is_secret {
            return Err("path_denied");
        }
        let bytes = file.now.clone().ok_or("file_missing")?;
        let at = params["offset"].as_u64().unwrap_or(0) as usize;
        let length = params["maxBytes"].as_u64().unwrap_or(32_768).min(32_768) as usize;
        if self.changes_while_read && length > 0 {
            let mut other = bytes.to_vec();
            other.push(b'!');
            file.now = Some(Arc::new(Doc::from(other)));
            file.ever.extend(file.now.clone());
        }
        if bytes.len() > 64 * MIB {
            return Err("file_too_large");
        }
        let sum = &bytes.sum;
        if params["ifUnchangedSha256"] == **sum {
            return Ok(json!({ "unchanged": true, "size": bytes.len(), "sha256": sum }));
        }
        let piece = bytes.get(at..).ok_or("range_invalid")?;
        let piece = &piece[..piece.len().min(length)];
        Ok(json!({
            "bytesB64": STANDARD.encode(piece), "size": bytes.len(), "sha256": sum,
            "offset": at, "nextOffset": at + piece.len(), "eof": at + piece.len() == bytes.len(),
        }))
    }

    fn file_read_range(&mut self, params: &Value) -> Result<Vec<u8>, &'static str> {
        if self.is_older {
            return Err("unknown_method");
        }
        let path = params["path"].as_str().expect("a text");
        let file = self.files.get_mut(path).ok_or("file_missing")?;
        if file.is_secret {
            return Err("path_denied");
        }
        let bytes = file.now.clone().ok_or("file_missing")?;
        let at = params["offset"].as_u64().expect("a number") as usize;
        let length = params["length"].as_u64().expect("a number") as usize;
        assert!((1..=MIB).contains(&length), "{length} bytes in one piece");
        if params["sha256"] != *bytes.sum {
            return Err("file_changed");
        }
        if self.changes_while_read {
            let mut other = bytes.to_vec();
            other.push(b'!');
            file.now = Some(Arc::new(Doc::from(other)));
            file.ever.extend(file.now.clone());
        }
        let piece = bytes.get(at..).ok_or("range_invalid")?;
        Ok(piece[..piece.len().min(length)].to_vec())
    }

    fn artifact(&self, id: &Value) -> Result<&Artifact, &'static str> {
        self.artifacts
            .get(id.as_str().unwrap_or_default())
            .ok_or("artifact_unknown")
    }

    fn stat(&self, params: &Value) -> Said {
        let artifact = self.artifact(&params["artifactId"])?;
        if artifact.leads.is_some() {
            return Err("artifact_not_byte_backed");
        }
        let mut said = json!({
            "artifactId": params["artifactId"], "size": artifact.bytes.len(),
            "sealed": artifact.is_sealed, "title": artifact.title, "mime": artifact.mime,
        });
        if artifact.is_sealed {
            said["sha256"] = artifact.bytes.sum.clone().into();
        }
        Ok(said)
    }

    fn get(&self, params: &Value) -> Said {
        let artifact = self.artifact(&params["artifact_id"])?;
        Ok(match &artifact.leads {
            Some(address) => json!({ "kind": "link", "url": address }),
            None => json!({ "kind": "file" }),
        })
    }

    /// Seals a page. Everything about its files is in the ids, so an unchanged page has the same ones.
    fn seal(
        &mut self,
        params: &Value,
        number: usize,
        now: Millis,
    ) -> Result<(Value, Option<Served>), &'static str> {
        let named = params.get("path").or(params.get("artifact"));
        let named = named.and_then(Value::as_str).expect("a text").to_owned();
        let is_a_path = params.get("path").is_some();
        let gone = if is_a_path {
            "entry_unreadable"
        } else {
            "artifact_not_found"
        };
        let page = if is_a_path {
            self.files.get(&named).and_then(|file| file.now.clone())
        } else {
            self.artifacts
                .get(&named)
                .map(|artifact| Arc::clone(&artifact.bytes))
        };
        let page = page.ok_or(gone)?;
        let site = self.sites.get(&named).cloned().unwrap_or_else(|| site(&[]));
        if let Some(code) = site.refusal {
            return Err(code);
        }
        let mut files = vec![(site.entry.clone(), page)];
        files.extend(site.beside.iter().cloned());
        let content: Vec<_> = files.iter().map(|(path, doc)| (path, &doc.sum)).collect();
        let omitted: Vec<_> = (site.omitted.iter())
            .map(|(path, reason)| json!({ "path": path, "reason": reason }))
            .collect();
        let whole = json!([
            params,
            content,
            site.network,
            omitted,
            format!("{:?}", site.fault)
        ]);
        let key = sha(whole.to_string().as_bytes());
        let manifest = format!("art_{}", &key[..32]);
        let bytes: usize = files.iter().map(|(_, doc)| doc.len()).sum();
        let reply = |reused: bool| {
            json!({
                "bundle": manifest, "entry": site.entry, "files": files.len(), "bytes": bytes,
                "omitted": omitted, "reused": reused,
            })
        };
        if self.artifacts.contains_key(&manifest) {
            return Ok((reply(true), None));
        }
        let mut listed = serde_json::Map::new();
        let mut served = Vec::new();
        for (at, (path, doc)) in files.iter().enumerate() {
            // One digit longer than the id of the list, so the two never meet.
            let id = format!("art_{}{at:05x}", &key[..28]);
            let mime = format!("text/x; bundle={number}");
            listed.insert(
                path.clone(),
                json!({ "artifact": id, "sha256": doc.sum, "size": doc.len(), "mime": mime }),
            );
            served.push((path.clone(), mime.clone(), Arc::clone(doc), id.clone()));
            self.artifacts
                .insert(id, sealed(path, &mime, Arc::clone(doc)));
        }
        let mut sealed_as = site.entry.clone();
        let one = listed[&site.entry].clone();
        match site.fault {
            Some(Fault::BadPath) => drop(listed.insert("css/../../x.css".into(), one)),
            Some(Fault::NotListed) => sealed_as = "other.html".into(),
            Some(Fault::TooManyFiles) => {
                listed.extend((0..64).map(|n| (format!("more/{n}.js"), one.clone())));
            }
            Some(Fault::TooLarge) | None => {}
        }
        let mut text = json!({
            "version": 1, "entry": sealed_as, "files": listed, "omitted": omitted,
            "network": site.network, "agent": "agent_1",
            "session": { "harness": "opencode2", "session": "ses_1" }, "created_at_ms": now,
        })
        .to_string();
        if site.fault == Some(Fault::TooLarge) {
            text.push_str(&" ".repeat(MIB));
        }
        let mime = "application/vnd.alfonso.page-bundle+json";
        let doc = Arc::new(Doc::from(text.into_bytes()));
        self.artifacts
            .insert(manifest.clone(), sealed("index.html", mime, doc));
        let reply = reply(false);
        let served = Served {
            params: params.clone(),
            manifest,
            is_good: site.fault.is_none(),
            files: served,
        };
        Ok((reply, Some(served)))
    }

    fn read_range(&self, params: &Value) -> Result<Vec<u8>, &'static str> {
        let artifact = self.artifact(&params["artifactId"])?;
        let at = params["offset"].as_u64().expect("a number") as usize;
        let length = params["length"].as_u64().expect("a number") as usize;
        if length > MIB {
            return Err("range_too_large");
        }
        let piece = artifact.bytes.get(at..).ok_or("range_invalid")?;
        let mut piece = piece[..piece.len().min(length)].to_vec();
        if self
            .damaged
            .contains(params["artifactId"].as_str().unwrap_or_default())
            && let Some(byte) = piece.first_mut()
        {
            *byte ^= 1;
        }
        Ok(piece)
    }

    fn session_media(&self, params: &Value) -> Said {
        let by_checksum = params["sha256"].as_str();
        let bytes = match by_checksum {
            Some(sum) => self.media.get(sum).ok_or("unknown_media")?,
            None => {
                let artifact = self.artifact(&params["artifact"]);
                let artifact = artifact.map_err(|_| "unknown_media")?;
                if !self.makes_sent_smaller {
                    return Err("media_not_image");
                }
                &artifact.bytes
            }
        };
        if params["size"] == "full" {
            assert!(by_checksum.is_some());
            let at = params["offset"].as_u64().expect("a number") as usize;
            let length = params["length"].as_u64().expect("a number") as usize;
            assert!(length <= MIB);
            let is_png = bytes.starts_with(b"\x89PNG");
            let mime = if is_png {
                "image/png"
            } else {
                "application/octet-stream"
            };
            let piece = &bytes[at.min(bytes.len())..];
            let piece = &piece[..piece.len().min(length)];
            return Ok(json!({
                "mime": mime, "size": bytes.len(), "offset": at, "data": STANDARD.encode(piece),
            }));
        }
        if !bytes.starts_with(b"\x89PNG") {
            return Err("media_not_image");
        }
        let small = crate::support::png(1024, 576, 60_000);
        Ok(json!({
            "mime": "image/png", "width": 1024, "height": 576, "data": STANDARD.encode(small),
        }))
    }
}
