//! A small world around the crate: computers, a store, a folder, the drawing thread and the rows on the screen. After
//! every event it looks whether the promises hold.
//!
//! It works out by itself what each row should show, from the folder as it is. Nothing here asks the crate.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use phone_merge::{ComputerKey, FonsoId, Millis};
use phone_pictures::{
    Action, Body, Color, Drawing, Drawn, Effort, Event, Face, Found, FoundFile, FoundGenome,
    LookId, Pictures, Sizes, Use, Want,
};
use phone_views::{Mood, Now};
use serde_json::Value;

use crate::support::{Look, REAL, Random, computer, fonso, kinds, name, sizes};

/// What a computer makes of a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Good,
    /// No answer, or a refusal.
    Nothing,
    /// A body that isn't an answer.
    Nonsense,
    /// The first row can't be read.
    OneBroken,
}

/// The length of the file with this name when it's whole.
fn bytes_of(name: &str) -> u64 {
    let pixels = name.split('-').nth(2).expect("the size");
    let pixels: u64 = pixels.parse().expect("a number");
    8 + 4 * pixels * pixels
}

/// How the caller works out the colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colors {
    /// Along with each picture.
    Along,
    /// Now and then it leaves it out.
    MostlyAlong,
    /// The library finds none.
    Refused,
}

pub struct Computer {
    pub answers: bool,
    /// The pictures of the Fonsos, as this computer has them now.
    has: Vec<Option<Look>>,
    /// The same, as it has said it last.
    names: Vec<Option<Look>>,
    has_news: bool,
    pub fate: Fate,
}

/// Something that ends later.
#[derive(Clone, Debug)]
enum Going {
    Look {
        look: LookId,
        computer: ComputerKey,
        asked: Vec<FonsoId>,
        until: Millis,
        /// The computer has sent other names since.
        is_old: bool,
    },
    Read(String),
    Kept(String, bool),
    Draw(Drawing),
    Color(String),
    Gone(String),
}

/// What has been done since the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub calls: usize,
    pub drawings: usize,
    pub colors: usize,
    pub reads: usize,
    pub shows: usize,
    pub deleted: usize,
}

pub struct World {
    pub pictures: Pictures,
    pub random: Random,
    pub now: Millis,
    pub real: Millis,
    pub sizes: Sizes,
    pub in_front: bool,

    pub computers: Vec<Computer>,
    pub moods: Vec<Mood>,
    /// The Fonso in the middle of the dock, and how many to each side are made.
    pub middle: usize,
    pub around: usize,
    /// What an open page and the bell want.
    pub page: Vec<(usize, Use)>,
    pub wants: Vec<Want>,

    /// The files with the moment of their writing.
    pub folder: BTreeMap<String, Millis>,
    /// Files that Android has deleted and that nobody has missed yet.
    lost: BTreeSet<String>,
    pub store: BTreeMap<String, Option<Color>>,
    pub storage_is_full: bool,
    going: Vec<Going>,
    pub colors: Colors,

    pub rows: HashMap<(FonsoId, Use), Face>,
    /// The picture that each Fonso has really shown last.
    had: HashMap<FonsoId, String>,
    /// The colors that the crate was told.
    told: HashMap<String, Color>,
    /// Who has said to have another picture than the wanted one, since it has sent its names.
    disagree: BTreeSet<(ComputerKey, FonsoId, String)>,
    pub work: Work,
}

impl World {
    /// A world whose pictures can all be drawn, and that waits for its first event. The dock stands in the middle.
    pub fn good(computers: usize, fonsos: usize) -> Self {
        let mut world = Self::new(computers, Look::good().take(fonsos).collect(), 1);
        world.colors = Colors::Along;
        world.middle = fonsos / 2;
        world
    }

