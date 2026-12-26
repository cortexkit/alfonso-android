//! The way of a page of the web: from the question for it to its last file.
//!
//! The computer seals the page into a bundle. Its list, the manifest, is loaded and looked at, and from then on it alone
//! says what the page can have. The manifest and each file are loaded as artifacts, with everything that `opening` does for
//! those. What is decided here is which of them comes next.

use std::collections::BTreeSet;
use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};
use phone_wire::{
    ManifestFile, PageBundle, PageBundleReply, PageOmission, PageRefusal, read_page_bundle,
};
use sha2::{Digest, Sha256};

use crate::events::{
    Answer, AskId, Contents, Form, NoPage, Order, PageTrouble, Rank, Source, Stored, Trouble,
    ViewId, Web, WebPage, WebState, Within, WriteId,
};
use crate::folder::hex;
use crate::limits::{
    MANIFEST, NEEDED, NEXT_TRY, PAGE_FILE, PAGE_FILES_AT_ONCE, PATIENCE, PIECE, PIECE_CALL,
};
use crate::machine::{About, Documents};
use crate::manifest::{ManifestFault, accept};
use crate::opening::{Load, LoadId};
use crate::paths::{self, PageFile, PageFiles};
use crate::reply::{self, Refusal};

/// A page of the web that the person has asked for. It lives beside the document, whose text loads as always.
#[derive(Debug)]
pub(crate) struct WebLoad {
    stage: Stage,
    /// What the page waits for, the longest wait first. No file stands in it twice.
    waits: Vec<Wait>,
}

#[derive(Debug)]
struct Wait {
    file: u64,
    until: Millis,
}

#[derive(Debug)]
enum Stage {
    Asks(Asks),
    Manifest(Manifest),
    Files(Box<Files>),
    Refused(NoPage),
    Failed(PageTrouble),
}

/// The computer is asked to make the bundle.
#[derive(Debug, Default)]
struct Asks {
    ask: Option<AskId>,
    /// The computer that was asked last.
    at: Option<ComputerKey>,
    /// The first loss.
    trouble_since: Option<Millis>,
    retry_at: Option<Millis>,
    /// The page says that the computer can't be reached.
    is_given_up: bool,
    /// This computer has said that it doesn't have the artifact.
    not_at: Option<ComputerKey>,
}

/// The bundle is made, and its list is on its way.
#[derive(Debug)]
struct Manifest {
    computer: ComputerKey,
    bundle: PageBundle,
    load: LoadId,
    reading: Option<Reading>,
}

#[derive(Debug)]
struct Reading {
    number: WriteId,
    file: Stored,
    sha256: Arc<str>,
}

/// The list is accepted.
#[derive(Debug)]
struct Files {
    computer: ComputerKey,
    bundle: Arc<str>,
    network: bool,
    left_out: Arc<[PageOmission]>,
    address: Arc<str>,
    entry: u64,
    files: Vec<Listed>,
    /// Every content once, however many paths have it.
    parts: Vec<Part>,
    /// Its own file has come, so it's drawn. It stays so, whatever happens to its files.
    is_open: bool,
}

#[derive(Debug)]
struct Listed {
    number: u64,
    path: Arc<str>,
    mime: Arc<str>,
    size: u64,
    part: usize,
}

#[derive(Debug)]
struct Part {
    file: ManifestFile,
    name: Arc<str>,
    /// As soon as its turn has come.
    load: Option<LoadId>,
}

impl WebLoad {
    fn new() -> Self {
        Self {
            stage: Stage::Asks(Asks::default()),
            waits: Vec::new(),
        }
    }

    fn computer(&self) -> Option<&ComputerKey> {
        match &self.stage {
            Stage::Asks(asks) => asks.at.as_ref(),
            Stage::Manifest(manifest) => Some(&manifest.computer),
            Stage::Files(files) => Some(&files.computer),
            Stage::Refused(_) | Stage::Failed(_) => None,
        }
    }

