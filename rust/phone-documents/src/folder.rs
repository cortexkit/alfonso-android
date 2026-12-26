//! What lies in the folder of documents, where it came from, and what goes when there's too much.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use phone_merge::{ComputerKey, Millis};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::events::{FileName, Note, PictureKey, Video};
use crate::kind::Facts;
use crate::limits::{FOLDER, NOTED};
use crate::reply::is_checksum;

/// Where a document was found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Place {
    pub computer: String,
    pub at: At,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum At {
    File(Arc<str>),
    Artifact {
        id: Arc<str>,
        name: Option<Arc<str>>,
        mime: Option<Arc<str>>,
    },
    /// In a chat, where it's named by its checksum.
    Chat,
}

/// What a file is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum What {
    /// A document as the computer has it.
    Whole(Facts),
    /// A small picture that a computer has made.
    Small {
        size: (u32, u32),
        video: Option<Video>,
    },
}

/// A finished file. This is also what stands in its note.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Entry {
    pub bytes: u64,
    /// When it was opened last, in Unix milliseconds.
    pub opened: Millis,
    /// Every place where it was found. Two computers can have the same document, and it stays as long as one of them is
    /// paired.
    pub places: Vec<Place>,
    pub what: What,
    /// For the list of a page of the web: the names of the files that it lists. **They count as opened whenever the list was,** so
    /// that opening a page writes the note of its list and not one for each of its files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lists: Vec<FileName>,
    /// The moment that the note on the storage has.
    #[serde(skip)]
    noted: Millis,
}

impl Entry {
    pub fn new(bytes: u64, place: Place, what: What) -> Self {
        Self {
            bytes,
            opened: 0,
            places: vec![place],
            what,
            lists: Vec::new(),
            noted: 0,
        }
    }

    fn note(&self) -> Note {
        // It has only texts and numbers, so it can always be written.
        Note(serde_json::to_vec(self).unwrap_or_default())
    }

    fn is_at(&self, place: &Place) -> bool {
        self.places.iter().any(|one| one.is_the_same_as(place))
    }
}

impl Place {
    fn is_the_same_as(&self, other: &Self) -> bool {
        let same = match (&self.at, &other.at) {
            // An artifact keeps its id, but its title can come later.
            (At::Artifact { id, .. }, At::Artifact { id: other, .. }) => id == other,
            (one, other) => one == other,
        };
        same && self.computer == other.computer
    }
}