    /// Each Fonso has one of these pictures, on every computer.
    pub fn new(computers: usize, looks: Vec<Look>, seed: u64) -> Self {
        let fonsos = looks.len();
        let looks: Vec<_> = looks.into_iter().map(Some).collect();
        let one = || Computer {
            answers: false,
            has: looks.clone(),
            names: looks.clone(),
            has_news: false,
            fate: Fate::Good,
        };
        let sizes = sizes(2.0);
        let found = Found {
            files: Vec::new(),
            genomes: Vec::new(),
            kinds: kinds(),
            sizes,
            in_front: true,
        };
        let now = Now {
            steady: 0,
            real: REAL,
        };
        let (pictures, actions) = Pictures::start(found, now);
        assert_eq!(actions, []);
        Self {
            pictures,
            random: Random::new(seed),
            now: 0,
            real: REAL,
            sizes,
            in_front: true,
            computers: (0..computers).map(|_| one()).collect(),
            moods: vec![Mood::Neutral; fonsos],
            middle: 0,
            around: 30,
            page: Vec::new(),
            wants: Vec::new(),
            folder: BTreeMap::new(),
            lost: BTreeSet::new(),
            store: BTreeMap::new(),
            storage_is_full: false,
            going: Vec::new(),
            colors: Colors::MostlyAlong,
            rows: HashMap::new(),
            had: HashMap::new(),
            told: HashMap::new(),
            disagree: BTreeSet::new(),
            work: Work::default(),
        }
    }

    pub fn fonsos(&self) -> usize {
        self.moods.len()
    }

    // The things that happen

    pub fn event(&mut self, event: Event) {
        let before = self.rows.clone();
        let now = Now {
            steady: self.now,
            real: self.real,
        };
        let actions = self.pictures.handle(event, now);
        self.does(actions, &before);
    }

    fn does(&mut self, actions: Vec<Action>, before: &HashMap<(FonsoId, Use), Face>) {
        for action in actions {
            self.act(action);
        }
        self.miss_the_lost();
        self.look_whether_it_holds(before);
    }

    pub fn up(&mut self, number: usize) {
        self.is_over(&computer(number));
        self.computers[number].answers = true;
        self.event(Event::Answers(computer(number)));
    }

    pub fn down(&mut self, number: usize) {
        self.computers[number].answers = false;
        self.is_over(&computer(number));
        self.event(Event::Silent(computer(number)));
    }

    /// What was asked in a session ends with it, sometimes with a report.
    fn is_over(&mut self, key: &ComputerKey) {
        self.going.retain(|going| match going {
            Going::Look { computer, .. } => computer != key,
            _ => true,
        });
    }

    /// A Fonso gets another picture on this computer. The phone hears of it with the next [`names`](Self::names).
    pub fn paint(&mut self, number: usize, fonso: usize, look: Option<Look>) {
        let one = &mut self.computers[number];
        one.has_news |= one.has[fonso] != look;
        one.has[fonso] = look;
    }

    /// One computer learns everything from another one.
    pub fn agree(&mut self, number: usize, with: usize) {
        for fonso in 0..self.fonsos() {
            let look = self.computers[with].has[fonso];
            self.paint(number, fonso, look);
        }
    }

    /// The computer says which pictures its Fonsos have.
    pub fn names(&mut self, number: usize) {
        let one = &mut self.computers[number];
        if !std::mem::take(&mut one.has_news) {
            return;
        }
        one.names = one.has.clone();
        let key = computer(number);
        self.disagree.retain(|(computer, ..)| *computer != key);
        for going in &mut self.going {
            if let Going::Look {
                computer, is_old, ..
            } = going
            {
                *is_old |= *computer == key;
            }
        }
        self.want();
        self.event(Event::NamesChanged(key));
    }

    /// All rows, as they are now.
    pub fn want(&mut self) {
        let mut wants = Vec::new();
        let mut add = |fonso_number: usize, place, effort| {
            let named = |one: &Computer| one.names[fonso_number];
            let Some(look) = self.computers.iter().find_map(named) else {
                return;
            };
            let having: Vec<_> = (0..self.computers.len())
                .filter(|one| named(&self.computers[*one]) == Some(look))
                .map(computer)
                .collect();
            wants.push(Want {
                fonso: fonso(fonso_number),
                place,
                picture: look.picture(&having),
                mood: self.moods[fonso_number],
                effort,
            });
        };
        for (number, place) in &self.page {
            add(*number, *place, Effort::Make);
        }
        let count = self.moods.len();
        let near = |number: &usize| number.abs_diff(self.middle) <= self.around;
        let mut dock: Vec<usize> = (0..count).filter(near).collect();
        dock.sort_by_key(|number| number.abs_diff(self.middle));
        for number in dock {
            add(number, Use::Dock, Effort::Make);
        }
        for number in (0..count).filter(|number| !near(number)) {
            add(number, Use::Dock, Effort::IfThere);
        }
        self.wants = wants;
        self.want_the_same();
    }