    fn loads(&self) -> Vec<LoadId> {
        match &self.stage {
            Stage::Manifest(manifest) => vec![manifest.load],
            Stage::Files(files) => files.parts.iter().filter_map(|part| part.load).collect(),
            _ => Vec::new(),
        }
    }
}

impl Files {
    fn part_of(&self, number: u64) -> Option<usize> {
        let file = self.files.iter().find(|file| file.number == number)?;
        Some(file.part)
    }
}

impl Documents {
    // What is shown

    /// The document as a page of the web, if it can be one.
    pub(crate) fn web_of(&self, view: ViewId, load: &Load) -> Option<Web> {
        let web = self.webs.get(&view);
        if web.is_none() && load.page_call().is_none() {
            return None;
        }
        Some(Web {
            opens: if load.is_at_a_line() {
                Form::Source
            } else {
                Form::Page
            },
            state: web.map_or(WebState::NotAsked, |web| self.web_state(web)),
        })
    }

    fn web_state(&self, web: &WebLoad) -> WebState {
        let still = |load: Option<LoadId>| match load.and_then(|id| self.loads.get(&id)?.end()) {
            Some(Err((Trouble::NotReachable, _))) => WebState::Failed(PageTrouble::NotReachable),
            _ => WebState::Preparing,
        };
        match &web.stage {
            Stage::Asks(asks) if asks.is_given_up => WebState::Failed(PageTrouble::NotReachable),
            Stage::Asks(_) => WebState::Preparing,
            Stage::Manifest(manifest) => still(Some(manifest.load)),
            Stage::Files(files) if files.is_open => WebState::There(WebPage {
                entry: files.entry,
                address: Arc::clone(&files.address),
                files: self.page_files(files),
                network: files.network,
                left_out: Arc::clone(&files.left_out),
                runs_fully: files.network && self.run_fully.has(&files.computer, &files.bundle),
            }),
            Stage::Files(files) => {
                let entry = files.part_of(files.entry);
                still(entry.and_then(|entry| files.parts[entry].load))
            }
            Stage::Refused(why) => WebState::Refused(why.clone()),
            Stage::Failed(trouble) => WebState::Failed(*trouble),
        }
    }

    fn page_files(&self, files: &Files) -> PageFiles {
        let one = |file: &Listed| PageFile {
            number: file.number,
            path: Arc::clone(&file.path),
            mime: Arc::clone(&file.mime),
            size: file.size,
            is_there: matches!(self.part_end(&files.parts[file.part]), Some(Ok(_))),
        };
        PageFiles::new(files.files.iter().map(one).collect::<Vec<_>>())
    }

    /// The number of the file that a request of this page means: [`PageFiles::number_of`] of what it shows now. `None` if
    /// it means none, and for everything while there's no page.
    pub fn file_of(&self, view: ViewId, request: &str) -> Option<u64> {
        match &self.webs.get(&view)?.stage {
            Stage::Files(files) if files.is_open => self.page_files(files).number_of(request),
            _ => None,
        }
    }

    /// How a file has ended. `None` as long as it's on its way or waits for its turn.
    fn part_end(&self, part: &Part) -> Option<Result<Stored, Trouble>> {
        let end = self.loads.get(&part.load?)?.end()?;
        Some(end.map(|(file, _)| file).map_err(|(trouble, _)| trouble))
    }

    // What happens

    /// The person wants to see the page, or to try again.
    pub(crate) fn show_web(&mut self, view: ViewId) {
        let load = self.loads.get(&LoadId::Page(view));
        if load.is_none_or(|load| load.page_call().is_none()) {
            return;
        }
        let begins = match self.webs.get(&view) {
            None => true,
            Some(web) => matches!(self.web_state(web), WebState::Failed(_)),
        };
        if begins {
            self.make_anew(view);
        }
    }

