//! The way of one document from the tap to the screen. All sources share it; where they differ is [`Way`].

use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};
use phone_wire::{ManifestFile, PageTarget, paths};
use phone_words::{Misled, signs::plain};

use crate::events::{
    Answer, AskId, Call, HandOver, Opening, Order, Page, PictureKey, Rank, Seen, Source, State,
    Stored, Trouble, ViewId, Within, WriteId,
};
use crate::folder::{At, Entry, Place, What, small_name};
use crate::kind::{Facts, Kind, Looker, is_a_page, may_be_a_video, says_video};
use crate::limits::{
    CALL, FILE_PIECE, FILE_PIECES_AT_ONCE, FREE, LARGEST, LEAST_PIECE, NEXT_TRY, PATIENCE, PIECE,
    PIECE_CALL, PLAYED, READ_ANEW, STEP, VANISHED,
};
use crate::links::Hunt;
use crate::machine::{About, Documents};
use crate::pieces::{Pieces, smaller};
use crate::reply::{self, Named, Piece, Refusal, is_checksum};
use crate::stream::Stream;

/// How often an open file is looked at for a newer version. The question costs the computer nothing and brings no bytes.
const LOOK: Millis = 60_000;

/// Who a document is loaded for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum LoadId {
    /// A page that the person has opened.
    Page(ViewId),
    /// The place of a small picture that the computer can't make smaller.
    Small(u64),
    /// A page of the web: its manifest, or one of its files. When it may ask is decided there.
    Part(u64),
}

/// What a question for a document is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Stat,
    Link,
    First,
    Piece,
    /// A large piece of a file. It comes without anything around it, as those of an artifact do.
    Range,
    Newer,
}

#[derive(Debug)]
enum Stage {
    /// Nothing is done yet.
    Begin,
    /// The size and the checksum of an artifact are asked for.
    Stat(Option<AskId>),
    /// The address of an artifact is asked for that is only a link.
    Link(Option<AskId>),
    /// The first piece is asked for, and the size comes with it. `held` is the checksum of the version on the phone.
    First {
        ask: Option<AskId>,
        held: Option<Arc<str>>,
    },
    Pieces(Box<Pieces>),
    /// A video that plays while it comes.
    Plays(Box<Stream>),
    /// A video that isn't finished at the computer.
    BeingWritten,
    Ready {
        file: Stored,
        facts: Facts,
        sha256: Option<Arc<str>>,
    },
    Leads {
        address: Arc<str>,
        misled: Option<Misled>,
    },
    Failed {
        trouble: Trouble,
        /// Where it goes on when the computer is back.
        rest: Option<Box<Stage>>,
    },
}

/// A document that somebody wants.
#[derive(Debug)]
pub(crate) struct Load {
    opening: Opening,
    words: Option<Arc<str>>,
    name: Option<Arc<str>>,
    mime: Option<Arc<str>>,
    /// What a bare id's stat or sealed copy on the phone says, not what the link's title suggests on its own.
    sealed_artifact_is_page: bool,
    /// The computer that is asked.
    at: ComputerKey,
    hunt: Hunt,
    stage: Stage,
    size: Option<u64>,
    /// All of it comes, also if it's too large to be shown here.
    pub wants_all: bool,
    /// It isn't loaded at all if it's larger.
    most: u64,
    rank: Rank,
    /// The longest piece that is asked for.
    piece: u64,
    /// It's a file at a computer that gives files only in small pieces.
    has_small_pieces: bool,
    /// The computer has said that the file is there, or has given some of it.
    is_there: bool,
    read_anew: u32,
    vanished: u32,
    /// The first of the losses since the last byte.
    trouble_since: Option<Millis>,
    retry_at: Option<Millis>,
    looks: Looks,
    /// It belongs to a page of the web. So it's nothing that is played, it comes from the computer that has sealed the page
    /// and from no other, and it's sealed or it's nothing.
    is_a_part: bool,
    /// What the manifest says about this file. It isn't asked for a second time, and the bytes have to be these.
    listed: Option<(u64, Arc<str>)>,
    pub told: Option<Page>,
}

/// Looking for a newer version of an open file.
#[derive(Debug, Default)]
struct Looks {
    next: Millis,
    ask: Option<AskId>,
    is_newer: bool,
    source_is_gone: bool,
}

/// How the sources differ: the calls, how large a piece is and how many go at once.
struct Way {
    first: u64,
    longest: u64,
    at_once: usize,
}

/// How a document has ended: the file and what it is, or why not, with its size if that's known.
pub(crate) type End = Result<(Stored, Kind), (Trouble, Option<u64>)>;

/// A title of an artifact as a name on the screen. Some are paths, and then the last part is meant.
pub(crate) fn title_of(title: &str) -> Arc<str> {
    let is_path = paths::is_absolute(title) || title.starts_with("~/");
    let title = if is_path {
        crate::name::title(title)
    } else {
        plain(title)
    };
    title.into()
}

impl Load {
    pub fn new(opening: Opening) -> Self {
        let name = match &opening.source {
            Source::File { path, .. } => Some(crate::name::title(path).into()),
            _ => opening.name.as_deref().map(title_of),
        };
        let at = match &opening.source {
            Source::File { computer, .. }
            | Source::Artifact { computer, .. }
            | Source::Attachment { computer, .. } => computer.clone(),
            Source::Media { chat, .. } => chat.computer.clone(),
        };
        Self {
            words: None,
            name: name.filter(|name| !name.is_empty()),
            mime: opening.mime.clone(),
            sealed_artifact_is_page: false,
            at,
            hunt: Hunt::default(),
            stage: Stage::Begin,
            size: None,
            wants_all: false,
            most: LARGEST,
            rank: Rank::Opened,
            piece: PIECE,
            has_small_pieces: false,
            is_there: false,
            read_anew: 0,
            vanished: 0,
            trouble_since: None,
            retry_at: None,
            looks: Looks::default(),
            is_a_part: false,
            listed: None,
            told: None,
            opening,
        }
    }

    pub fn said_as(mut self, words: Arc<str>) -> Self {
        self.words = Some(words);
        self
    }

    /// Something that belongs to a page of the web, if it isn't larger than this.
    pub fn of_a_page(source: Source, most: u64) -> Self {
        let opening = Opening {
            source,
            name: None,
            mime: None,
            line: None,
            within: Within::Elsewhere,
            artifact_is_page: None,
        };
        Self {
            most,
            wants_all: true,
            is_a_part: true,
            ..Self::new(opening)
        }
    }

    /// The same for a file that the manifest names.
    pub fn listed_as(self, file: &ManifestFile, name: &Arc<str>) -> Self {
        Self {
            name: Some(Arc::clone(name)),
            mime: Some(file.mime.as_str().into()),
            listed: Some((file.size, file.sha256.as_str().into())),
            ..self
        }
    }

    pub fn source(&self) -> &Source {
        &self.opening.source
    }