/// The name of the small picture. It's made of the key by a checksum, because the key comes from outside.
pub(crate) fn small_name(key: &PictureKey) -> FileName {
    let mut sum = Sha256::new();
    match key {
        PictureKey::Checksum(sha256) => sum.update(format!("checksum {sha256}")),
        // Whichever message has sent it, the picture is the same.
        PictureKey::Sent { artifact, .. } => sum.update(format!("artifact {artifact}")),
    }
    format!("{}{SMALL}", hex(&sum.finalize())).into()
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

const SMALL: &str = "-small";
const UNFINISHED: &str = ".part";

/// The name of a file that isn't whole yet. After a start of the app, all of them go.
pub(crate) fn unfinished(number: u64) -> FileName {
    format!("{number}{UNFINISHED}").into()
}

/// All finished files.
#[derive(Debug, Default)]
pub(crate) struct Folder {
    entries: BTreeMap<FileName, Entry>,
    bytes: u64,
    /// The last moment that was given out. The clock of a phone can go backwards, and the order must not.
    latest: Millis,
}

impl Folder {
    /// Takes over what was found at the start. The result is what has to be deleted: what was never finished, what isn't
    /// as long as it was, what has no note, and what belongs to nobody any more.
    pub fn start(
        files: Vec<(String, u64)>,
        notes: Vec<(String, Note)>,
        paired: &HashSet<&ComputerKey>,
    ) -> (Self, Vec<FileName>) {
        let mut folder = Self::default();
        let mut files: BTreeMap<String, u64> = files.into_iter().collect();
        let mut gone = Vec::new();
        for (name, note) in notes {
            let entry = serde_json::from_slice::<Entry>(&note.0).ok();
            let entry = entry.and_then(|mut entry| {
                let is_paired =
                    |place: &Place| paired.iter().any(|key| key.as_str() == place.computer);
                entry.places.retain(is_paired);
                let sum = match entry.what {
                    What::Whole(_) => Some(&*name),
                    What::Small { .. } => name.strip_suffix(SMALL),
                };
                let is_right = sum.is_some_and(is_checksum)
                    && files.get(&name) == Some(&entry.bytes)
                    && !entry.places.is_empty();
                is_right.then_some(entry)
            });
            match entry {
                Some(mut entry) => {
                    files.remove(&name);
                    entry.noted = entry.opened;
                    folder.latest = folder.latest.max(entry.opened);
                    folder.bytes += entry.bytes;
                    folder.entries.insert(name.into(), entry);
                }
                None => {
                    files.remove(&name);
                    gone.push(name.into());
                }
            }
        }
        gone.extend(files.into_keys().map(FileName::from));
        (folder, gone)
    }

    pub fn get(&self, name: &str) -> Option<&Entry> {
        self.entries.get(name)
    }

    /// The document of this checksum.
    pub fn whole(&self, sha256: &str) -> Option<(FileName, Facts)> {
        let (name, entry) = self.entries.get_key_value(sha256)?;
        match entry.what {
            What::Whole(facts) => Some((Arc::clone(name), facts)),
            What::Small { .. } => None,
        }
    }

    /// The version of a file that was loaded last.
    pub fn of_file(&self, computer: &ComputerKey, path: &Arc<str>) -> Option<FileName> {
        let place = Place {
            computer: computer.as_str().to_owned(),
            at: At::File(Arc::clone(path)),
        };
        let found = self.entries.iter().find(|(_, entry)| entry.is_at(&place));
        found.map(|(name, _)| Arc::clone(name))
    }

    /// A finished artifact. It never changes, and its id is the same at every computer.
    pub fn of_artifact(&self, wanted: &str) -> Option<(FileName, &At)> {
        self.entries.iter().find_map(|(name, entry)| {
            let place = entry
                .places
                .iter()
                .find(|place| matches!(&place.at, At::Artifact { id, .. } if **id == *wanted))?;
            matches!(entry.what, What::Whole(_)).then(|| (Arc::clone(name), &place.at))
        })
    }

    fn moment(&mut self, real: Millis) -> Millis {
        self.latest = (self.latest + 1).max(real);
        self.latest
    }

    /// Prepares the note of a file that is about to be written.
    pub fn note(&mut self, entry: &mut Entry, real: Millis) -> Note {
        entry.opened = self.moment(real);
        entry.noted = entry.opened;
        entry.note()
    }

    /// A file is there.
    pub fn insert(&mut self, name: FileName, mut entry: Entry) {
        for place in &entry.places {
            self.forget_place(&name, place);
        }
        if let Some(old) = self.entries.remove(&name) {
            self.bytes -= old.bytes;
            let new = std::mem::replace(&mut entry.places, old.places);
            for place in new {
                if !entry.is_at(&place) {
                    entry.places.push(place);
                }
            }
        }
        self.bytes += entry.bytes;
        self.entries.insert(name, entry);
    }

    /// At this place is another document now, so the old one isn't there any more.
    fn forget_place(&mut self, now: &FileName, place: &Place) {
        if matches!(place.at, At::Chat) {
            return;
        }
        for (name, entry) in &mut self.entries {
            if name != now {
                entry.places.retain(|one| !one.is_the_same_as(place));
            }
        }
    }

    /// A document was opened, at this place. The result is its new note.
    pub fn opened(&mut self, name: &FileName, place: Option<Place>, real: Millis) -> Option<Note> {
        if let Some(place) = &place {
            self.forget_place(name, place);
        }
        let moment = self.moment(real);
        let entry = self.entries.get_mut(name)?;
        let is_new = place.filter(|place| !entry.is_at(place));
        entry.places.extend(is_new);
        entry.opened = moment;
        entry.noted = moment;
        Some(entry.note())
    }

    /// A page of the web has this file. When the page was opened stands in the note of its list, so only a new place is worth a
    /// note. The result is that one.
    pub fn listed(&mut self, name: &FileName, place: Place) -> Option<Note> {
        self.forget_place(name, &place);
        let entry = self.entries.get_mut(name)?;
        if entry.is_at(&place) {
            return None;
        }
        entry.places.push(place);
        entry.noted = entry.opened;
        Some(entry.note())
    }

    /// This is the list of a page of the web, and these are its files. The result is its new note, unless that says it already.
    pub fn lists(&mut self, name: &str, files: Vec<FileName>) -> Option<Note> {
        let entry = self.entries.get_mut(name)?;
        if entry.lists == files {
            return None;
        }
        entry.lists = files;
        entry.noted = entry.opened;
        Some(entry.note())
    }

    /// A picture was shown in a chat. The result is its new note, if that has to be stored.
    pub fn shown(&mut self, name: &FileName, real: Millis) -> Option<Note> {
        let moment = self.moment(real);
        let entry = self.entries.get_mut(name)?;
        entry.opened = moment;
        if moment - entry.noted < NOTED {
            return None;
        }
        entry.noted = moment;
        Some(entry.note())
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let gone = self.entries.remove(name);
        self.bytes -= gone.as_ref().map_or(0, |entry| entry.bytes);
        gone.is_some()
    }

    /// The computer is gone. The result is the new notes of what another computer has, too.
    pub fn unpaired(&mut self, computer: &ComputerKey) -> Vec<(FileName, Note)> {
        let mut notes = Vec::new();
        for (name, entry) in &mut self.entries {
            let before = entry.places.len();
            entry
                .places
                .retain(|place| place.computer != computer.as_str());
            if entry.places.len() < before && !entry.places.is_empty() {
                notes.push((Arc::clone(name), entry.note()));
            }
        }
        notes
    }

    /// Lets go what belongs to nobody, and the longest unopened as long as there's too much. `held` stays in any case,
    /// because somebody looks at it, and `coming` is what will be written soon.
    ///
    /// **The list of a page of the web goes before its files.** A list that is there without them would have the phone say that it
    /// has the page.
    pub fn tidy(&mut self, held: &HashSet<FileName>, coming: u64) -> Vec<FileName> {
        let mut gone: Vec<FileName> = (self.entries.iter())
            .filter(|(name, entry)| entry.places.is_empty() && !held.contains(*name))
            .map(|(name, _)| Arc::clone(name))
            .collect();
        for name in &gone {
            self.remove(name);
        }
        if self.bytes + coming > FOLDER {
            let mut of_a_page: HashMap<&FileName, Millis> = HashMap::new();
            for list in self.entries.values() {
                for file in &list.lists {
                    let opened = of_a_page.entry(file).or_default();
                    *opened = list.opened.max(*opened);
                }
            }
            let mut free: Vec<_> = (self.entries.iter())
                .filter(|(name, _)| !held.contains(*name))
                .map(|(name, entry)| {
                    let with_its_page = of_a_page.get(name).copied().unwrap_or_default();
                    let is_no_list = entry.lists.is_empty();
                    let opened = entry.opened.max(with_its_page);
                    (opened, is_no_list, Arc::clone(name))
                })
                .collect();
            free.sort();
            for (.., name) in free {
                if self.bytes + coming <= FOLDER {
                    break;
                }
                self.remove(&name);
                gone.push(name);
            }
        }
        gone
    }

    /// Lets go everything but what is held. With the list of a page of the web that is held its files stay, too: otherwise the phone would say
    /// that it has the page.
    pub fn clear_but(&mut self, held: &HashSet<FileName>) -> Vec<FileName> {
        let lists = held.iter().filter_map(|name| self.entries.get(name));
        let of_a_page: HashSet<_> = lists.flat_map(|list| list.lists.iter().cloned()).collect();
        let stays = |name: &FileName| held.contains(name) || of_a_page.contains(name);
        // A list goes before its files, as in `tidy`: the app can end in between.
        let mut gone: Vec<_> = (self.entries.iter())
            .filter(|(name, _)| !stays(name))
            .map(|(name, entry)| (entry.lists.is_empty(), Arc::clone(name)))
            .collect();
        gone.sort();
        let gone: Vec<_> = gone.into_iter().map(|(_, name)| name).collect();
        for name in &gone {
            self.remove(name);
        }
        gone
    }

    /// Whether [`tidy`](Self::tidy) has anything to do, so that nobody has to gather what is held otherwise.
    pub fn is_untidy(&self, coming: u64) -> bool {
        self.bytes + coming > FOLDER || self.entries.values().any(|entry| entry.places.is_empty())
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.bytes = 0;
    }
}
