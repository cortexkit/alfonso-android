//! An open chat, and which of its links lead somewhere.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};
use phone_words::{Link, Misled, Target};

use crate::events::{
    Answer, Chat, FileName, Opens, PictureKey, Rank, Row, RowId, Shape, Source, Video,
};
use crate::folder::At;
use crate::limits::{AFTER_A_FAILURE, ARTIFACTS_AT_ONCE, ASK_AGAIN, CALL, PATHS};
use crate::machine::{About, Documents};
use crate::reply::{self, FileStatus, Named, Refusal};
use crate::small::SmallState;
use crate::turn::Turn;

/// What a computer is asked about for a link.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Thing {
    File(Arc<str>),
    Artifact(Arc<str>),
}

/// What is known about it. Without an entry, nobody has asked, or nobody has answered.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Check {
    Asking,
    There(There),
    /// The computer has said that it isn't there, or doesn't give it out. That holds until then.
    Not(Millis),
    /// Nobody knows. It's asked again then, and as soon as a computer comes back.
    Unknown(Millis),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct There {
    size: Option<u64>,
    /// The title of an artifact.
    name: Option<Arc<str>>,
    /// The computer that has the artifact, if it isn't the one of the chat.
    computer: Option<ComputerKey>,
    /// It's only a link, to this address.
    leads: Option<Arc<str>>,
}

/// An artifact that isn't known where it should be is looked for at the other computers, once each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Hunt {
    /// Those that weren't asked yet. `None` as long as only the first one was asked.
    left: Option<Vec<ComputerKey>>,
    /// The other computer that is asked just now.
    at: Option<ComputerKey>,
    /// At least one couldn't say it, so nobody knows that it's nowhere.
    pub is_unsure: bool,
    /// The question is where it leads, not whether it's there.
    asks_for_the_address: bool,
}

impl Hunt {
    /// The next computer to be asked, after `asked` doesn't know it.
    pub fn next(&mut self, asked: &ComputerKey, documents: &Documents) -> Option<ComputerKey> {
        let left = self.left.get_or_insert_with(|| {
            let others = documents.computers.keys().filter(|other| *other != asked);
            others.rev().cloned().collect()
        });
        while let Some(next) = left.pop() {
            if documents.answers(&next) {
                return Some(next);
            }
            // It may well have it.
            self.is_unsure = true;
        }
        None
    }

    fn asked(&self, chat: &Chat) -> ComputerKey {
        self.at.as_ref().unwrap_or(&chat.computer).clone()
    }

    /// Whether it's already looked for at another computer than the first.
    pub fn is_elsewhere(&self) -> bool {
        self.left.is_some()
    }
}

/// A chat that is open.
#[derive(Debug, Default)]
pub(crate) struct OpenChat {
    pub rows: Vec<Row>,
    checks: HashMap<Thing, Check>,
    pub small: HashMap<PictureKey, SmallState>,
    /// The sizes and videos that came with small pictures.
    pub sizes: HashMap<PictureKey, (u32, u32)>,
    pub videos: HashMap<PictureKey, Video>,
    /// The forms of the places on the screen. They stay as they are while the row is there.
    pub shapes: HashMap<(RowId, PictureKey), Shape>,
    /// How often each small picture has vanished from the folder.
    pub vanished: HashMap<FileName, u32>,
    changed: BTreeSet<RowId>,
}

impl OpenChat {
    /// The rows that look different since the last time.
    pub fn changed_rows(&mut self) -> Vec<RowId> {
        let changed = std::mem::take(&mut self.changed);
        let is_changed = |row: &&Row| changed.contains(&row.id);
        let rows = self.rows.iter().filter(is_changed);
        rows.map(|row| Arc::clone(&row.id)).collect()
    }

    /// The rows with one of these look different now.
    pub fn picture_changed(&mut self, key: &PictureKey) {
        for row in &self.rows {
            if row.pictures.iter().any(|picture| picture.key == *key) {
                self.changed.insert(Arc::clone(&row.id));
            }
        }
    }

    fn link_changed(&mut self, is_it: impl Fn(&Target) -> bool) {
        for row in &self.rows {
            if row.links.iter().any(|link| is_it(&link.target)) {
                self.changed.insert(Arc::clone(&row.id));
            }
        }
    }

    fn knows(&mut self, thing: Thing, check: Check) {
        if matches!(check, Check::There(_)) {
            self.link_changed(|target| Thing::of(target).as_ref() == Some(&thing));
        }
        self.checks.insert(thing, check);
    }