    pub fn within(&self) -> &Within {
        &self.opening.within
    }

    /// The computer that is asked, or that has it.
    pub fn at(&self) -> &ComputerKey {
        &self.at
    }

    /// The question that has a page of the web made of it. `None` if it's no such page, or if no computer could make one.
    pub fn page_call(&self) -> Option<Call> {
        if !self.is_a_page() || self.is_on_a_server() {
            return None;
        }
        let target = match (&self.opening.source, &self.opening.within) {
            (Source::File { computer, path }, Within::Chat(chat)) if chat.computer == *computer => {
                PageTarget::File {
                    harness: &chat.harness,
                    session: &chat.session,
                    path,
                }
            }
            (
                Source::Attachment {
                    question, index, ..
                },
                _,
            ) => PageTarget::Attachment {
                ask: question,
                index: *index,
            },
            (Source::Artifact { id, .. }, Within::Question(ask)) => {
                PageTarget::AttachedArtifact { ask, artifact: id }
            }
            (Source::Artifact { id, .. }, _) => PageTarget::Artifact(id),
            (Source::File { .. } | Source::Media { .. }, _) => return None,
        };
        Some(reply::page_bundle(&target))
    }

    /// No computer is ever asked about a file on a server.
    fn is_on_a_server(&self) -> bool {
        matches!(&self.opening.source, Source::File { path, .. } if paths::may_lead_to_a_server(path))
    }

    fn is_a_page(&self) -> bool {
        if matches!(self.source(), Source::Artifact { .. }) {
            return self
                .opening
                .artifact_is_page
                .unwrap_or(self.sealed_artifact_is_page);
        }
        self.has_an_html_name_or_type()
    }

    fn has_an_html_name_or_type(&self) -> bool {
        // The title of a file is its name without the signs that can't be seen. The path has them all.
        let name = match &self.opening.source {
            Source::File { path, .. } => path,
            _ => self.name.as_deref().unwrap_or_default(),
        };
        is_a_page(name, self.mime.as_deref())
    }

    pub fn is_at_a_line(&self) -> bool {
        self.opening.line.is_some()
    }

    /// Whether nobody knows yet which computer has it.
    pub fn is_looked_for(&self) -> bool {
        matches!(self.stage, Stage::Begin | Stage::Stat(_))
    }

    /// The checksum of what is there.
    pub fn checksum(&self) -> Option<&Arc<str>> {
        match &self.stage {
            Stage::Ready { sha256, .. } => sha256.as_ref(),
            _ => None,
        }
    }

    pub fn is_unpaired(&self) -> bool {
        self.is_failed_with(&Trouble::Unpaired)
    }

    pub fn is_not_reachable(&self) -> bool {
        self.is_failed_with(&Trouble::NotReachable)
    }

    fn is_failed_with(&self, wanted: &Trouble) -> bool {
        matches!(&self.stage, Stage::Failed { trouble, .. } if trouble == wanted)
    }

    /// The bytes that are asked for or wait for the storage. `None` if there's nothing under way.
    pub fn busy_with(&self) -> Option<u64> {
        match &self.stage {
            Stage::Pieces(pieces) => pieces.busy_with(),
            _ => self.is_asking().then_some(0),
        }
    }

    /// Whether it could ask for more now, as far as it's concerned itself.
    pub fn could_ask(&self, now: Millis) -> bool {
        self.busy_with().is_none()
            && self.waits_for_the_computer()
            && self.retry_at.is_none_or(|at| at <= now)
    }

    /// Whether it may turn out to be something that plays while it comes.
    fn may_play(&self) -> bool {
        self.rank == Rank::Opened && !self.is_a_part
    }

    /// A whole picture for the place of a small one, if it isn't larger than this.
    pub fn for_a_place(opening: Opening, most: u64) -> Self {
        Self {
            most,
            wants_all: true,
            rank: Rank::Small,
            ..Self::new(opening)
        }
    }

    fn home(&self) -> &ComputerKey {
        match &self.opening.source {
            Source::File { computer, .. }
            | Source::Artifact { computer, .. }
            | Source::Attachment { computer, .. } => computer,
            Source::Media { chat, .. } => &chat.computer,
        }
    }

    fn way(&self) -> Way {
        match self.opening.source {
            Source::File { .. } if self.has_small_pieces => Way {
                first: FILE_PIECE,
                longest: FILE_PIECE,
                at_once: FILE_PIECES_AT_ONCE,
            },
            Source::File { .. } => Way {
                first: FILE_PIECE,
                longest: self.piece,
                at_once: 1,
            },
            // One at a time: a megabyte fills the line, and everything else for this computer waits behind it.
            _ => Way {
                first: LEAST_PIECE,
                longest: self.piece,
                at_once: 1,
            },
        }
    }

    /// The artifact, if it is one.
    fn named(&self) -> Option<Named> {
        match &self.opening.source {
            Source::Artifact { id, .. } => Some(Named::Id(Arc::clone(id))),
            Source::Attachment {
                question, index, ..
            } => Some(Named::OfQuestion(Arc::clone(question), *index)),
            Source::File { .. } | Source::Media { .. } => None,
        }
    }

    fn piece_call(&self, at: u64, length: u64, held: Option<&str>) -> Call {
        match (&self.opening.source, self.named()) {
            (_, Some(named)) => reply::artifact_piece(&named, at, length),
            (Source::Media { chat, sha256 }, _) => reply::media_piece(chat, sha256, at, length),
            (Source::File { path, .. }, _) => reply::file_piece(path, at, length, held),
            (Source::Artifact { .. } | Source::Attachment { .. }, None) => {
                unreachable!("they are named")
            }
        }
    }

    /// The question for the next piece of something whose first one, or whose size, is there.
    fn next_call(&self, pieces: &Pieces, at: u64, length: u64) -> (Call, Step) {
        match (&self.opening.source, &pieces.sha256) {
            (Source::File { path, .. }, Some(sha256)) if !self.has_small_pieces => {
                (reply::file_range(path, at, length, sha256), Step::Range)
            }
            _ => (self.piece_call(at, length, None), Step::Piece),
        }
    }

    /// Where the document that has just come was found.
    fn place(&self) -> Place {
        let at = match &self.opening.source {
            Source::File { path, .. } => At::File(Arc::clone(path)),
            Source::Artifact { id, .. } => At::Artifact {
                id: Arc::clone(id),
                name: self.name.clone(),
                mime: self.mime.clone(),
            },
            Source::Attachment { .. } | Source::Media { .. } => At::Chat,
        };
        Place {
            computer: self.at.as_str().to_owned(),
            at,
        }
    }

    /// It's too large to be shown here, and nobody has asked for the rest.
    fn is_held_back(&self, pieces: &Pieces) -> bool {
        if self.wants_all {
            return false;
        }
        if pieces.is_known() {
            let facts = pieces.facts();
            pieces.size > facts.largest_shown(self.kind(&facts))
        } else {
            // What it is isn't known, so only a little of a large one comes to find out.
            pieces.size > crate::limits::SHOWN && !pieces.has_nothing()
        }
    }