    pub fn want_the_same(&mut self) {
        self.event(Event::Wants(self.wants.clone()));
    }

    pub fn change_sizes(&mut self, sizes: Sizes) {
        self.sizes = sizes;
        self.event(Event::Sizes(sizes));
    }

    pub fn front(&mut self) {
        self.in_front = true;
        self.event(Event::Front);
    }

    /// The person clears the pictures. The storage deletes what they are drawn from.
    pub fn clear(&mut self) {
        self.store.clear();
        self.event(Event::Clear);
    }

    pub fn back(&mut self) {
        self.in_front = false;
        self.event(Event::Back);
    }

    /// Android deletes a file. Whoever wants to show it finds out.
    pub fn lose(&mut self, name: &str) {
        if self.folder.remove(name).is_some() {
            self.lost.insert(name.to_owned());
        }
        self.miss_the_lost();
    }

    fn miss_the_lost(&mut self) {
        for face in self.rows.values() {
            let Some(name) = face
                .file
                .as_deref()
                .filter(|name| self.lost.contains(*name))
            else {
                continue;
            };
            let is_known = |going: &Going| matches!(going, Going::Gone(gone) if gone == name);
            if !self.going.iter().any(is_known) {
                self.going.push(Going::Gone(name.to_owned()));
            }
        }
    }

    /// The app ends and begins anew.
    pub fn start_anew(&mut self) {
        self.going.clear();
        self.lost.clear();
        self.rows.clear();
        self.had.clear();
        self.disagree.clear();
        self.in_front = true;
        let mut files: Vec<_> = (self.folder.iter())
            .map(|(name, written)| FoundFile {
                name: name.clone(),
                written: *written,
                bytes: bytes_of(name),
            })
            .collect();
        // The thread was just writing.
        let half = "00000001-neutral-88.new";
        files.push(FoundFile {
            name: half.into(),
            written: self.real,
            bytes: bytes_of("00000001-neutral-88"),
        });
        // The battery was empty before the phone had written all of it.
        let short = "00000001-sleepy-7";
        files.push(FoundFile {
            name: short.into(),
            written: self.real,
            bytes: 100,
        });
        let genomes = self.store.iter().map(|(fingerprint, color)| FoundGenome {
            fingerprint: fingerprint.clone(),
            color: *color,
        });
        self.told = (self.store.iter())
            .filter_map(|(fingerprint, color)| Some((fingerprint.clone(), (*color)?)))
            .collect();
        let found = Found {
            files,
            genomes: genomes.collect(),
            kinds: kinds(),
            sizes: self.sizes,
            in_front: true,
        };
        let now = Now {
            steady: self.now,
            real: self.real,
        };
        let (pictures, actions) = Pictures::start(found, now);
        assert_eq!(
            actions,
            [Action::DeleteFiles(vec![half.into(), short.into()])]
        );
        self.pictures = pictures;
        // The rows from the disk come before any computer.
        self.want();
        for number in 0..self.computers.len() {
            if self.computers[number].answers {
                self.up(number);
            }
        }
    }

    // What the crate says