    /// The document is another one from now on, so its page is, too, if anybody has asked for it.
    pub(crate) fn web_is_old(&mut self, view: ViewId) {
        if self.webs.contains_key(&view) {
            self.make_anew(view);
        }
    }

    fn make_anew(&mut self, view: ViewId) {
        self.close_web(view);
        self.webs.insert(view, WebLoad::new());
    }

    pub(crate) fn close_web(&mut self, view: ViewId) {
        if let Some(mut web) = self.webs.remove(&view) {
            self.end_web(view, &mut web);
        }
    }

    /// Ends everything that this page has asked for. What is on the storage stays there by the ordinary rule.
    fn end_web(&mut self, view: ViewId, web: &mut WebLoad) {
        self.forget(|out| matches!(out.about, About::Bundle(other) if other == view));
        for load in web.loads() {
            self.close_load(load);
        }
        // Nobody may wait for something that nobody loads any more.
        for wait in web.waits.drain(..) {
            self.turn.order(Order::File {
                view,
                file: wait.file,
                stored: None,
            });
        }
    }

    fn ends_as(&mut self, view: ViewId, web: &mut WebLoad, stage: Stage) {
        self.end_web(view, web);
        web.stage = stage;
    }

    fn with_web(&mut self, view: ViewId, does: impl FnOnce(&mut Self, &mut WebLoad)) {
        if let Some(mut web) = self.webs.remove(&view) {
            does(self, &mut web);
            self.webs.insert(view, web);
        }
    }

    pub(crate) fn needs_file(&mut self, view: ViewId, number: u64) {
        let until = self.turn.after(NEEDED);
        let mut is_known = false;
        self.with_web(view, |documents, web| {
            let Stage::Files(files) = &web.stage else {
                return;
            };
            let Some(part) = files.part_of(number).filter(|_| files.is_open) else {
                return;
            };
            is_known = true;
            if !web.waits.iter().any(|wait| wait.file == number) {
                web.waits.push(Wait {
                    file: number,
                    until,
                });
            }
            // It was given up because the computer was silent for too long, and it may answer by now.
            if let Some(load) = files.parts[part].load {
                documents.tries_again(load);
            }
        });
        if !is_known {
            self.turn.order(Order::File {
                view,
                file: number,
                stored: None,
            });
        }
    }

    pub(crate) fn runs_fully(&mut self, view: ViewId) {
        if let Some(web) = self.webs.get(&view)
            && let Stage::Files(files) = &web.stage
            && files.is_open
            && files.network
        {
            let stored = self.run_fully.add(&files.computer, &files.bundle);
            self.turn.order(Order::RunFully(stored));
        }
    }

    /// The computer is back.
    pub(crate) fn webs_go_on(&mut self, computer: &ComputerKey) {
        for web in self.webs.values_mut() {
            if let Stage::Asks(asks) = &mut web.stage
                && (asks.not_at.is_some() || asks.at.as_ref().is_none_or(|at| at == computer))
            {
                // Whoever is back could have what the last one doesn't.
                asks.not_at = None;
                asks.retry_at = None;
                if asks.is_given_up {
                    asks.is_given_up = false;
                    asks.trouble_since = None;
                }
            }
        }
    }

    pub(crate) fn unpaired_webs(&mut self, computer: &ComputerKey) {
        for view in self.webs.keys().copied().collect::<Vec<_>>() {
            let load = self.loads.get(&LoadId::Page(view));
            let has_no_document = load.is_none_or(Load::is_unpaired);
            self.with_web(view, |documents, web| {
                if has_no_document || web.computer() == Some(computer) {
                    documents.ends_as(view, web, Stage::Refused(NoPage::Unpaired));
                }
            });
        }
    }

    // What comes next