    pub fn held(&self) -> u64 {
        match &self.stage {
            Stage::Pieces(pieces) => pieces.held(),
            Stage::Plays(stream) => stream.held(),
            Stage::Failed {
                rest: Some(rest), ..
            } => match &**rest {
                Stage::Pieces(pieces) => pieces.held(),
                _ => 0,
            },
            _ => 0,
        }
    }

    /// The files of the folder that mustn't go.
    pub fn holds(&self) -> impl Iterator<Item = &Arc<str>> {
        let shown = match &self.stage {
            Stage::Ready {
                file: Stored::Folder(file),
                ..
            } => Some(file),
            Stage::First {
                held: Some(held), ..
            } => Some(held),
            Stage::Failed {
                rest: Some(rest), ..
            } => match &**rest {
                Stage::First {
                    held: Some(held), ..
                } => Some(held),
                _ => None,
            },
            _ => None,
        };
        let small = self.told.as_ref().and_then(|page| page.small.as_ref());
        let small = small.and_then(|small| match small {
            Stored::Folder(file) => Some(file),
            Stored::Own(_) | Stored::Memory => None,
        });
        shown.into_iter().chain(small)
    }

    /// The room that it needs beside the finished files.
    pub fn needs(&self) -> u64 {
        let stage = match &self.stage {
            Stage::Failed {
                rest: Some(rest), ..
            } => rest,
            stage => stage,
        };
        match stage {
            Stage::Pieces(pieces) if self.is_held_back(pieces) => pieces.taken(),
            // With its last piece it's among those that get their name.
            Stage::Pieces(pieces) if pieces.is_given && pieces.sha256.is_some() => 0,
            Stage::Pieces(pieces) => pieces.size,
            Stage::Plays(stream) if stream.is_getting_its_name => 0,
            Stage::Plays(stream) => stream.size,
            Stage::Ready {
                facts,
                sha256: None,
                ..
            } => facts.size,
            _ => 0,
        }
    }

    pub fn shows(&self, wanted: &Stored) -> bool {
        match &self.stage {
            Stage::Ready { file, .. } => file == wanted,
            Stage::Plays(stream) => {
                matches!(wanted, Stored::Folder(file) if *file == stream.file)
            }
            _ => false,
        }
    }

    fn is_ready_with(&self, version: &str) -> bool {
        matches!(&self.stage, Stage::Ready { sha256: Some(sha256), .. } if **sha256 == *version)
    }

    /// The file on the storage that nobody but this load knows.
    fn own_file(&self) -> Option<&Arc<str>> {
        let stage = match &self.stage {
            Stage::Failed {
                rest: Some(rest), ..
            } => rest,
            stage => stage,
        };
        match stage {
            // The write that is under way gives it its name.
            Stage::Pieces(pieces) if pieces.is_given && pieces.sha256.is_some() => None,
            Stage::Pieces(pieces) if pieces.is_known() => Some(&pieces.file),
            Stage::Plays(stream) if stream.is_made && !stream.is_getting_its_name => {
                Some(&stream.file)
            }
            Stage::Ready {
                file: Stored::Folder(file),
                sha256: None,
                ..
            } => Some(file),
            _ => None,
        }
    }

    fn is_asking(&self) -> bool {
        match &self.stage {
            Stage::Stat(ask) | Stage::Link(ask) | Stage::First { ask, .. } => ask.is_some(),
            Stage::Pieces(pieces) => pieces.is_asking(),
            Stage::Plays(stream) => stream.is_asking(),
            _ => false,
        }
    }

    /// Whether it waits for something that only the computer has.
    fn waits_for_the_computer(&self) -> bool {
        match &self.stage {
            Stage::Stat(_) | Stage::Link(_) | Stage::First { .. } => true,
            Stage::Pieces(pieces) => {
                pieces.is_asking() || (pieces.misses_something() && !self.is_held_back(pieces))
            }
            Stage::Plays(stream) => {
                !stream.is_stuck && (stream.is_asking() || stream.misses_something())
            }
            _ => false,
        }
    }

    fn fail(&mut self, trouble: Trouble) {
        self.stage = Stage::Failed {
            trouble,
            rest: None,
        };
    }

    fn goes_well(&mut self) {
        self.trouble_since = None;
        self.retry_at = None;
    }

    fn begin_anew(&mut self) {
        self.stage = Stage::Begin;
        self.at = self.home().clone();
        self.hunt = Hunt::default();
        self.read_anew = 0;
        self.is_there = false;
        self.goes_well();
        self.looks = Looks::default();
    }

    fn kind(&self, facts: &Facts) -> Kind {
        let name = self.name.as_deref().unwrap_or_default();
        // A page of the web is shown as one or as its text, so what the document itself shows is always the text.
        let as_text = self.is_at_a_line() || self.is_a_page();
        facts.kind(name, self.mime.as_deref(), as_text)
    }

    /// How it ended, for the place of a small picture. `None` as long as it goes on.
    pub fn end(&self) -> Option<End> {
        match &self.stage {
            Stage::Ready { file, facts, .. } => Some(Ok((file.clone(), self.kind(facts)))),
            Stage::Leads { .. } => Some(Err((Trouble::Gone, None))),
            Stage::Failed { trouble, .. } => Some(Err((trouble.clone(), self.size))),
            _ => None,
        }
    }

    pub fn hand_over(&self) -> Option<HandOver> {
        let Stage::Ready { file, facts, .. } = &self.stage else {
            return None;
        };
        let name = self.name.as_deref().unwrap_or_default();
        let (name, mime) = crate::name::for_another_app(name, facts, self.kind(facts));
        Some(HandOver {
            file: file.clone(),
            name,
            mime,
            may_be_opened: facts.may_be_opened(),
        })
    }

    /// Whether the page has to hear of it. How much has come is told only now and then.
    pub fn is_news(&self, page: &Page) -> bool {
        let Some(told) = &self.told else { return true };
        if told == page {
            return false;
        }
        let same = Page {
            loaded: told.loaded,
            ..page.clone()
        };
        let step = page.size.unwrap_or_default() / 100 * STEP;
        same != *told || page.loaded < told.loaded || page.loaded - told.loaded >= step
    }
}