    fn act(&mut self, action: Action) {
        match action {
            Action::Show { fonso, place, face } => {
                self.work.shows += 1;
                let shown = self.rows.insert((fonso, place), face.clone());
                assert_ne!(shown.unwrap_or_default(), face, "nothing has changed");
            }
            Action::Look {
                look,
                computer: key,
                call,
                time,
            } => {
                self.work.calls += 1;
                assert!(self.in_front && time > 0);
                assert_eq!(
                    (call.service, call.operation),
                    ("entorhinal", "agent.avatar_read")
                );
                let params: Value = serde_json::from_str(&call.params).expect("JSON");
                let ids = params["agentIds"].as_array().expect("a list");
                let asked: Vec<FonsoId> =
                    (ids.iter()).map(|id| id.as_str().unwrap().into()).collect();
                let distinct: BTreeSet<_> = asked.iter().collect();
                assert!((1..=4).contains(&asked.len()) && distinct.len() == asked.len());

                let number = (0..self.computers.len()).find(|one| computer(*one) == key);
                assert!(self.computers[number.expect("a paired one")].answers);
                let is_busy = |going: &Going| matches!(going, Going::Look { computer, .. } if *computer == key);
                assert!(!self.going.iter().any(is_busy), "one call at a time");
                for fonso in &asked {
                    let is_new = (self.wants.iter())
                        .filter(|want| want.fonso == *fonso && want.effort == Effort::Make)
                        .any(|want| {
                            let fingerprint = want.picture.fingerprint.to_string();
                            let asks = (key.clone(), fonso.clone(), fingerprint);
                            want.picture.computers.contains(&key) && !self.disagree.contains(&asks)
                        });
                    assert!(is_new, "nobody wants it, or it was asked before");
                }
                self.going.push(Going::Look {
                    look,
                    computer: key,
                    asked,
                    until: self.now + time,
                    is_old: false,
                });
            }
            Action::ReadGenome(fingerprint) => {
                self.work.reads += 1;
                assert!(self.in_front);
                self.going.push(Going::Read(fingerprint.to_string()));
            }
            Action::KeepGenome(fingerprint, genome) => {
                assert_eq!(genome, Look::of(&fingerprint).genome());
                let fingerprint = fingerprint.to_string();
                if !self.storage_is_full {
                    self.store.insert(fingerprint.clone(), None);
                }
                (self.going).push(Going::Kept(fingerprint, !self.storage_is_full));
            }
            Action::KeepColor(fingerprint, color) => {
                assert_eq!(color, Look::of(&fingerprint).color());
                if let Some(kept) = self.store.get_mut(&*fingerprint) {
                    *kept = Some(color);
                }
            }
            Action::DeleteGenome(fingerprint) => {
                assert!(self.store.remove(&*fingerprint).is_some());
            }
            Action::Draw(drawing) => {
                self.work.drawings += 1;
                let look = Look::of(drawing.file.split('-').next().unwrap());
                self.draws(look, &drawing.genome, &drawing.kind, drawing.version);
                assert!(!self.is_believed(&drawing.file), "it's there already");
                let is_wanted = |want: &Want| {
                    want.effort == Effort::Make
                        && *want.picture.fingerprint == *look.fingerprint()
                        && want.mood == drawing.mood
                        && self.sizes.of(want.place) == drawing.pixels
                        && drawing.shadow
                        && name(look, want.mood, want.place, &self.sizes) == *drawing.file
                };
                assert!(self.wants.iter().any(is_wanted), "{drawing:?}");
                let is_told = self.told.contains_key(&look.fingerprint());
                assert!(!(is_told && drawing.with_color), "it's known already");
                assert!(is_told || drawing.with_color || self.colors == Colors::Refused);
                self.going.push(Going::Draw(drawing));
            }
            Action::FindColor {
                fingerprint,
                genome,
                kind,
                version,
            } => {
                self.work.colors += 1;
                self.draws(Look::of(&fingerprint), &genome, &kind, version);
                assert!(!self.told.contains_key(&*fingerprint));
                self.going.push(Going::Color(fingerprint.to_string()));
            }
            Action::DeleteFiles(names) => {
                for name in names {
                    self.work.deleted += 1;
                    let is_out = |face: &Face| face.file.as_ref() == Some(&name);
                    assert!(!self.rows.values().any(is_out), "a row still names it");
                    let was_there = self.folder.remove(&*name).is_some();
                    assert!(was_there | self.lost.remove(&*name));
                }
            }
        }
    }

    fn draws(&self, look: Look, genome: &[u8], kind: &str, version: u32) {
        assert!(self.in_front && look.can_be_drawn());
        assert_eq!((genome, kind), (&*look.genome(), look.kind()));
        assert_eq!(Some(i64::from(version)), look.version());
        let is_busy =
            (self.going.iter()).any(|going| matches!(going, Going::Draw(_) | Going::Color(_)));
        assert!(!is_busy, "one drawing at a time");
    }

