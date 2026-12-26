//! The state machine: takes an event, applies it, and then looks at what has to be done.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use phone_merge::{FonsoId, Millis};
use phone_views::{Now, Picture as Facts};

use crate::events::{
    Action, Body, Color, Drawing, Drawn, Event, FileName, Fingerprint, Genome, Kind, LookId, Want,
};
use crate::faces::{Around, Faces, right};
use crate::fetch::Fetch;
use crate::folder::Folder;
use crate::genomes::Genomes;
use crate::limits::{EDGE, MADE_AGAIN};
use crate::names::{Picture, is_fingerprint};
use crate::reply::{self, Said};
use crate::sizes::Sizes;
use crate::turn::Turn;

/// What the folder and the store hold at the start, and what this version of the app can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// All files in the folder.
    pub files: Vec<FoundFile>,
    /// All genomes in the store, the longest unused first.
    pub genomes: Vec<FoundGenome>,
    /// What the drawing library can draw.
    pub kinds: Vec<Kind>,
    /// The sizes on this screen.
    pub sizes: Sizes,
    /// Whether the app is on the screen.
    pub in_front: bool,
}

/// A file in the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundFile {
    /// Its name.
    pub name: String,
    /// When it was written, in Unix milliseconds.
    pub written: Millis,
    /// How many bytes it has. After an empty battery, a file can be there under its name and be shorter than it was.
    pub bytes: u64,
}

/// A genome in the store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundGenome {
    /// What it's known by.
    pub fingerprint: String,
    /// The color beside it.
    pub color: Option<Color>,
}

/// What the only drawing thread is busy with.
#[derive(Debug)]
enum Job {
    Picture(Picture),
    Color(Fingerprint),
}

/// Something that isn't there and could be made.
struct Need {
    fonso: FonsoId,
    facts: Arc<Facts>,
    version: u32,
    /// The picture. `None` if only the color is missing.
    picture: Option<Picture>,
    has_no_color: bool,
}

/// Decides which picture is fetched and drawn next, and which one a row names. See the [crate] for how it's used.
#[derive(Debug)]
pub struct Pictures {
    turn: Turn,
    kinds: HashMap<String, Vec<u32>>,
    sizes: Sizes,
    in_front: bool,
    folder: Folder,
    genomes: Genomes,
    faces: Faces,
    fetch: Fetch,
    job: Option<Job>,
    /// The store is reading this one.
    reading: Option<Fingerprint>,
    /// The library has refused these, and would again.
    cannot_be_drawn: HashSet<Picture>,
    /// The library has refused the colors of these.
    without_color: HashSet<Fingerprint>,
    /// How often each file has vanished since the app came to the front.
    vanished: HashMap<Picture, u32>,
    /// A picture couldn't be written, and nothing has happened since that makes another try worth it.
    storage_refuses: bool,
    /// The rows with these have to be looked at.
    changed: HashSet<Fingerprint>,
}

impl Pictures {
    /// Begins with what the folder and the store hold. No computer counts as answering before the first
    /// [`Answers`](Event::Answers).
    pub fn start(found: Found, now: Now) -> (Self, Vec<Action>) {
        let mut pictures = Self {
            turn: Turn::new(now),
            kinds: (found.kinds.into_iter())
                .map(|kind| (kind.name, kind.versions))
                .collect(),
            sizes: found.sizes,
            in_front: found.in_front,
            folder: Folder::default(),
            genomes: Genomes::default(),
            faces: Faces::default(),
            fetch: Fetch::default(),
            job: None,
            reading: None,
            cannot_be_drawn: HashSet::new(),
            without_color: HashSet::new(),
            vanished: HashMap::new(),
            storage_refuses: false,
            changed: HashSet::new(),
        };
        let mut strange = Vec::new();
        for file in found.files {
            let picture = Picture::from_name(&file.name);
            match picture.filter(|picture| picture.shape.bytes() == file.bytes) {
                Some(picture) => pictures.folder.insert(&picture, file.written),
                // Half a picture from an app that was ended while it wrote.
                None => strange.push(file.name.into()),
            }
        }
        if !strange.is_empty() {
            pictures.turn.act(Action::DeleteFiles(strange));
        }
        for genome in found.genomes {
            let fingerprint = genome.fingerprint.into();
            pictures.genomes.found(fingerprint, genome.color);
        }
        pictures.settle();
        let actions = std::mem::take(&mut pictures.turn.actions);
        (pictures, actions)
    }