impl Documents {
    pub(crate) fn page_of(&self, view: ViewId, load: &Load) -> Page {
        let small = match &load.opening.source {
            Source::Media { sha256, .. } => {
                self.small_of(&PictureKey::Checksum(Arc::clone(sha256)))
            }
            Source::Artifact { id, .. } => self.small_of(&PictureKey::Sent {
                artifact: Arc::clone(id),
                message: "".into(),
            }),
            Source::File { .. } | Source::Attachment { .. } => None,
        };
        let loaded = |stage: &Stage| match stage {
            Stage::Pieces(pieces) => pieces.written,
            Stage::Plays(stream) => stream.loaded(),
            _ => 0,
        };
        let (loaded, state) = match &load.stage {
            Stage::Pieces(pieces) if load.is_held_back(pieces) && pieces.is_known() => {
                let facts = pieces.facts();
                let state = State::Large {
                    kind: load.kind(&facts),
                    may_be_opened: facts.may_be_opened(),
                };
                (pieces.written, state)
            }
            Stage::Ready {
                file,
                facts,
                sha256,
            } => {
                let state = State::Ready {
                    file: file.clone(),
                    kind: load.kind(facts),
                    line: load.opening.line,
                    growing: sha256.is_none(),
                };
                (facts.size, state)
            }
            Stage::Plays(stream) => {
                let state = State::Playing {
                    file: Stored::Folder(Arc::clone(&stream.file)),
                    there: stream.there().to_vec(),
                    is_stuck: stream.is_stuck,
                };
                (stream.loaded(), state)
            }
            Stage::BeingWritten => (0, State::BeingWritten),
            Stage::Leads { address, misled } => (
                0,
                State::Leads {
                    address: Arc::clone(address),
                    misled: misled.clone(),
                },
            ),
            Stage::Failed { trouble, rest } => {
                let loaded = rest.as_deref().map_or(0, loaded);
                (loaded, State::failed(trouble.clone()))
            }
            stage => (loaded(stage), State::Loading),
        };
        Page {
            name: load.name.clone(),
            computer: load.at.clone(),
            size: load.size,
            loaded,
            small,
            state,
            newer: load.looks.is_newer,
            source_is_gone: matches!(load.stage, Stage::Ready { .. }) && load.looks.source_is_gone,
            web: self.web_of(view, load),
        }
    }

    fn small_of(&self, key: &PictureKey) -> Option<Stored> {
        let name = small_name(key);
        self.folder.get(&name).map(|_| Stored::Folder(name))
    }

    // What the person does

    pub(crate) fn close(&mut self, view: ViewId) {
        self.close_web(view);
        self.close_load(LoadId::Page(view));
    }

    pub(crate) fn close_load(&mut self, id: LoadId) {
        if let Some(load) = self.loads.remove(&id) {
            self.drop_questions(id);
            self.drop_file(&load);
        }
    }

    fn drop_questions(&mut self, id: LoadId) {
        self.forget(|out| matches!(out.about, About::Load(other, _) if other == id));
    }

    fn drop_file(&mut self, load: &Load) {
        if let Some(file) = load.own_file() {
            self.delete(vec![Arc::clone(file)]);
        }
    }

    pub(crate) fn again(&mut self, view: ViewId) {
        self.with_load(LoadId::Page(view), |documents, load| {
            let is_over = matches!(load.stage, Stage::Failed { .. } | Stage::BeingWritten);
            if is_over || load.is_stuck() {
                documents.goes_on(load);
            }
        });
    }

    /// The player waits for these bytes.
    pub(crate) fn needs(&mut self, view: ViewId, at: u64, length: u64) {
        self.with_load(LoadId::Page(view), |_, load| {
            if let Stage::Plays(stream) = &mut load.stage {
                stream.needs(at, length);
            }
        });
    }

    /// Goes on where it stopped, if that's possible.
    fn goes_on(&mut self, load: &mut Load) {
        if let Stage::Plays(stream) = &mut load.stage {
            stream.is_stuck = false;
            return load.goes_well();
        }
        match std::mem::replace(&mut load.stage, Stage::Begin) {
            Stage::Failed {
                trouble: Trouble::NotReachable,
                rest: Some(rest),
            } => {
                load.stage = *rest;
                // Another version after a break like this one says nothing about how often the file changes.
                load.read_anew = 0;
                load.goes_well();
            }
            _ => load.begin_anew(),
        }
    }

    pub(crate) fn show_newer(&mut self, view: ViewId) {
        let load = self.loads.get(&LoadId::Page(view));
        if load.is_some_and(|load| load.looks.is_newer) {
            self.web_is_old(view);
        }
        self.with_load(LoadId::Page(view), |documents, load| {
            if load.looks.is_newer {
                documents.drop_questions(LoadId::Page(view));
                load.begin_anew();
            }
        });
    }

    /// Somebody needs it. If it was given up because the computer didn't answer, it goes on.
    pub(crate) fn tries_again(&mut self, id: LoadId) {
        self.with_load(id, |documents, load| {
            if load.is_not_reachable() {
                documents.goes_on(load);
            }
        });
    }

    /// The computer is back.
    pub(crate) fn loads_go_on(&mut self, computer: &ComputerKey) {
        for id in self.loads.keys().copied().collect::<Vec<_>>() {
            self.with_load(id, |documents, load| {
                load.retry_at = None;
                if load.at == *computer {
                    load.looks.next = 0;
                }
                let is_waiting = matches!(
                    load.stage,
                    Stage::Failed {
                        trouble: Trouble::NotReachable,
                        ..
                    }
                );
                // Any other computer could have the artifact that is nowhere else.
                let can_go_on = load.at == *computer && load.is_stuck();
                if can_go_on || is_waiting && (load.at == *computer || load.hunt.is_unsure) {
                    documents.goes_on(load);
                }
            });
        }
    }

    pub(crate) fn has_vanished(&mut self, id: LoadId, load: &mut Load) {
        self.drop_questions(id);
        load.vanished += 1;
        load.begin_anew();
        if load.vanished > VANISHED {
            load.fail(Trouble::NotStored);
        }
    }

    pub(crate) fn unpaired_pages(&mut self, computer: &ComputerKey) {
        for id in self.loads.keys().copied().collect::<Vec<_>>() {
            let load = &self.loads[&id];
            let shows_nothing_left = match &load.stage {
                Stage::Ready {
                    file: Stored::Folder(file),
                    sha256: Some(_),
                    ..
                } => (self.folder.get(file)).is_none_or(|entry| entry.places.is_empty()),
                _ => load.at == *computer,
            };
            if load.home() == computer || shows_nothing_left {
                self.drop_questions(id);
                self.with_load(id, |documents, load| {
                    documents.drop_file(load);
                    load.fail(Trouble::Unpaired);
                    load.looks = Looks::default();
                    load.told = None;
                });
            }
        }
    }

    // What comes next

    pub(crate) fn drive_loads(&mut self) {
        for id in self.loads.keys().copied().collect::<Vec<_>>() {
            if !matches!(id, LoadId::Part(_)) {
                self.with_load(id, |documents, load| documents.drive(id, load));
            }
        }
    }

    /// The same for something that belongs to a page of the web, when its turn has come.
    pub(crate) fn drive_part(&mut self, id: LoadId) {
        self.with_load(id, |documents, load| documents.drive(id, load));
    }