    /// What has to be asked now, the nearest first.
    ///
    /// What was never asked is asked for every row that is near. Again is only asked for what the person sees.
    fn is_due(&self, turn: &mut Turn) -> Vec<Thing> {
        let mut due = Vec::new();
        let mut seen = HashSet::new();
        for row in &self.rows {
            for thing in row.links.iter().filter_map(|link| Thing::of(&link.target)) {
                let is_it = match self.checks.get(&thing) {
                    None => true,
                    Some(Check::Asking | Check::There(_)) => false,
                    Some(Check::Not(until) | Check::Unknown(until)) => {
                        row.on_screen && turn.has_come(*until)
                    }
                };
                if is_it && seen.insert(thing.clone()) {
                    due.push(thing);
                }
            }
        }
        due
    }

    fn is_near(&self, thing: &Thing) -> bool {
        let mut links = self.rows.iter().flat_map(|row| row.links.iter());
        links.any(|link| Thing::of(&link.target).as_ref() == Some(thing))
    }
}

impl Thing {
    fn of(target: &Target) -> Option<Self> {
        match target {
            Target::File { path, .. } => Some(Self::File(Arc::clone(path))),
            Target::Artifact { id, .. } => Some(Self::Artifact(Arc::clone(id))),
            Target::Web { .. } | Target::Question(_) | Target::Nothing => None,
        }
    }
}

impl Documents {
    /// Whether this link of a chat opens, and what.
    ///
    /// ```
    /// # use phone_documents::*;
    /// # let now = phone_merge::Now { steady: 0, real: 0 };
    /// # let (documents, _) = Documents::start(Found::default(), now);
    /// # let chat = Chat { computer: "studio".into(), harness: "opencode2".into(), session: "ses_1".into() };
    /// // Nobody has said yet that the file is there, so the link is plain text.
    /// assert_eq!(documents.opens(&chat, &Target::of("/home/ada/plan.md")), Opens::Not);
    /// ```
    pub fn opens(&self, chat: &Chat, target: &Target) -> Opens {
        let check = |thing: &Thing| match self.chats.get(chat)?.checks.get(thing)? {
            Check::There(there) => Some(there),
            _ => None,
        };
        match target {
            Target::Web { address, misled } => Opens::Web {
                address: Arc::clone(address),
                misled: misled.clone(),
            },
            Target::Question(id) if self.questions.contains(id) => Opens::Question(Arc::clone(id)),
            Target::Question(_) | Target::Nothing => Opens::Not,
            Target::File { path, line } => match check(&Thing::File(Arc::clone(path))) {
                Some(there) => Opens::Document {
                    source: Source::File {
                        computer: chat.computer.clone(),
                        path: Arc::clone(path),
                    },
                    line: *line,
                    size: there.size,
                    name: Some(crate::name::title(path).into()),
                },
                None => Opens::Not,
            },
            Target::Artifact { id, words } => match check(&Thing::Artifact(Arc::clone(id))) {
                Some(There {
                    leads: Some(address),
                    ..
                }) => Opens::Web {
                    address: Arc::clone(address),
                    misled: words
                        .as_deref()
                        .and_then(|words| Misled::between(words, address)),
                },
                Some(there) => Opens::Document {
                    source: Source::Artifact {
                        computer: (there.computer.as_ref()).unwrap_or(&chat.computer).clone(),
                        id: Arc::clone(id),
                    },
                    line: None,
                    size: there.size,
                    name: there.name.clone(),
                },
                None => Opens::Not,
            },
        }
    }

    /// The same for all links of a text, each with its place in the text.
    pub fn shown(&self, chat: &Chat, links: &[Link]) -> Vec<(Range<usize>, Opens)> {
        let one = |link: &Link| (link.at.clone(), self.opens(chat, &link.target));
        links.iter().map(one).collect()
    }

    /// Whether the check of a link has found this file, and its size.
    pub(crate) fn checked_size(&self, computer: &ComputerKey, path: &Arc<str>) -> Option<u64> {
        let thing = Thing::File(Arc::clone(path));
        let chats = self
            .chats
            .iter()
            .filter(|(chat, _)| chat.computer == *computer);
        chats
            .into_iter()
            .find_map(|(_, open)| match open.checks.get(&thing) {
                Some(Check::There(there)) => there.size,
                _ => None,
            })
    }