    /// Takes one event and says what to do now.
    ///
    /// `now` is the time at which the event is handled, not the time at which it happened. A steady time earlier than the
    /// last one counts as the last one.
    pub fn handle(&mut self, event: Event, now: Now) -> Vec<Action> {
        self.turn.now = Now {
            steady: self.turn.now.steady.max(now.steady),
            real: now.real,
        };
        self.turn.wake = None;
        self.turn.is_tick = event == Event::Tick;
        self.take(event);
        self.settle();
        std::mem::take(&mut self.turn.actions)
    }

    /// When [`Event::Tick`] is to be sent, on the steady clock, unless something else happens before. `None` if there is
    /// nothing to wait for. Every call of [`handle`](Self::handle) can change it.
    pub fn wake_at(&self) -> Option<Millis> {
        self.turn.wake
    }

    /// Whether `file` is the name of a finished picture that counts as being there.
    pub fn has(&self, file: &str) -> bool {
        Picture::from_name(file).is_some_and(|picture| self.folder.has(&picture))
    }

    /// How often the face of a row was worked out since the start. For tests, which count the work.
    #[doc(hidden)]
    pub fn faces_worked_out(&self) -> u64 {
        self.faces.worked_out
    }

    fn take(&mut self, event: Event) {
        match event {
            Event::Wants(wants) => self.wants(wants),
            Event::Sizes(sizes) => {
                if sizes != self.sizes {
                    let before = self.wanted_pictures();
                    self.sizes = sizes;
                    self.is_something_new_wanted(&before);
                    let (faces, around, turn) = self.faces();
                    faces.refresh_all(&around, turn);
                }
            }

            Event::Answers(computer) => self.fetch.answers(computer),
            Event::Silent(computer) => self.fetch.silent(&computer),
            Event::NamesChanged(computer) => self.fetch.names_changed(&computer),
            Event::Looked(look, body) => self.looked(look, body),

            Event::Made(fingerprint, genome) => {
                if is_fingerprint(&fingerprint) {
                    self.genomes.fetched(fingerprint, genome, &mut self.turn);
                }
            }
            Event::GenomeRead(fingerprint, genome) => {
                if self
                    .reading
                    .take_if(|reading| *reading == fingerprint)
                    .is_some()
                {
                    self.genomes.read(fingerprint, genome);
                }
            }
            Event::GenomeKept(fingerprint, is_there) => self.genomes.kept(fingerprint, is_there),

            Event::Drawn(file, end) => self.drawn(&file, end),
            Event::ColorFound(fingerprint, color) => {
                let is_it =
                    |job: &mut Job| matches!(job, Job::Color(asked) if *asked == fingerprint);
                if self.job.take_if(is_it).is_none() {
                    return;
                }
                match color {
                    Some(color) => self.colored(&fingerprint, color),
                    None => {
                        self.without_color.insert(fingerprint);
                    }
                }
            }
            Event::FileGone(file) => {
                let Some(picture) = Picture::from_name(&file) else {
                    return;
                };
                // A second report about the same loss counts for nothing.
                if self.folder.remove(&picture) {
                    self.changed.insert(Arc::clone(&picture.fingerprint));
                    *self.vanished.entry(picture).or_default() += 1;
                }
            }

            Event::Clear => {
                let needed = self.needed();
                let gone = self.folder.clear(&needed);
                self.are_gone(gone);
                self.genomes.clear();
            }

            Event::Front => {
                self.in_front = true;
                self.storage_refuses = false;
                self.vanished.clear();
            }
            Event::Back => {
                self.in_front = false;
                self.tidy();
            }
            Event::Tick => {}
        }
    }

    fn wants(&mut self, wants: Vec<Want>) {
        if self.faces.is(&wants) {
            return;
        }
        let before = self.wanted_pictures();
        // Those that nobody needs any more grow old from now on.
        for picture in &self.faces.needed(&self.sizes) {
            self.folder.touch(picture, self.turn.now.real);
        }
        for want in self.faces.to_make() {
            self.genomes.touch(&want.picture.fingerprint);
        }
        let (faces, around, turn) = self.faces();
        faces.take(wants, &around, turn);
        self.is_something_new_wanted(&before);
    }