    pub(crate) fn drive_webs(&mut self) {
        for view in self.webs.keys().copied().collect::<Vec<_>>() {
            self.with_web(view, |documents, web| {
                match &web.stage {
                    Stage::Asks(_) => documents.ask_for_the_bundle(view, web),
                    Stage::Manifest(_) => documents.drive_the_manifest(view, web),
                    Stage::Files(_) => documents.drive_the_files(view, web),
                    Stage::Refused(_) | Stage::Failed(_) => {}
                }
                documents.end_the_waits(view, web);
            });
        }
    }

    fn ask_for_the_bundle(&mut self, view: ViewId, web: &mut WebLoad) {
        let Stage::Asks(asks) = &mut web.stage else {
            return;
        };
        let Some(load) = self.loads.get(&LoadId::Page(view)) else {
            return;
        };
        let (at, is_looked_for) = (load.at().clone(), load.is_looked_for());
        let nobody_knows = load.is_not_reachable();
        let Some(call) = load.page_call().filter(|_| asks.ask.is_none()) else {
            return;
        };
        if !self.computers.contains_key(&at) {
            return self.ends_as(view, web, Stage::Refused(NoPage::Unpaired));
        }
        if asks.not_at.as_ref() == Some(&at) {
            // The document itself is just looked for at the other computers, and where it's found, the page is, too.
            if nobody_knows {
                asks.is_given_up = true;
            } else if !is_looked_for {
                self.ends_as(view, web, Stage::Refused(NoPage::ArtifactGone));
            }
            return;
        }
        let answers = self.answers(&at);
        if !answers {
            asks.trouble_since.get_or_insert(self.turn.now.steady);
        }
        if let Some(since) = asks.trouble_since
            && self.turn.has_come(since.saturating_add(PATIENCE))
        {
            asks.is_given_up = true;
            return;
        }
        if !answers || (asks.retry_at).is_some_and(|at| !self.turn.has_come(at)) {
            return;
        }
        // Sealing a page takes a computer seconds, so it gets as much time as a megabyte.
        let ask = self.ask(&at, call, PIECE_CALL, Rank::Opened, About::Bundle(view));
        asks.ask = Some(ask);
        asks.at = Some(at);
        asks.is_given_up = false;
    }

    pub(crate) fn bundle_answered(&mut self, view: ViewId, answer: Option<Answer>) {
        self.with_web(view, |documents, web| {
            let Stage::Asks(asks) = &mut web.stage else {
                return;
            };
            asks.ask = None;
            let refusal = match answer {
                None => return asks.is_lost(documents),
                Some(Answer::Refused(code)) => PageRefusal::from(code),
                Some(Answer::Body(body)) => match read_page_bundle(&body) {
                    Ok(PageBundleReply::Refused(refusal)) => refusal,
                    Ok(PageBundleReply::Made(bundle)) => {
                        return documents.has_a_bundle(web, bundle);
                    }
                    // It has answered, and would say the same nonsense a second time.
                    Err(_) => {
                        return documents.ends_as(view, web, Stage::Failed(PageTrouble::Other));
                    }
                },
            };
            if reply::refusal(refusal.as_str()) == Refusal::NotNow {
                // The question hasn't come to anybody who could answer it.
                return asks.is_lost(documents);
            }
            let load = documents.loads.get(&LoadId::Page(view));
            let source = load.map(Load::source);
            if refusal == PageRefusal::ArtifactNotFound
                && matches!(source, Some(Source::Artifact { .. }))
            {
                // It can be at another computer. If it isn't looked for there, this is the end in a moment.
                asks.not_at = asks.at.clone();
                return;
            }
            let on_a_question = load.is_some_and(Load::is_on_a_question);
            let stage = refused(refusal, on_a_question);
            documents.ends_as(view, web, stage);
        });
    }

    fn has_a_bundle(&mut self, web: &mut WebLoad, bundle: PageBundle) {
        let Some(computer) = web.computer().cloned() else {
            return;
        };
        let id = LoadId::Part(self.turn.number());
        let source = Source::Artifact {
            computer: computer.clone(),
            id: bundle.bundle.as_str().into(),
        };
        self.loads.insert(id, Load::of_a_page(source, MANIFEST));
        web.stage = Stage::Manifest(Manifest {
            computer,
            bundle,
            load: id,
            reading: None,
        });
    }