    pub(crate) fn rows(&mut self, chat: Chat, rows: Vec<Row>) {
        let open = self.chats.entry(chat).or_default();
        if open.rows != rows {
            open.rows = rows;
            open.keep_the_shapes();
            self.show_what_is_there();
        }
    }

    pub(crate) fn left(&mut self, chat: &Chat) {
        if let Some(open) = self.chats.remove(chat) {
            for small in open.small.into_values() {
                if let SmallState::LoadsWhole(id) = small {
                    self.close_load(id);
                }
            }
            self.forget(|out| match &out.about {
                About::Files(other, _) | About::Artifact(other, ..) | About::Small(other, _) => {
                    other == chat
                }
                About::Load(..) | About::Bundle(_) => false,
            });
        }
    }

    pub(crate) fn questions_are(&mut self, questions: Vec<Arc<str>>) {
        let new: HashSet<_> = questions.into_iter().collect();
        let old = std::mem::replace(&mut self.questions, new);
        let new = &self.questions;
        for open in self.chats.values_mut() {
            open.link_changed(|target| {
                matches!(target, Target::Question(id) if old.contains(id) != new.contains(id))
            });
        }
    }

    /// A computer is back. What nobody could say is asked again, and not only after a while: after a start of the app
    /// all links would stay plain text otherwise.
    pub(crate) fn links_can_be_asked(&mut self, computer: &ComputerKey) {
        for (chat, open) in &mut self.chats {
            let is_here = chat.computer == *computer;
            open.checks.retain(|thing, check| {
                let concerns = is_here || matches!(thing, Thing::Artifact(_));
                !(concerns && matches!(check, Check::Unknown(_)))
            });
            if is_here {
                (open.small).retain(|_, small| !matches!(small, SmallState::Unknown(_)));
            }
        }
    }

    pub(crate) fn ask_for_links(&mut self) {
        for chat in self.chats.keys().cloned().collect::<Vec<_>>() {
            let due = self.chats[&chat].is_due(&mut self.turn);
            let mut paths = Vec::new();
            for thing in due {
                match thing {
                    Thing::File(path) => paths.push(path),
                    Thing::Artifact(id) => self.ask_for_artifact(&chat, id),
                }
            }
            // Those that come up while a question is on its way go together with the next one.
            let is_asked = self.asks_at(&chat.computer, |about| matches!(about, About::Files(..)));
            if paths.is_empty() || is_asked > 0 || !self.answers(&chat.computer) {
                continue;
            }
            paths.truncate(PATHS);
            for path in &paths {
                self.know(&chat, Thing::File(Arc::clone(path)), Check::Asking);
            }
            let call = reply::file_status(&paths);
            let about = About::Files(chat.clone(), paths);
            self.ask(&chat.computer, call, CALL, Rank::Link, about);
        }
    }

    fn ask_for_artifact(&mut self, chat: &Chat, id: Arc<str>) {
        // One that is on the phone is there, and it never changes. No computer has to say it.
        if let Some((name, At::Artifact { name: title, .. })) = self.folder.of_artifact(&id) {
            let there = There {
                size: self.folder.get(&name).map(|entry| entry.bytes),
                name: title.clone(),
                ..There::default()
            };
            return self.know(chat, Thing::Artifact(id), Check::There(there));
        }
        let asked = self.asks_at(&chat.computer, |about| matches!(about, About::Artifact(..)));
        if self.answers(&chat.computer) && asked < ARTIFACTS_AT_ONCE {
            self.know(chat, Thing::Artifact(Arc::clone(&id)), Check::Asking);
            self.ask_where(chat.computer.clone(), chat.clone(), id, Hunt::default());
        }
    }

    fn ask_where(&mut self, computer: ComputerKey, chat: Chat, id: Arc<str>, hunt: Hunt) {
        let call = if hunt.asks_for_the_address {
            reply::link(&id)
        } else {
            reply::stat(&Named::Id(Arc::clone(&id)))
        };
        let about = About::Artifact(chat, id, hunt);
        self.ask(&computer, call, CALL, Rank::Link, about);
    }

    pub(crate) fn asks_at(&self, computer: &ComputerKey, is_it: impl Fn(&About) -> bool) -> usize {
        let out = self.out.values();
        out.filter(|out| out.computer == *computer && is_it(&out.about))
            .count()
    }

    fn know(&mut self, chat: &Chat, thing: Thing, check: Check) {
        if let Some(open) = self.chats.get_mut(chat) {
            open.knows(thing, check);
        }
    }