    fn drive(&mut self, id: LoadId, load: &mut Load) {
        if matches!(load.stage, Stage::Begin) {
            self.begin(load, true);
        }
        if matches!(load.stage, Stage::Ready { .. }) {
            return self.look_for_a_newer_one(id, load);
        }
        if !load.waits_for_the_computer() {
            return;
        }
        let answers = self.answers(&load.at);
        if !answers {
            load.trouble_since.get_or_insert(self.turn.now.steady);
        }
        if !load.is_asking()
            && let Some(since) = load.trouble_since
            && self.turn.has_come(since.saturating_add(PATIENCE))
        {
            if let Stage::Plays(stream) = &mut load.stage {
                // What is there can still be watched.
                stream.is_stuck = true;
                return;
            }
            let rest = std::mem::replace(&mut load.stage, Stage::Begin);
            load.stage = Stage::Failed {
                trouble: Trouble::NotReachable,
                rest: Some(Box::new(rest)),
            };
            return;
        }
        if !answers || (load.retry_at).is_some_and(|at| !self.turn.has_come(at)) {
            return;
        }
        if load.is_a_part && !self.has_room(&load.at, load.next_bytes()) {
            return;
        }
        self.ask_for_more(id, load);
    }

    /// Finds out what is needed. `takes_the_held` is false when the version on the phone is of no use.
    fn begin(&mut self, load: &mut Load, takes_the_held: bool) {
        if let Some((size, sha256)) = load.listed.clone() {
            return self.begin_listed(load, size, sha256);
        }
        match load.opening.source.clone() {
            // No link leads to one, but a message can also name a file outside of its text.
            Source::File { path, .. } if paths::may_lead_to_a_server(&path) => {
                load.fail(Trouble::Denied);
            }
            Source::File { computer, path } => {
                if let Some(size) = self.checked_size(&computer, &path) {
                    load.size = Some(size);
                    load.is_there = true;
                    if size > load.most {
                        return load.fail(Trouble::TooLarge);
                    }
                }
                let held = self.folder.of_file(&computer, &path);
                load.stage = Stage::First {
                    ask: None,
                    held: held.filter(|_| takes_the_held),
                };
            }
            Source::Artifact { id, .. } => {
                if let Some((
                    name,
                    At::Artifact {
                        name: title, mime, ..
                    },
                )) = self.folder.of_artifact(&id)
                {
                    load.name = title.clone().or(load.name.take());
                    load.mime = mime.clone().or(load.mime.take());
                    if self.show(load, &name, false) {
                        // The folder only keeps completed artifacts with a checksum.
                        load.sealed_artifact_is_page = load.has_an_html_name_or_type();
                        return;
                    }
                }
                load.stage = Stage::Stat(None);
            }
            Source::Attachment { .. } => load.stage = Stage::Stat(None),
            Source::Media { sha256, .. } => {
                if !is_checksum(&sha256) {
                    load.fail(Trouble::Gone);
                } else if !self.show(load, &sha256, true) {
                    load.stage = Stage::First {
                        ask: None,
                        held: None,
                    };
                }
            }
        }
    }

    /// Begins with a file of a page of the web. Size and checksum are known, so the first question is for its bytes. If the
    /// manifest names something that isn't so, the bytes show it.
    fn begin_listed(&mut self, load: &mut Load, size: u64, sha256: Arc<str>) {
        load.size = Some(size);
        if !self.show(load, &sha256, true) {
            let pieces = Pieces::new(self.unfinished(), size, Some(sha256));
            load.stage = Stage::Pieces(Box::new(pieces));
        } else if load.size != Some(size) {
            // The right checksum with a wrong size: these can't both be true.
            load.fail(Trouble::Damaged);
        }
    }

    /// Shows the document of this checksum, if the phone has it. `is_new_here` says that it was found at this place just
    /// now.
    fn show(&mut self, load: &mut Load, sha256: &Arc<str>, is_new_here: bool) -> bool {
        let Some((file, facts)) = self.has(sha256) else {
            return false;
        };
        if let Stored::Folder(name) = &file {
            if load.listed.is_some() {
                self.listed(name, load.place());
            } else {
                self.opened(name, is_new_here.then(|| load.place()));
            }
        }
        load.size = Some(facts.size);
        self.is_ready(load, file, facts, Some(Arc::clone(sha256)));
        true
    }

    fn is_ready(&mut self, load: &mut Load, file: Stored, facts: Facts, sha256: Option<Arc<str>>) {
        load.goes_well();
        load.looks.next = self.turn.after(LOOK);
        load.looks.source_is_gone = false;
        if let (Source::File { computer, path }, Some(version)) = (&load.opening.source, &sha256) {
            // Another page that shows the same file from before hears of it, too.
            let same = Source::File {
                computer: computer.clone(),
                path: Arc::clone(path),
            };
            for other in self.loads.values_mut() {
                let shows_a_file = matches!(other.stage, Stage::Ready { .. });
                if other.opening.source == same && shows_a_file {
                    other.looks.source_is_gone = false;
                    if !other.is_ready_with(version) {
                        other.looks.is_newer = true;
                    }
                }
            }
        }
        load.stage = Stage::Ready {
            file,
            facts,
            sha256,
        };
        if matches!(load.opening.source, Source::Artifact { .. }) {
            // A place in a chat that only says how large it is can show it now.
            self.show_what_is_there();
        }
    }

    fn look_for_a_newer_one(&mut self, id: LoadId, load: &mut Load) {
        let Stage::Ready {
            sha256: Some(sha256),
            ..
        } = &load.stage
        else {
            return;
        };
        let Source::File { path, .. } = &load.opening.source else {
            return;
        };
        if load.looks.is_newer || load.looks.ask.is_some() || !self.answers(&load.at) {
            return;
        }
        if self.turn.has_come(load.looks.next) {
            let call = reply::file_piece(path, 0, 0, Some(sha256));
            let about = About::Load(id, Step::Newer);
            load.looks.ask = Some(self.ask(&load.at, call, CALL, Rank::Link, about));
        }
    }