    fn drive_the_manifest(&mut self, view: ViewId, web: &mut WebLoad) {
        let Stage::Manifest(manifest) = &mut web.stage else {
            return;
        };
        self.drive_part(manifest.load);
        let end = self.loads.get(&manifest.load).and_then(Load::end);
        let stage = match end {
            Some(Ok((file, _))) => {
                let sha256 = self.loads.get(&manifest.load).and_then(Load::checksum);
                if let (Some(sha256), None) = (sha256, &manifest.reading) {
                    let sha256 = Arc::clone(sha256);
                    let number = WriteId(self.turn.number());
                    self.turn.order(Order::Read(number, file.clone()));
                    manifest.reading = Some(Reading {
                        number,
                        file,
                        sha256,
                    });
                }
                return;
            }
            None | Some(Err((Trouble::NotReachable, _))) => return,
            Some(Err((Trouble::TooLarge, _))) => {
                Stage::Refused(NoPage::NotAccepted(ManifestFault::TooLarge))
            }
            Some(Err((trouble, _))) => Stage::Failed(trouble_of(&trouble)),
        };
        self.ends_as(view, web, stage);
    }

    /// The manifest was read from the storage.
    pub(crate) fn manifest_read(&mut self, number: WriteId, contents: Option<Contents>) {
        let is_it = |web: &WebLoad| {
            matches!(&web.stage, Stage::Manifest(Manifest { reading: Some(reading), .. })
                if reading.number == number)
        };
        let view = self.webs.iter().find(|(_, web)| is_it(web));
        let Some(view) = view.map(|(view, _)| *view) else {
            return;
        };
        self.with_web(view, |documents, web| {
            let Stage::Manifest(manifest) = &mut web.stage else {
                return;
            };
            let Some(reading) = manifest.reading.take() else {
                return;
            };
            // Everything that a page can reach hangs on these few bytes, so a storage that has mixed them up is noticed.
            let contents =
                contents.filter(|Contents(bytes)| hex(&Sha256::digest(bytes)) == *reading.sha256);
            let Some(Contents(bytes)) = contents else {
                match &reading.file {
                    // It's loaded again, as often as any file that has vanished.
                    Stored::Folder(name) => documents.file_gone(name),
                    Stored::Own(_) | Stored::Memory => {
                        documents.ends_as(view, web, Stage::Failed(PageTrouble::NotStored));
                    }
                }
                return;
            };
            let stage = match accept(&bytes, &manifest.bundle.entry) {
                Ok(accepted) => {
                    if let Stored::Folder(name) = &reading.file {
                        // Before any of them is taken, so that they count as opened from here on.
                        let files = accepted.files.iter();
                        let files: BTreeSet<_> =
                            files.map(|(_, file)| file.sha256.as_str()).collect();
                        let files = files.into_iter().map(Arc::from).collect();
                        documents.lists(name, files);
                    }
                    let (computer, bundle) = (&manifest.computer, &*manifest.bundle.bundle);
                    let files = documents.files_of(computer, bundle, accepted);
                    Stage::Files(Box::new(files))
                }
                Err(fault) => Stage::Refused(NoPage::NotAccepted(fault)),
            };
            documents.ends_as(view, web, stage);
        });
    }