    pub(crate) fn files_answered(
        &mut self,
        chat: &Chat,
        paths: &[Arc<str>],
        answer: Option<Answer>,
        session_is_over: bool,
    ) {
        let (later, soon) = (self.turn.after(ASK_AGAIN), self.turn.after(AFTER_A_FAILURE));
        let Some(open) = self.chats.get_mut(chat) else {
            return;
        };
        if session_is_over {
            for path in paths {
                open.checks.remove(&Thing::File(Arc::clone(path)));
            }
            return;
        }
        let said = match answer {
            Some(Answer::Body(body)) => reply::read_file_status(&body, paths.len()),
            Some(Answer::Refused(code)) if reply::refusal(&code) != Refusal::NotNow => {
                // Such a computer may be an older one. It has answered, and it will say the same in a moment.
                Some(vec![FileStatus::Not; paths.len()])
            }
            _ => None,
        };
        let said = said.map(|said| said.into_iter().map(Some).collect());
        let said: Vec<_> = said.unwrap_or_else(|| vec![None; paths.len()]);
        for (path, status) in paths.iter().zip(said) {
            let check = match status {
                Some(FileStatus::There(size)) => Check::There(There {
                    size: Some(size),
                    ..There::default()
                }),
                Some(FileStatus::Not) => Check::Not(later),
                None => Check::Unknown(soon),
            };
            open.knows(Thing::File(Arc::clone(path)), check);
        }
    }

    pub(crate) fn artifact_answered(
        &mut self,
        chat: Chat,
        id: Arc<str>,
        mut hunt: Hunt,
        answer: Option<Answer>,
        session_is_over: bool,
    ) {
        let thing = Thing::Artifact(Arc::clone(&id));
        let asked = hunt.asked(&chat);
        let there = match &answer {
            Some(Answer::Body(body)) if hunt.asks_for_the_address => {
                match reply::read_link(body) {
                    Some(Some(address)) => Some(There {
                        leads: Some(address),
                        ..There::default()
                    }),
                    // A link to something that no phone can open is nothing.
                    Some(None) => {
                        let check = Check::Not(self.turn.after(ASK_AGAIN));
                        return self.know(&chat, thing, check);
                    }
                    None => None,
                }
            }
            Some(Answer::Body(body)) => reply::read_stat(body).map(|stat| There {
                size: Some(stat.size),
                name: stat.title.map(|title| crate::opening::title_of(&title)),
                computer: Some(asked.clone()),
                leads: None,
            }),
            _ => None,
        };
        if let Some(there) = there {
            return self.know(&chat, thing, Check::There(there));
        }
        let refusal = match &answer {
            Some(Answer::Refused(code)) => Some(reply::refusal(code)),
            _ => None,
        };
        match refusal {
            Some(Refusal::OnlyALink) if !hunt.asks_for_the_address => {
                hunt.asks_for_the_address = true;
                return self.ask_where(asked, chat, id, hunt);
            }
            Some(Refusal::UnknownArtifact) => {}
            Some(refusal) if refusal != Refusal::NotNow && !hunt.is_elsewhere() => {
                // It knows the artifact and doesn't give it to this phone, or it doesn't know the question.
                let check = Check::Not(self.turn.after(ASK_AGAIN));
                return self.know(&chat, thing, check);
            }
            _ if hunt.is_elsewhere() => hunt.is_unsure = true,
            _ => {
                if session_is_over {
                    if let Some(open) = self.chats.get_mut(&chat) {
                        open.checks.remove(&thing);
                    }
                    return;
                }
                let check = Check::Unknown(self.turn.after(AFTER_A_FAILURE));
                return self.know(&chat, thing, check);
            }
        }
        let is_near = (self.chats.get(&chat)).is_some_and(|open| open.is_near(&thing));
        if !is_near {
            // Nobody sees the row any more, so it's asked anew when it comes back.
            if let Some(open) = self.chats.get_mut(&chat) {
                open.checks.remove(&thing);
            }
            return;
        }
        hunt.asks_for_the_address = false;
        match hunt.next(&chat.computer, self) {
            Some(next) => {
                hunt.at = Some(next.clone());
                self.ask_where(next, chat, id, hunt);
            }
            None => {
                let later = self.turn.after(ASK_AGAIN);
                let check = if hunt.is_unsure {
                    Check::Unknown(later)
                } else {
                    Check::Not(later)
                };
                self.know(&chat, thing, check);
            }
        }
    }
}