    /// The right pictures of all wants that something is done for.
    fn wanted_pictures(&self) -> HashSet<Picture> {
        (self.faces.to_make())
            .map(|want| right(want, &self.sizes))
            .collect()
    }

    /// The person looks at something else, so perhaps there's room on the storage again. Without that, every event would
    /// lead to a drawing that goes nowhere.
    fn is_something_new_wanted(&mut self, before: &HashSet<Picture>) {
        if self.storage_refuses {
            let now = self.wanted_pictures();
            self.storage_refuses =
                !(now.iter()).any(|picture| !before.contains(picture) && !self.folder.has(picture));
        }
    }

    fn looked(&mut self, look: LookId, body: Option<Body>) {
        let Some(call) = self.fetch.takes(look) else {
            return;
        };
        let Some(said) = body.and_then(|body| reply::read(&body.0, &call.asked)) else {
            return self.fetch.failed(&call.computer, &self.turn);
        };
        self.fetch.succeeded(&call.computer);
        for (asked, said) in call.asked.iter().zip(said) {
            match said {
                Said::This(genome) => {
                    let fingerprint = Arc::clone(&asked.picture.fingerprint);
                    self.genomes.fetched(fingerprint, genome, &mut self.turn);
                }
                Said::Another {
                    fingerprint,
                    kind,
                    version,
                    genome,
                } => {
                    self.fetch.disagrees(&call, asked);
                    // The names will soon say the same.
                    if self.version(&kind, version).is_some() {
                        self.genomes.fetched(fingerprint, genome, &mut self.turn);
                    }
                }
                Said::None => self.fetch.disagrees(&call, asked),
                Said::Broken => (self.fetch).is_broken(&call.computer, asked, &self.turn),
            }
        }
    }

    fn drawn(&mut self, file: &FileName, end: Drawn) {
        let is_it =
            |job: &mut Job| matches!(job, Job::Picture(picture) if *picture.name() == **file);
        let Some(Job::Picture(picture)) = self.job.take_if(is_it) else {
            return;
        };
        let color = match end {
            Drawn::Written { color } => {
                self.folder.insert(&picture, self.turn.now.real);
                self.changed.insert(Arc::clone(&picture.fingerprint));
                color
            }
            Drawn::NotWritten { color } => {
                self.storage_refuses = true;
                color
            }
            Drawn::CannotBeDrawn => {
                self.cannot_be_drawn.insert(picture);
                return;
            }
        };
        if let Some(color) = color {
            self.colored(&picture.fingerprint, color);
        }
    }

    fn colored(&mut self, fingerprint: &Fingerprint, color: Color) {
        if self.genomes.colored(fingerprint, color, &mut self.turn) {
            self.changed.insert(Arc::clone(fingerprint));
        }
    }

    /// Deletes the files that may go. The rows hear of it first.
    fn tidy(&mut self) {
        let needed = self.needed();
        let gone = self.folder.tidy(&needed, &self.sizes, self.turn.now.real);
        self.are_gone(gone);
    }

    /// The files that a row shows or needs, and the one that is just being drawn.
    fn needed(&self) -> HashSet<Picture> {
        let mut needed = self.faces.needed(&self.sizes);
        if let Some(Job::Picture(picture)) = &self.job {
            needed.insert(picture.clone());
        }
        needed
    }

    /// Has these files deleted, which the folder doesn't count any more.
    fn are_gone(&mut self, gone: Vec<Picture>) {
        if gone.is_empty() {
            return;
        }
        let fingerprints = gone.iter().map(|picture| Arc::clone(&picture.fingerprint));
        self.changed.extend(fingerprints);
        self.refresh();
        let names = gone.iter().map(Picture::name).collect();
        self.turn.act(Action::DeleteFiles(names));
    }

    /// The rows, and everything that their faces depend on.
    fn faces(&mut self) -> (&mut Faces, Around<'_>, &mut Turn) {
        let around = Around {
            folder: &self.folder,
            colors: &self.genomes.colors,
            sizes: &self.sizes,
        };
        (&mut self.faces, around, &mut self.turn)
    }