    fn files_of(
        &mut self,
        computer: &ComputerKey,
        bundle: &str,
        accepted: crate::manifest::Accepted,
    ) -> Files {
        let mut parts: Vec<Part> = Vec::new();
        let mut files = Vec::new();
        for (path, file) in accepted.files {
            let (mime, size) = (file.mime.as_str().into(), file.size);
            let is_it = |part: &Part| part.file.sha256 == file.sha256 && part.file.size == size;
            let part = parts.iter().position(is_it).unwrap_or_else(|| {
                parts.push(Part {
                    file,
                    name: crate::name::title(&path).into(),
                    load: None,
                });
                parts.len() - 1
            });
            files.push(Listed {
                number: self.turn.number(),
                path,
                mime,
                size,
                part,
            });
        }
        // The list has it, or it wouldn't have been accepted.
        let entry = files.iter().find(|file| file.path == accepted.entry);
        let mut files = Files {
            entry: entry.map(|file| file.number).unwrap_or_default(),
            computer: computer.clone(),
            bundle: bundle.into(),
            network: accepted.may_use_the_network,
            left_out: accepted.left_out,
            address: paths::address(&accepted.entry).into(),
            files,
            parts,
            is_open: false,
        };
        // What is on the phone already is taken at once. Otherwise it could be thrown away for the others.
        for part in 0..files.parts.len() {
            if self.has(&files.parts[part].file.sha256).is_some() {
                self.begin_part(&mut files, part);
            }
        }
        files
    }

    fn begin_part(&mut self, files: &mut Files, part: usize) -> LoadId {
        let id = LoadId::Part(self.turn.number());
        let part = &mut files.parts[part];
        part.load = Some(id);
        let source = Source::Artifact {
            computer: files.computer.clone(),
            id: part.file.artifact.as_str().into(),
        };
        let load = Load::of_a_page(source, PAGE_FILE).listed_as(&part.file, &part.name);
        self.loads.insert(id, load);
        self.drive_part(id);
        id
    }

    /// The page's own file first, then what the page waits for, then the others in the order of the manifest.
    fn in_order(files: &Files, waits: &[Wait]) -> Vec<(usize, bool)> {
        let entry = files.part_of(files.entry).into_iter();
        let waits = waits.iter().filter_map(|wait| files.part_of(wait.file));
        let wanted = entry.chain(waits).map(|part| (part, true));
        let others = files.files.iter().map(|file| (file.part, false));
        let mut seen = BTreeSet::new();
        wanted
            .chain(others)
            .filter(|(part, _)| seen.insert(*part))
            .collect()
    }

    fn drive_the_files(&mut self, view: ViewId, web: &mut WebLoad) {
        let Stage::Files(files) = &mut web.stage else {
            return;
        };
        for (part, is_wanted) in Self::in_order(files, &web.waits) {
            let id = match files.parts[part].load {
                Some(id) => {
                    self.drive_part(id);
                    id
                }
                None => {
                    let size = files.parts[part].file.size;
                    if !self.has_room(&files.computer, size.min(PIECE)) {
                        break;
                    }
                    if !is_wanted && !self.answers(&files.computer) {
                        break;
                    }
                    self.begin_part(files, part)
                }
            };
            if self.waits_for_room(id) {
                // A smaller one behind it must not overtake it again and again.
                break;
            }
        }
        if files.is_open {
            return;
        }
        let entry = files.part_of(files.entry);
        match entry.and_then(|entry| self.part_end(&files.parts[entry])) {
            Some(Ok(_)) => files.is_open = true,
            Some(Err(trouble)) if trouble != Trouble::NotReachable => {
                let stage = Stage::Failed(trouble_of(&trouble));
                self.ends_as(view, web, stage);
            }
            _ => {}
        }
    }

    fn end_the_waits(&mut self, view: ViewId, web: &mut WebLoad) {
        let Stage::Files(files) = &web.stage else {
            return;
        };
        let mut waits = std::mem::take(&mut web.waits);
        waits.retain(|wait| {
            let part = files.part_of(wait.file).map(|part| &files.parts[part]);
            let stored = match part.and_then(|part| self.part_end(part)) {
                Some(Ok(stored)) => Some(stored),
                // The computer may be back in time.
                None | Some(Err(Trouble::NotReachable)) => {
                    if !self.turn.is_overdue(wait.until) {
                        return true;
                    }
                    None
                }
                Some(Err(_)) => None,
            };
            self.turn.order(Order::File {
                view,
                file: wait.file,
                stored,
            });
            false
        });
        web.waits = waits;
    }