    fn ask_for_more(&mut self, id: LoadId, load: &mut Load) {
        if !load.is_asking() {
            // Another file can find out that this computer gives only small pieces while a large one is asked for here. Small
            // ones beside it would be too many at once.
            load.has_small_pieces = self.gives_small_pieces.contains(&load.at);
        }
        let ask = |documents: &mut Self, load: &Load, call, time, step| {
            documents.ask(&load.at, call, time, load.rank, About::Load(id, step))
        };
        match &load.stage {
            Stage::Stat(None) => {
                let Some(named) = load.named() else { return };
                let ask = ask(self, load, reply::stat(&named), CALL, Step::Stat);
                load.stage = Stage::Stat(Some(ask));
            }
            Stage::Link(None) => {
                let Source::Artifact { id, .. } = &load.opening.source else {
                    return load.fail(Trouble::Gone);
                };
                let ask = ask(self, load, reply::link(id), CALL, Step::Link);
                load.stage = Stage::Link(Some(ask));
            }
            Stage::First { ask: None, held } => {
                // How large it is isn't known yet, so it's no more than what tells it.
                let length = load.way().first;
                let call = load.piece_call(0, length, held.as_deref());
                let held = held.clone();
                let ask = Some(ask(self, load, call, PIECE_CALL, Step::First));
                load.stage = Stage::First { ask, held };
            }
            Stage::Plays(_) => {
                let longest = load.way().longest;
                let Stage::Plays(stream) = &mut load.stage else {
                    return;
                };
                let Some((at, length)) = stream.next_piece(longest) else {
                    return;
                };
                let call = load.piece_call(at, length, None);
                let ask = ask(self, load, call, PIECE_CALL, Step::Piece);
                if let Stage::Plays(stream) = &mut load.stage {
                    stream.asked(ask, at, length);
                }
            }
            Stage::Pieces(_) => loop {
                let way = load.way();
                let Stage::Pieces(pieces) = &load.stage else {
                    return;
                };
                if load.is_held_back(pieces) {
                    return;
                }
                let is_large = pieces.size > crate::limits::SHOWN && !pieces.is_known();
                let looks_first = is_large && !load.wants_all;
                let longest = if looks_first { way.first } else { way.longest };
                let Some((at, length)) = pieces.next_piece(longest, way.at_once) else {
                    return;
                };
                let (call, step) = load.next_call(pieces, at, length);
                let ask = ask(self, load, call, PIECE_CALL, step);
                if let Stage::Pieces(pieces) = &mut load.stage {
                    pieces.asked(ask, at, length);
                }
            },
            _ => {}
        }
    }

    // What comes back

    pub(crate) fn load_answered(
        &mut self,
        id: LoadId,
        load: &mut Load,
        ask: AskId,
        step: Step,
        answer: Option<Answer>,
    ) {
        if step == Step::Newer {
            load.looks.ask = None;
            load.looks.next = self.turn.after(LOOK);
            if let Some(Answer::Body(body)) = &answer
                && let Some(Piece::Bytes {
                    sha256: Some(version),
                    ..
                }) = reply::read_file_piece(body)
            {
                load.looks.source_is_gone = false;
                load.looks.is_newer = !load.is_ready_with(&version);
            } else if let Some(Answer::Refused(code)) = &answer
                && matches!(reply::refusal(code), Refusal::Gone)
            {
                load.looks.source_is_gone = true;
            }
            return;
        }
        // The place in the document has to be known, also when nothing came.
        let place = match &load.stage {
            Stage::Pieces(pieces) => pieces.place(ask),
            Stage::Plays(stream) => stream.place(ask),
            _ => None,
        };
        match &mut load.stage {
            Stage::Stat(ask) | Stage::Link(ask) | Stage::First { ask, .. } => *ask = None,
            _ => {}
        }
        match answer {
            None => self.lost(load, ask),
            Some(Answer::Refused(code))
                if step == Step::Range && reply::refusal(&code) == Refusal::NotOffered =>
            {
                // It has just given the beginning of this file, so it's only the call that it doesn't know. The rest comes
                // as it always did, and nobody asks for large pieces again before the next session.
                self.gives_small_pieces.insert(load.at.clone());
                if let Stage::Pieces(pieces) = &mut load.stage {
                    pieces.lost(ask);
                }
            }
            Some(Answer::Refused(code)) => self.refused(id, load, ask, &code),
            Some(Answer::Body(body)) => match step {
                Step::Stat => match reply::read_stat(&body) {
                    Some(stat) => self.has_stat(load, stat),
                    None => self.lost(load, ask),
                },
                Step::Link => match reply::read_link(&body) {
                    Some(Some(address)) => {
                        let misled = load
                            .words
                            .as_deref()
                            .and_then(|words| Misled::between(words, &address));
                        load.stage = Stage::Leads { address, misled };
                    }
                    // It leads to something that no phone can open.
                    Some(None) => load.fail(Trouble::Gone),
                    None => self.lost(load, ask),
                },
                Step::First | Step::Piece | Step::Range => {
                    let piece = match &load.opening.source {
                        Source::File { .. } if step != Step::Range => reply::read_file_piece(&body),
                        Source::Media { .. } => reply::read_media_piece(&body),
                        _ => place.map(|at| Piece::Bytes {
                            at,
                            bytes: body,
                            size: load.size.unwrap_or_default(),
                            sha256: None,
                            mime: None,
                        }),
                    };
                    match piece {
                        Some(piece) if step == Step::First => self.has_first(id, load, piece),
                        Some(piece) => self.has_piece(id, load, ask, place, piece),
                        None => self.lost(load, ask),
                    }
                }
                Step::Newer => {}
            },
        }
    }

    /// No answer, or none that can be read. The same is asked for again, a smaller piece if it was a large one.
    fn lost(&mut self, load: &mut Load, ask: AskId) {
        if load.hunt.is_elsewhere() && matches!(load.stage, Stage::Stat(_) | Stage::Link(_)) {
            // Each other computer is asked once.
            load.hunt.is_unsure = true;
            return self.look_elsewhere(load);
        }
        match &mut load.stage {
            Stage::Pieces(pieces) => {
                pieces.lost(ask);
                load.piece = smaller(load.piece);
            }
            Stage::Plays(stream) => {
                stream.lost(ask);
                load.piece = smaller(load.piece);
            }
            _ => {}
        }
        load.trouble_since.get_or_insert(self.turn.now.steady);
        load.retry_at = Some(self.turn.after(NEXT_TRY));
    }

    fn refused(&mut self, id: LoadId, load: &mut Load, ask: AskId, code: &str) {
        let trouble = match reply::refusal(code) {
            Refusal::NotNow => return self.lost(load, ask),
            Refusal::OnlyALink if matches!(load.stage, Stage::Stat(_)) && !load.is_a_part => {
                load.goes_well();
                load.stage = Stage::Link(None);
                return;
            }
            Refusal::UnknownArtifact
                if matches!(load.stage, Stage::Stat(_))
                    && !load.is_a_part
                    && matches!(load.opening.source, Source::Artifact { .. }) =>
            {
                return self.look_elsewhere(load);
            }
            _ if load.hunt.is_elsewhere() && matches!(load.stage, Stage::Stat(_)) => {
                load.hunt.is_unsure = true;
                return self.look_elsewhere(load);
            }
            // The computer has one word for a secret and for a file that was written just then. It has said before that
            // this one is there, and it says so of no secret.
            Refusal::Denied
                if load.is_there && matches!(load.opening.source, Source::File { .. }) =>
            {
                self.has_changed(id, load);
                load.retry_at = Some(self.turn.after(NEXT_TRY));
                return;
            }
            Refusal::Changed => return self.has_changed(id, load),
            Refusal::Denied => Trouble::Denied,
            Refusal::Gone | Refusal::UnknownArtifact | Refusal::OnlyALink => Trouble::Gone,
            Refusal::TooLarge => Trouble::TooLarge,
            Refusal::NotOffered | Refusal::NoSmallOne => Trouble::NotOffered,
            Refusal::Other => Trouble::Refused(code.to_owned()),
        };
        self.drop_questions(id);
        self.drop_file(load);
        load.fail(trouble);
    }

