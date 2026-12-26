//! The photos that go with an answer or with a question back: which ones may be there, and what becomes of them.
//!
//! The page holds them as it holds words. They stand beside their field until they are recorded, and what was sent stands still
//! until it's known what became of it. **The next tap sends exactly the photos that the page shows, in their order.** When they
//! can't go, nothing goes.

use std::{collections::BTreeMap, fmt};

use serde::{Deserialize, Serialize};

use crate::{
    events::TapId,
    machine::Question,
    page::{Armed, HowFar, NoPhoto, NotYet, PhotoProblem, PhotoRow, Photos, What},
};

/// So many photos can go with one answer or one question back.
const MOST: usize = 4;

/// The largest photo that a computer takes, in bytes.
const LARGEST: u64 = 20 * 1024 * 1024;

/// The kinds of photos that a computer takes.
const KINDS: [&str; 4] = ["image/png", "image/jpeg", "image/webp", "image/gif"];

/// The field that a photo stands beside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhotosOf {
    /// The answer, whatever kind of question it is.
    Answer,
    /// The question back.
    Back,
}

impl PhotosOf {
    /// The tap that sends them.
    fn tap(self) -> What {
        match self {
            Self::Answer => What::Answer,
            Self::Back => What::AskBack,
        }
    }
}

/// A photo that the person has chosen. Its bytes lie whole in the app's folder.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Photo {
    /// Its id. No other file ever had it.
    pub id: String,
    /// Its name in the app's folder.
    pub stored_as: String,
    /// The name under which the Fonso gets it.
    pub name: String,
    /// Its type, for example `image/jpeg`.
    pub mime: String,
    /// Its bytes.
    pub size: u64,
    /// The SHA-256 of its bytes: 64 hex digits.
    pub sha256: String,
    /// Its longest side in pixels.
    pub long_side: Option<u64>,
}

/// Without the name, which can be private.
impl fmt::Debug for Photo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Photo({}, {} bytes)", self.id, self.size)
    }
}

/// All photos that belong to what is half written, those of each field in their order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeptPhotos {
    /// Beside the answer.
    pub answer: Vec<Photo>,
    /// Beside the question back, also when that one is just on its way.
    pub back: Vec<Photo>,
}

/// What is known of the photos beside what is half written.
#[derive(Debug, Default)]
pub(crate) struct AboutPhotos {
    /// Why a photo couldn't go the last time.
    problems: BTreeMap<String, PhotoProblem>,
    /// The computer has said that this question takes none, whatever its record says.
    are_denied: bool,
}

impl AboutPhotos {
    pub fn are_denied(&mut self) {
        self.are_denied = true;
    }

    /// They are sent once more.
    pub fn have_no_problems(&mut self) {
        self.problems.clear();
    }
}

impl Question {
    /// Whether this photo may be added beside this field now. **Ask it before [`Event::AddPhoto`](crate::Event::AddPhoto),** which
    /// does nothing with one that may not.
    pub fn may_add(&self, of: PhotosOf, photo: &Photo) -> Result<(), NoPhoto> {
        let there = self.photos_beside(of);
        if there.iter().any(|its| its.id == photo.id) {
            // The same command can come twice.
            return Ok(());
        }
        self.places_for_photos(of)?;
        if !KINDS.contains(&&photo.mime[..]) {
            return Err(NoPhoto::NotAPhoto);
        }
        if photo.size > LARGEST {
            return Err(NoPhoto::TooLarge { limit: LARGEST });
        }
        Ok(())
    }

    /// Whether the photos beside this field can be taken out now. Those that were sent stand still, as the words do.
    pub fn may_remove(&self, of: PhotosOf) -> bool {
        !self.is_on_its_way(of.tap())
    }

    /// So many photos still fit beside this field.
    fn places_for_photos(&self, of: PhotosOf) -> Result<usize, NoPhoto> {
        let is_there = match of {
            PhotosOf::Answer => self.can().send != Err(NotYet::CannotAnswer),
            PhotosOf::Back => self.can().ask_back != Err(NotYet::NotOffered),
        };
        if !self.is_open() || self.is_for_another() || !is_there {
            return Err(NoPhoto::NotOpen);
        }
        if of == PhotosOf::Answer && !self.answer_takes_photos() {
            return Err(NoPhoto::NotForThisQuestion);
        }
        if self.is_on_its_way(of.tap()) {
            return Err(NoPhoto::OnItsWay);
        }
        match MOST.saturating_sub(self.photos_beside(of).len()) {
            0 => Err(NoPhoto::Enough),
            places => Ok(places),
        }
    }