    /// Whether one more file of a page may be asked for at this computer, of which so many bytes come at once.
    ///
    /// What has come and waits for the storage counts, too. So a slow storage makes the network wait, and not the memory.
    pub(crate) fn has_room(&self, computer: &ComputerKey, bytes: u64) -> bool {
        let parts = self.loads.iter();
        let parts =
            parts.filter(|(id, load)| matches!(id, LoadId::Part(_)) && load.at() == computer);
        let busy: Vec<u64> = parts.filter_map(|(_, load)| load.busy_with()).collect();
        let is_free = busy.is_empty() || busy.iter().sum::<u64>() + bytes <= PIECE;
        busy.len() < PAGE_FILES_AT_ONCE && is_free
    }

    fn waits_for_room(&self, id: LoadId) -> bool {
        let Some(load) = self.loads.get(&id) else {
            return false;
        };
        load.could_ask(self.turn.now.steady) && self.answers(load.at())
    }
}

impl Asks {
    fn is_lost(&mut self, documents: &mut Documents) {
        self.trouble_since.get_or_insert(documents.turn.now.steady);
        self.retry_at = Some(documents.turn.after(NEXT_TRY));
    }
}

/// What a refusal means for the person. Three of them can be gone in a moment.
fn refused(refusal: PageRefusal, on_a_question: bool) -> Stage {
    Stage::Refused(match refusal {
        PageRefusal::Busy => return Stage::Failed(PageTrouble::Busy),
        PageRefusal::CollectMismatch => return Stage::Failed(PageTrouble::FilesUnreadable),
        PageRefusal::SnapshotUnavailable => return Stage::Failed(PageTrouble::NoCopy),
        PageRefusal::SessionUnknown => NoPage::SessionUnknown,
        PageRefusal::NoPageProvider => NoPage::NotOffered,
        PageRefusal::EntryUnreadable => NoPage::NotReadable,
        PageRefusal::EntryTooLarge => NoPage::TooLarge,
        PageRefusal::EntryNotHtml => NoPage::NotAPage,
        PageRefusal::SessionNotBound => NoPage::NotConnected,
        PageRefusal::SessionRouteAmbiguous => NoPage::WhichSession,
        PageRefusal::InvalidRequest => NoPage::NotUnderstood,
        PageRefusal::PageCallerRefused => NoPage::ReaderRefused,
        PageRefusal::OperatorCarrierRequired
        | PageRefusal::OperatorRequired
        | PageRefusal::NonOperator => NoPage::NotPaired,
        PageRefusal::AskNotFound => NoPage::QuestionGone,
        PageRefusal::ArtifactNotFound => NoPage::ArtifactGone,
        PageRefusal::ArtifactNotByteBacked | PageRefusal::EntryNotByteBacked => {
            NoPage::OnlyALink { on_a_question }
        }
        PageRefusal::ArtifactNotOnAsk
        | PageRefusal::ForeignArtifact
        | PageRefusal::IndexOutOfRange => NoPage::NotOnTheQuestion,
        PageRefusal::Other(code) => NoPage::Other(code),
    })
}

/// Why the manifest or the page's own file hasn't come.
fn trouble_of(trouble: &Trouble) -> PageTrouble {
    match trouble {
        Trouble::NotReachable => PageTrouble::NotReachable,
        Trouble::NotStored => PageTrouble::NotStored,
        Trouble::Damaged | Trouble::KeepsChanging => PageTrouble::Damaged,
        _ => PageTrouble::Other,
    }
}

impl Load {
    fn is_on_a_question(&self) -> bool {
        matches!(self.within(), Within::Question(_))
            || matches!(self.source(), Source::Attachment { .. })
    }
}