    pub fn is_idle(&self) -> bool {
        self.going.is_empty()
    }

    /// Something that was begun ends now, whichever it is.
    pub fn one_ends(&mut self) {
        if !self.going.is_empty() {
            let which = self.random.below(self.going.len());
            let going = self.going.remove(which);
            self.ends(going);
        }
    }

    /// The drawing thread is ready. Gives the name of the file.
    pub fn the_drawing_ends(&mut self) -> String {
        let file = self.draws_now().expect("it draws");
        let is_drawing = |going: &Going| matches!(going, Going::Draw(_));
        let place = self.going.iter().position(is_drawing);
        let going = self.going.remove(place.expect("it was just there"));
        self.ends(going);
        file
    }

    /// Everything that was begun ends, and what that leads to, until nothing is on its way.
    pub fn all_ends(&mut self) {
        for _ in 0..100_000 {
            if self.going.is_empty() {
                return;
            }
            let going = self.going.remove(0);
            self.ends(going);
        }
        panic!("it never ends");
    }

    fn ends(&mut self, going: Going) {
        match going {
            Going::Look {
                look,
                computer: key,
                asked,
                is_old,
                ..
            } => {
                let known = self.disagree.clone();
                let body = self.answer(&key, &asked);
                if is_old {
                    self.disagree = known;
                }
                self.event(Event::Looked(look, body));
            }
            Going::Read(fingerprint) => {
                let genome = (self.store.contains_key(&fingerprint))
                    .then(|| Look::of(&fingerprint).genome());
                self.event(Event::GenomeRead(fingerprint.into(), genome));
            }
            Going::Kept(fingerprint, is_there) => {
                self.event(Event::GenomeKept(fingerprint.into(), is_there));
            }
            Going::Draw(drawing) => {
                let look = Look::of(drawing.file.split('-').next().unwrap());
                let has_color = match self.colors {
                    Colors::Along => true,
                    Colors::MostlyAlong => !self.random.once_in(5),
                    Colors::Refused => false,
                };
                let color = has_color.then(|| look.color());
                let end = if look.panics(drawing.mood) {
                    Drawn::CannotBeDrawn
                } else if self.storage_is_full {
                    Drawn::NotWritten { color }
                } else {
                    self.folder.insert(drawing.file.to_string(), self.real);
                    Drawn::Written { color }
                };
                if let Drawn::Written { color: Some(color) }
                | Drawn::NotWritten { color: Some(color) } = end
                {
                    self.told.insert(look.fingerprint(), color);
                }
                self.event(Event::Drawn(drawing.file, end));
            }
            Going::Color(fingerprint) => {
                let color = Look::of(&fingerprint).color();
                let color = (self.colors != Colors::Refused).then_some(color);
                if let Some(color) = color {
                    self.told.insert(fingerprint.clone(), color);
                }
                self.event(Event::ColorFound(fingerprint.into(), color));
            }
            Going::Gone(name) => {
                self.lost.remove(&name);
                self.event(Event::FileGone(name.into()));
            }
        }
    }