    fn refresh(&mut self) {
        let changed = std::mem::take(&mut self.changed);
        if !changed.is_empty() {
            let (faces, around, turn) = self.faces();
            faces.refresh(&changed, &around, turn);
        }
    }

    /// The version as the library takes it, if it can draw this.
    fn version(&self, kind: &str, version: Option<i64>) -> Option<u32> {
        let version = u32::try_from(version?).ok()?;
        let versions = self.kinds.get(kind)?;
        versions.contains(&version).then_some(version)
    }

    /// Everything that is missing and could be made, in the order of the wants.
    fn needs(&self) -> Vec<Need> {
        let needs = self.faces.to_make().filter_map(|want| {
            let facts = &want.picture;
            let version = self.version(&facts.kind, facts.version)?;
            if !is_fingerprint(&facts.fingerprint) {
                return None;
            }
            let picture = right(want, &self.sizes);
            let is_missing = !self.folder.has(&picture)
                && !self.cannot_be_drawn.contains(&picture)
                && (1..=EDGE).contains(&picture.shape.pixels)
                && (self.vanished.get(&picture)).is_none_or(|times| *times <= MADE_AGAIN);
            // The end of a drawing brings the color, too.
            let has_no_color = !self.genomes.colors.contains_key(&facts.fingerprint)
                && !self.without_color.contains(&facts.fingerprint);
            (is_missing || has_no_color).then(|| Need {
                fonso: want.fonso.clone(),
                facts: Arc::clone(facts),
                version,
                picture: is_missing.then_some(picture),
                has_no_color,
            })
        });
        needs.collect()
    }

    /// Looks at everything and does what is due. A second look at the same moment finds nothing.
    fn settle(&mut self) {
        self.refresh();
        self.fetch.end_what_is_lost(&mut self.turn);
        let wanted = (self.faces.to_make()).map(|want| &want.picture.fingerprint);
        self.genomes.tidy(wanted, &mut self.turn);

        let needs = self.needs();
        // In the back nothing is begun. What is on its way still comes in.
        if self.in_front && !self.storage_refuses {
            self.draw(&needs);
            let missing = (needs.iter())
                .filter(|need| !self.genomes.has(&need.facts.fingerprint))
                .map(|need| (&need.fonso, &need.facts));
            self.fetch.ask(missing, &mut self.turn);
        }
        let needed = needs.iter().map(|need| &*need.facts.fingerprint);
        self.genomes.let_go(&needed.collect());
    }

    /// Gives the drawing thread its next work, if it has none. What is still on its way from a computer holds up nothing
    /// that is here.
    fn draw(&mut self, needs: &[Need]) {
        if self.job.is_some() || self.reading.is_some() {
            return;
        }
        let first = needs
            .iter()
            .find(|need| self.genomes.has(&need.facts.fingerprint));
        let Some(need) = first else {
            return;
        };
        let fingerprint = &need.facts.fingerprint;
        if let Some(genome) = self.genomes.in_memory(fingerprint) {
            let (job, action) = need.job(genome.clone());
            self.job = Some(job);
            self.turn.act(action);
        } else {
            self.reading = Some(Arc::clone(fingerprint));
            self.turn.act(Action::ReadGenome(Arc::clone(fingerprint)));
        }
    }
}

impl Need {
    fn job(&self, genome: Genome) -> (Job, Action) {
        let facts = &self.facts;
        let kind = Arc::clone(&facts.kind);
        let version = self.version;
        match &self.picture {
            Some(picture) => {
                let drawing = Drawing {
                    file: picture.name(),
                    genome,
                    kind,
                    version,
                    mood: picture.shape.mood,
                    pixels: picture.shape.pixels,
                    shadow: picture.shape.shadow,
                    with_color: self.has_no_color,
                };
                (Job::Picture(picture.clone()), Action::Draw(drawing))
            }
            None => {
                let fingerprint = Arc::clone(&facts.fingerprint);
                let action = Action::FindColor {
                    fingerprint: Arc::clone(&fingerprint),
                    genome,
                    kind,
                    version,
                };
                (Job::Color(fingerprint), action)
            }
        }
    }
}