    /// The artifact isn't known here. It can belong to a Fonso who has stayed at another computer.
    fn look_elsewhere(&mut self, load: &mut Load) {
        let mut hunt = std::mem::take(&mut load.hunt);
        let next = hunt.next(load.home(), self);
        load.hunt = hunt;
        load.goes_well();
        match next {
            Some(next) => {
                load.at = next;
                load.stage = Stage::Stat(None);
            }
            None if load.hunt.is_unsure => load.fail(Trouble::NotReachable),
            None => load.fail(Trouble::Gone),
        }
    }

    fn has_stat(&mut self, load: &mut Load, stat: reply::Stat) {
        load.goes_well();
        load.size = Some(stat.size);
        let title = stat.title.as_deref().map(title_of);
        load.name = title.filter(|title| !title.is_empty()).or(load.name.take());
        load.mime = stat.mime.or(load.mime.take());
        if matches!(load.source(), Source::Artifact { .. })
            && load.opening.artifact_is_page.is_none()
        {
            load.sealed_artifact_is_page = stat.sealed && load.has_an_html_name_or_type();
        }
        if let Some(sha256) = &stat.sha256
            && self.show(load, sha256, true)
        {
            return;
        }
        if load.is_a_part && stat.sha256.is_none() {
            // A page is sealed, and this isn't.
            return load.fail(Trouble::Damaged);
        }
        let mime = load.mime.as_deref();
        let is_a_video = load.may_play() && says_video(mime);
        if is_a_video && stat.sha256.is_none() {
            load.stage = Stage::BeingWritten;
            return;
        }
        let can_play = load.may_play() && may_be_a_video(mime) && stat.sha256.is_some();
        if stat.size > if can_play { PLAYED } else { load.most } {
            return load.fail(Trouble::TooLarge);
        }
        if stat.size > load.most && self.free / FREE < stat.size {
            // Without room for it, nobody finds out whether something without a type would be a video.
            return load.fail(if is_a_video {
                Trouble::NotStored
            } else {
                Trouble::TooLarge
            });
        }
        let file = self.unfinished();
        if let Some(sha256) = &stat.sha256
            && is_a_video
            && stat.size > 0
        {
            let stream = Stream::new(file, stat.size, Arc::clone(sha256), 0);
            load.stage = Stage::Plays(Box::new(stream));
            return;
        }
        load.stage = Stage::Pieces(Box::new(Pieces::new(file, stat.size, stat.sha256)));
    }

    fn has_first(&mut self, id: LoadId, load: &mut Load, piece: Piece) {
        load.goes_well();
        load.is_there = true;
        let Stage::First { held, .. } = &load.stage else {
            return;
        };
        let (at, bytes, size, sha256, mime) = match piece {
            Piece::Bytes {
                at,
                bytes,
                size,
                sha256,
                mime,
            } => (at, bytes, size, sha256, mime),
            Piece::Unchanged(sha256) => {
                let is_it = held.as_ref() == Some(&sha256);
                if !is_it || !self.show(load, &sha256, true) {
                    // The file on the phone has gone in the meantime, so the bytes are needed after all.
                    self.begin(load, false);
                }
                return;
            }
        };
        load.size = Some(size);
        load.mime = mime.or(load.mime.take());
        if size > load.most {
            return load.fail(Trouble::TooLarge);
        }
        let sha256 = match &load.opening.source {
            Source::Media { sha256, .. } => Some(Arc::clone(sha256)),
            _ => sha256,
        };
        if let Some(sha256) = &sha256
            && self.show(load, sha256, true)
        {
            return;
        }
        let file = self.unfinished();
        let mut pieces = Pieces::new(file, size, sha256);
        let begins = if at == 0 {
            pieces.begin_with(bytes)
        } else {
            Err(crate::pieces::Changed)
        };
        load.stage = Stage::Pieces(Box::new(pieces));
        if begins.is_err() {
            self.has_changed(id, load);
        }
    }

    fn has_piece(
        &mut self,
        id: LoadId,
        load: &mut Load,
        ask: AskId,
        place: Option<u64>,
        piece: Piece,
    ) {
        if matches!(load.stage, Stage::Plays(_)) {
            let Piece::Bytes { bytes, .. } = piece else {
                return;
            };
            return self.has_piece_of_a_video(id, load, ask, place, bytes);
        }
        let Stage::Pieces(pieces) = &mut load.stage else {
            return;
        };
        let came = match piece {
            Piece::Bytes {
                at,
                bytes,
                size,
                sha256,
                ..
            } => {
                // Each piece of a file names the checksum of the whole, so another version ends it at the first one.
                let is_the_same = size == pieces.size
                    && sha256.is_none_or(|sha256| pieces.sha256.as_ref() == Some(&sha256));
                if is_the_same && Some(at) == place {
                    pieces.came(ask, bytes)
                } else {
                    Err(crate::pieces::Changed)
                }
            }
            Piece::Unchanged(_) => Err(crate::pieces::Changed),
        };
        match came {
            Ok(()) => load.goes_well(),
            Err(_) => self.has_changed(id, load),
        }
    }

    fn has_piece_of_a_video(
        &mut self,
        id: LoadId,
        load: &mut Load,
        ask: AskId,
        place: Option<u64>,
        bytes: Vec<u8>,
    ) {
        if place == Some(0) && !bytes.is_empty() {
            let mut looker = Looker::default();
            looker.take(&bytes);
            let facts = looker.facts(load.size.unwrap_or_default());
            if load.kind(&facts) != Kind::Video {
                return self.is_no_video(id, load, bytes);
            }
        }
        let Stage::Plays(stream) = &mut load.stage else {
            return;
        };
        match stream.came(ask, bytes) {
            Ok(()) => load.goes_well(),
            Err(_) => self.has_changed(id, load),
        }
    }

    /// It only calls itself a video. Its first piece says so, and it goes the way of every other document from there.
    fn is_no_video(&mut self, id: LoadId, load: &mut Load, bytes: Vec<u8>) {
        self.drop_questions(id);
        self.drop_file(load);
        load.goes_well();
        let Stage::Plays(stream) = &load.stage else {
            return;
        };
        let (size, sha256) = (stream.size, Arc::clone(&stream.sha256));
        if size > load.most {
            return load.fail(Trouble::TooLarge);
        }
        let mut pieces = Pieces::new(self.unfinished(), size, Some(sha256));
        let begins = pieces.begin_with(bytes);
        load.stage = Stage::Pieces(Box::new(pieces));
        if begins.is_err() {
            self.has_changed(id, load);
        }
    }