    fn answer(&mut self, key: &ComputerKey, asked: &[FonsoId]) -> Option<Body> {
        let number = (0..self.computers.len()).find(|one| computer(*one) == *key)?;
        let one = &self.computers[number];
        match one.fate {
            Fate::Nothing => return None,
            Fate::Nonsense => return Some(Body(b"{\"result\":7}".to_vec())),
            Fate::Good | Fate::OneBroken => {}
        }
        let mut rows = Vec::new();
        for (place, id) in asked.iter().enumerate() {
            let look = (0..self.fonsos())
                .find(|number| fonso(*number) == *id)
                .and_then(|number| one.has[number]);
            if place == 0 && one.fate == Fate::OneBroken {
                rows.push(format!(r#"{{"agentId":"{id}","genome":"xyz"}}"#));
                continue;
            }
            rows.extend(look.map(|look| look.row(id)));
            for want in self.wants.iter().filter(|want| want.fonso == *id) {
                if look.is_none_or(|look| *want.picture.fingerprint != *look.fingerprint()) {
                    let fingerprint = want.picture.fingerprint.to_string();
                    self.disagree.insert((key.clone(), id.clone(), fingerprint));
                }
            }
        }
        let body = format!(r#"{{"result":{{"avatars":[{}]}}}}"#, rows.join(","));
        Some(Body(body.into_bytes()))
    }

    // What is going on, for a test that looks closely

    /// The file that is being drawn.
    pub fn draws_now(&self) -> Option<String> {
        self.going.iter().find_map(|going| match going {
            Going::Draw(drawing) => Some(drawing.file.to_string()),
            _ => None,
        })
    }

    /// The computers that are being asked, and for how many Fonsos.
    pub fn asks_now(&self) -> Vec<(ComputerKey, usize)> {
        let asked = self.going.iter().filter_map(|going| match going {
            Going::Look {
                computer, asked, ..
            } => Some((computer.clone(), asked.len())),
            _ => None,
        });
        asked.collect()
    }

    /// The number of the only call.
    pub fn look_now(&self) -> LookId {
        let look = self.going.iter().find_map(|going| match going {
            Going::Look { look, .. } => Some(*look),
            _ => None,
        });
        look.expect("a call")
    }

    /// The report about a call is lost on the way.
    pub fn loses_a_report(&mut self) {
        let is_look = |going: &Going| matches!(going, Going::Look { .. });
        let place = self.going.iter().position(is_look).expect("a call");
        self.going.remove(place);
    }

    pub fn face(&self, fonso_number: usize, place: Use) -> Face {
        let face = self.rows.get(&(fonso(fonso_number), place));
        face.cloned().unwrap_or_default()
    }

    /// Whether this row shows the picture with this number in this mood and in its own size.
    pub fn shows(&self, fonso_number: usize, place: Use, look: Look, mood: Mood) -> bool {
        let file = self.face(fonso_number, place).file;
        file.is_some_and(|file| *file == *name(look, mood, place, &self.sizes))
    }

    pub fn look(&self, fonso_number: usize) -> Look {
        self.computers[0].has[fonso_number].expect("it has one")
    }

    // The time

    /// Lets the time go on, with a tick whenever the crate has asked for one. A call that isn't answered in its time ends
    /// without an answer.
    pub fn wait(&mut self, span: Millis) {
        let end = self.now + span;
        loop {
            let ends = |going: &Going| match going {
                Going::Look { until, .. } => Some(*until),
                _ => None,
            };
            let late = self.going.iter().filter_map(ends).min();
            let wake = self.pictures.wake_at();
            let next = late.into_iter().chain(wake).min();
            let Some(at) = next.filter(|at| *at <= end) else {
                break;
            };
            let at = at.max(self.now);
            self.real += at - self.now;
            self.now = at;
            if late == Some(at) {
                let place = self.going.iter().position(|going| ends(going) == late);
                if let Going::Look { look, .. } = self.going.remove(place.unwrap()) {
                    self.event(Event::Looked(look, None));
                }
            } else {
                self.event(Event::Tick);
                assert!(self.pictures.wake_at().is_none_or(|next| next > at));
            }
        }
        self.real += end - self.now;
        self.now = end;
    }

    /// Everything works again, everybody agrees, and everything ends. Then everything that is wanted and possible is there,
    /// and nothing moves any more.
    pub fn comes_to_rest(&mut self) {
        self.storage_is_full = false;
        self.front();
        for number in 0..self.computers.len() {
            self.computers[number].fate = Fate::Good;
            self.agree(number, 0);
            self.names(number);
            self.up(number);
        }
        self.all_ends();
        for _ in 0..100 {
            let Some(at) = self.pictures.wake_at() else {
                break;
            };
            self.wait(at - self.now);
            self.all_ends();
        }
        assert_eq!(self.pictures.wake_at(), None);

        for want in self.wants.iter().filter(|want| want.effort == Effort::Make) {
            let look = Look::of(&want.picture.fingerprint);
            let shown = self.rows.get(&(want.fonso.clone(), want.place));
            if !look.can_be_drawn() {
                continue;
            }
            let face = shown.expect("a face");
            if !look.panics(want.mood) {
                let right = name(look, want.mood, want.place, &self.sizes);
                assert_eq!(face.file.as_deref(), Some(&*right));
                assert!(self.folder.contains_key(&right));
            }
            if face
                .file
                .as_ref()
                .is_none_or(|file| file.starts_with(&look.fingerprint()))
            {
                assert_eq!(face.color, Some(look.color()));
            }
        }
        let work = self.work;
        let worked_out = self.pictures.faces_worked_out();
        self.want_the_same();
        self.event(Event::Tick);
        self.event(Event::Front);
        assert_eq!((self.work, self.is_idle()), (work, true), "it moves");
        assert_eq!(self.pictures.faces_worked_out(), worked_out);
        assert_eq!(self.pictures.wake_at(), None);
    }

    // The promises

    /// Whether the file is there, as far as anybody knows.
    fn is_believed(&self, name: &str) -> bool {
        self.folder.contains_key(name) || self.lost.contains(name)
    }

    /// All files of one genome that are there, as far as anybody knows.
    fn believed(&self, fingerprint: &str) -> Vec<&str> {
        let from = fingerprint.to_owned();
        let there = self.folder.range(from.clone()..).map(|(name, _)| name);
        let is_its = |name: &&String| name.starts_with(fingerprint);
        let there = there.take_while(is_its);
        let lost = self.lost.range(from..).take_while(is_its);
        there.chain(lost).map(String::as_str).collect()
    }

    /// How good a file is for a want: 0 is the right one, 1 the same in the size of the dock, 2 another mood, 3 another size.
    fn rank(&self, want: &Want, look: Look, file: &str) -> usize {
        let named = |mood, place| name(look, mood, place, &self.sizes);
        if file == named(want.mood, want.place) {
            0
        } else if file == named(want.mood, Use::Dock) {
            1
        } else if crate::support::MOODS
            .iter()
            .any(|mood| file == named(*mood, want.place) || file == named(*mood, Use::Dock))
        {
            2
        } else {
            3
        }
    }

    fn look_whether_it_holds(&mut self, before: &HashMap<(FonsoId, Use), Face>) {
        self.had
            .retain(|fonso, _| self.wants.iter().any(|want| want.fonso == *fonso));
        let keys: BTreeSet<_> = (self.wants.iter())
            .map(|want| (want.fonso.clone(), want.place))
            .collect();
        assert_eq!(keys.len(), self.wants.len());
        for (key, face) in &self.rows {
            if !keys.contains(key) {
                assert_eq!(*face, Face::default(), "nobody wants it any more");
            }
        }
        for want in &self.wants {
            let key = (want.fonso.clone(), want.place);
            let face = self.rows.get(&key).cloned().unwrap_or_default();
            let look = Look::of(&want.picture.fingerprint);
            if let Some(file) = &face.file {
                assert!(self.is_believed(file), "a row names what isn't there");
            }
            let own = self.believed(&look.fingerprint());
            if let Some(best) = own.iter().map(|file| self.rank(want, look, file)).min() {
                let file = face.file.as_deref().expect("there is something to show");
                assert!(own.contains(&file), "it's of another picture");
                assert_eq!(self.rank(want, look, file), best, "{file} of {own:?}");
            } else if let Some(file) = &face.file {
                // The last face that the Fonso had, on this row or on another one.
                let old = before.get(&key).and_then(|face| face.file.as_ref());
                let had = self.had.get(&want.fonso);
                assert!(old == Some(file) || had.is_some_and(|had| file.starts_with(&**had)));
            } else {
                let old = before.get(&key).and_then(|face| face.file.as_ref());
                assert!(!old.is_some_and(|old| self.is_believed(old)), "face lost");
                let had = self.had.get(&want.fonso);
                assert!(had.is_none_or(|had| self.believed(had).is_empty()));
            }
            let shown = match &face.file {
                Some(file) => file.split('-').next().unwrap().to_owned(),
                None => look.fingerprint(),
            };
            assert_eq!(face.color, self.told.get(&shown).copied(), "{want:?}");
        }
        for want in &self.wants {
            let own = Look::of(&want.picture.fingerprint).fingerprint();
            let face = self.rows.get(&(want.fonso.clone(), want.place));
            let file = face.and_then(|face| face.file.as_ref());
            if file.is_some_and(|file| file.starts_with(&own)) {
                self.had.insert(want.fonso.clone(), own);
            }
        }
    }
}