    fn answer_takes_photos(&self) -> bool {
        let says_so = self
            .record
            .as_ref()
            .is_some_and(|record| record.takes_photos);
        says_so && !self.photos.are_denied
    }

    fn photos_beside(&self, of: PhotosOf) -> &Vec<Photo> {
        match of {
            PhotosOf::Answer => &self.half.answer_photos,
            PhotosOf::Back => &self.half.back_photos,
        }
    }

    fn photos_beside_mut(&mut self, of: PhotosOf) -> &mut Vec<Photo> {
        match of {
            PhotosOf::Answer => &mut self.half.answer_photos,
            PhotosOf::Back => &mut self.half.back_photos,
        }
    }

    pub(crate) fn adds_a_photo(&mut self, of: PhotosOf, photo: Photo) {
        let is_there = self.photos_beside(of).iter().any(|its| its.id == photo.id);
        if is_there || self.may_add(of, &photo).is_err() {
            return;
        }
        self.photos_beside_mut(of).push(photo);
        self.photos_have_changed(of);
    }

    pub(crate) fn takes_out_a_photo(&mut self, of: PhotosOf, photo: &str) {
        if !self.may_remove(of) {
            return;
        }
        let photos = self.photos_beside_mut(of);
        let before = photos.len();
        photos.retain(|its| its.id != photo);
        if photos.len() != before {
            self.photos.problems.remove(photo);
            self.photos_have_changed(of);
        }
    }

    fn photos_have_changed(&mut self, of: PhotosOf) {
        if of == PhotosOf::Answer {
            // The first tap was made on a page with other photos.
            self.armed = self.armed.filter(|armed| armed.what != Armed::Answer);
        }
        // The caller waits for the storage, and so does the person.
        self.saves_now();
    }

    /// This one can't go, so nothing went.
    pub(crate) fn a_photo_has_stopped(&mut self, tap: TapId, photo: String, why: PhotoProblem) {
        if self.tap.as_ref().is_some_and(|its| its.number == tap) {
            self.photos.problems.insert(photo, why);
        }
    }

    pub(crate) fn photos_are_at(&mut self, number: TapId, how_far: HowFar) {
        if let Some(tap) = self.tap.as_mut().filter(|tap| tap.number == number) {
            tap.how_far = Some(how_far);
        }
    }

    /// The question is over. Unlike words, a photo costs nobody anything: it's still among the person's own.
    pub(crate) fn photos_go(&mut self) {
        if !self.half.answer_photos.is_empty() || !self.half.back_photos.is_empty() {
            self.half.answer_photos.clear();
            self.half.back_photos.clear();
            self.saves_now();
        }
    }

    /// Whether what would be sent now could go with its photos.
    pub(crate) fn photos_may_go(&self, of: PhotosOf) -> Result<(), NotYet> {
        let photos = self.photos_beside(of);
        if photos.is_empty() {
            return Ok(());
        }
        if of == PhotosOf::Answer && !self.answer_takes_photos() {
            return Err(NotYet::PhotosNotTaken);
        }
        if photos.len() > MOST {
            return Err(NotYet::TooManyPhotos);
        }
        Ok(())
    }

    /// What the page shows of them. `None` when there are none and none can be added.
    pub(crate) fn shows_photos(&self, of: PhotosOf) -> Option<Photos> {
        let can_add = self.places_for_photos(of);
        let photos = self.photos_beside(of);
        let is_nothing = matches!(can_add, Err(NoPhoto::NotForThisQuestion | NoPhoto::NotOpen));
        if photos.is_empty() && is_nothing {
            return None;
        }
        let row = |photo: &Photo| PhotoRow {
            id: photo.id.clone(),
            name: photo.name.as_str().into(),
            stored_as: photo.stored_as.as_str().into(),
            problem: self.photos.problems.get(&photo.id).cloned(),
        };
        Some(Photos {
            photos: photos.iter().map(row).collect(),
            can_add,
            can_remove: self.may_remove(of),
        })
    }
}