    /// What came doesn't belong together. It's read anew from its beginning, once.
    fn has_changed(&mut self, id: LoadId, load: &mut Load) {
        self.drop_questions(id);
        self.drop_file(load);
        if matches!(load.stage, Stage::Plays(_)) {
            // Somebody is watching it, and can't watch it from its beginning again without wanting to.
            return load.fail(Trouble::Damaged);
        }
        load.read_anew += 1;
        if load.read_anew > READ_ANEW {
            let can_change = match (&load.opening.source, &load.stage) {
                (Source::File { .. }, _) => true,
                (_, Stage::Pieces(pieces)) => pieces.sha256.is_none(),
                _ => false,
            };
            return load.fail(if can_change {
                Trouble::KeepsChanging
            } else {
                Trouble::Damaged
            });
        }
        load.goes_well();
        self.begin(load, false);
    }

    // The storage

    pub(crate) fn write_loads(&mut self) {
        for id in self.loads.keys().copied().collect::<Vec<_>>() {
            self.with_load(id, |documents, load| documents.write_next(id, load));
        }
    }

    fn write_next(&mut self, id: LoadId, load: &mut Load) {
        let place = load.place();
        if let Stage::Plays(stream) = &mut load.stage {
            return self.write_next_of_a_video(stream);
        }
        let Stage::Pieces(pieces) = &mut load.stage else {
            return;
        };
        match pieces.next_write() {
            Ok(None) => {}
            Ok(Some(next)) => {
                let length = next.bytes.len() as u64;
                // One that is still being written at the computer has no checksum to be named by, and isn't kept.
                let keep = next.whole.zip(pieces.sha256.clone());
                let keep = keep.map(|(facts, sha256)| {
                    (sha256, Entry::new(pieces.size, place, What::Whole(facts)))
                });
                let write = self.write(&pieces.file, next.at, next.bytes, keep);
                pieces.writes(write, length);
            }
            Err(_) => self.has_changed(id, load),
        }
    }

    fn write_next_of_a_video(&mut self, stream: &mut Stream) {
        if !stream.is_made {
            stream.is_made = true;
            let file = Arc::clone(&stream.file);
            self.turn.order(Order::Lengthen(file, stream.size));
        }
        if let Some((at, bytes)) = stream.next_write() {
            let length = bytes.len() as u64;
            let write = self.write(&stream.file, at, bytes, None);
            stream.writes(write, at, length);
        } else if stream.is_complete() {
            let look = WriteId(self.turn.number());
            stream.looking = Some(look);
            let file = Arc::clone(&stream.file);
            self.turn.order(Order::Look(look, file));
        }
    }

    /// A video was read as a whole, and only now it's known whether it's the right one.
    pub(crate) fn looked(&mut self, look: WriteId, seen: Option<Seen>) {
        let Some(id) = self.load_that_writes(look) else {
            return;
        };
        self.with_load(id, |documents, load| {
            let place = load.place();
            let Stage::Plays(stream) = &mut load.stage else {
                return;
            };
            let trouble = match seen {
                Some(seen) if *seen.sha256 == *stream.sha256 => {
                    let entry = Entry::new(stream.size, place, What::Whole(seen.facts));
                    let name = Arc::clone(&stream.sha256);
                    stream.looking = Some(documents.keep(&stream.file, name, entry));
                    stream.is_getting_its_name = true;
                    return;
                }
                Some(_) => Trouble::Damaged,
                None => Trouble::NotStored,
            };
            documents.drop_file(load);
            load.fail(trouble);
        });
    }

    fn load_that_writes(&self, write: WriteId) -> Option<LoadId> {
        let is_it = |load: &Load| match &load.stage {
            Stage::Pieces(pieces) => pieces.is_writing(write),
            Stage::Plays(stream) => stream.is_writing(write),
            // The computer can go away while the last piece is being written.
            _ => load.rests_with(write),
        };
        let found = self.loads.iter().find(|(_, load)| is_it(load));
        found.map(|(id, _)| *id)
    }

    pub(crate) fn load_stored(&mut self, write: WriteId, is_there: bool) {
        let Some(id) = self.load_that_writes(write) else {
            return;
        };
        self.with_load(id, |documents, load| {
            if !is_there {
                documents.drop_questions(id);
                documents.drop_file(load);
                return load.fail(Trouble::NotStored);
            }
            if let Stage::Plays(stream) = &mut load.stage {
                stream.stored();
                if stream.is_getting_its_name {
                    let sha256 = Arc::clone(&stream.sha256);
                    if let Some((file, facts)) = documents.has(&sha256) {
                        documents.is_ready(load, file, facts, Some(sha256));
                    }
                }
                return;
            }
            let stage = match &mut load.stage {
                Stage::Failed {
                    rest: Some(rest), ..
                } => rest,
                stage => stage,
            };
            let Stage::Pieces(pieces) = stage else {
                return;
            };
            pieces.stored();
            if pieces.is_given {
                let facts = pieces.facts();
                let (file, sha256) = match &pieces.sha256 {
                    Some(sha256) => (Arc::clone(sha256), Some(Arc::clone(sha256))),
                    None => (Arc::clone(&pieces.file), None),
                };
                documents.is_ready(load, Stored::Folder(file), facts, sha256);
            } else {
                documents.may_play(id, load);
            }
        });
    }

    /// The first piece of something is there whose type said nothing. If it's a video of an artifact, it can be played from
    /// now on.
    fn may_play(&mut self, id: LoadId, load: &mut Load) {
        let is_an_artifact = load.named().is_some() && load.may_play();
        let Stage::Pieces(pieces) = &load.stage else {
            return;
        };
        let is_a_video = load.kind(&pieces.facts()) == Kind::Video;
        if is_an_artifact && is_a_video {
            self.drop_questions(id);
            load.stage = match &pieces.sha256 {
                Some(sha256) => {
                    let file = Arc::clone(&pieces.file);
                    let there = pieces.written;
                    let stream = Stream::new(file, pieces.size, Arc::clone(sha256), there);
                    Stage::Plays(Box::new(stream))
                }
                None => {
                    self.drop_file(load);
                    Stage::BeingWritten
                }
            };
        } else if pieces.size > load.most {
            self.drop_file(load);
            load.fail(Trouble::TooLarge);
        }
    }
}

impl Load {
    /// So many bytes would be asked for next.
    fn next_bytes(&self) -> u64 {
        let Stage::Pieces(pieces) = &self.stage else {
            return 0;
        };
        let way = self.way();
        let next = pieces.next_piece(way.longest, way.at_once);
        next.map_or(0, |(_, length)| length)
    }

    /// It's a video whose computer doesn't answer.
    fn is_stuck(&self) -> bool {
        matches!(&self.stage, Stage::Plays(stream) if stream.is_stuck)
    }

    fn rests_with(&self, write: WriteId) -> bool {
        matches!(&self.stage, Stage::Failed { rest: Some(rest), .. }
            if matches!(&**rest, Stage::Pieces(pieces) if pieces.is_writing(write)))
    }
}
