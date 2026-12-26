//! What each row shows: the best of what is there, and never something that isn't.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use phone_merge::FonsoId;
use phone_views::{Face, Mood};

use crate::events::{Action, Color, Effort, Fingerprint, Want};
use crate::folder::Folder;
use crate::names::{MOODS, Picture, Shape};
use crate::sizes::{Sizes, Use};
use crate::turn::Turn;

/// What the choice of a face depends on.
pub(crate) struct Around<'a> {
    pub folder: &'a Folder,
    pub colors: &'a HashMap<Fingerprint, Color>,
    pub sizes: &'a Sizes,
}

#[derive(Debug)]
struct Row {
    want: Want,
    /// What the caller was told last.
    file: Option<Picture>,
    color: Option<Color>,
}

/// All rows that show a picture.
#[derive(Debug, Default)]
pub(crate) struct Faces {
    /// As it came, so that the same list once more is recognized at once.
    list: Vec<Want>,
    /// One for each Fonso and place, in the same order.
    rows: Vec<Row>,
    /// The picture that a Fonso has really had last, on any row.
    last: HashMap<FonsoId, Fingerprint>,
    /// How often a face was worked out.
    pub worked_out: u64,
}

/// The right picture of a want.
pub(crate) fn right(want: &Want, sizes: &Sizes) -> Picture {
    Picture {
        fingerprint: Arc::clone(&want.picture.fingerprint),
        shape: Shape {
            mood: want.mood,
            pixels: sizes.of(want.place),
            shadow: true,
        },
    }
}

impl Faces {
    /// Whether this list is the one that is there already.
    pub fn is(&self, list: &[Want]) -> bool {
        list == self.list
    }

    /// Takes the whole list. Only what is different in it is worked out.
    pub fn take(&mut self, list: Vec<Want>, around: &Around<'_>, turn: &mut Turn) {
        let mut old: Vec<Option<Row>> = std::mem::take(&mut self.rows)
            .into_iter()
            .map(Some)
            .collect();
        let places: HashMap<(FonsoId, Use), usize> = (old.iter().flatten().enumerate())
            .map(|(place, row)| ((row.want.fonso.clone(), row.want.place), place))
            .collect();
        let mut seen = HashSet::with_capacity(list.len());
        let mut changed = Vec::new();
        for want in &list {
            let key = (want.fonso.clone(), want.place);
            let row = places.get(&key).and_then(|place| old[*place].take());
            if !seen.insert(key) {
                continue;
            }
            let is_as_before = (row.as_ref())
                .is_some_and(|row| row.want.mood == want.mood && row.want.picture == want.picture);
            if !is_as_before {
                changed.push(self.rows.len());
            }
            let (file, color) = row.map_or((None, None), |row| (row.file, row.color));
            self.rows.push(Row {
                want: want.clone(),
                file,
                color,
            });
        }
        for row in old.into_iter().flatten() {
            if row.file.is_some() || row.color.is_some() {
                turn.act(show(&row.want, Face::default()));
            }
        }
        let fonsos: HashSet<&FonsoId> = list.iter().map(|want| &want.fonso).collect();
        self.last.retain(|fonso, _| fonsos.contains(fonso));
        self.list = list;
        for place in changed {
            self.work_out(place, around, turn);
        }
    }

    /// Something has changed about the pictures or the colors of these genomes.
    pub fn refresh(
        &mut self,
        genomes: &HashSet<Fingerprint>,
        around: &Around<'_>,
        turn: &mut Turn,
    ) {
        for place in 0..self.rows.len() {
            let Row { want, file, .. } = &self.rows[place];
            let wanted = &want.picture.fingerprint;
            let shown = file.as_ref().map(|file| &file.fingerprint);
            let depends = genomes.contains(wanted)
                || shown.is_some_and(|shown| genomes.contains(shown))
                || (shown != Some(wanted)
                    && (self.last.get(&want.fonso)).is_some_and(|last| genomes.contains(last)));
            if depends {
                self.work_out(place, around, turn);
            }
        }
    }

    /// Something has changed that concerns every row.
    pub fn refresh_all(&mut self, around: &Around<'_>, turn: &mut Turn) {
        for place in 0..self.rows.len() {
            self.work_out(place, around, turn);
        }
    }

    /// The wants that something is done for, in their order.
    pub fn to_make(&self) -> impl DoubleEndedIterator<Item = &Want> {
        (self.rows.iter().map(|row| &row.want)).filter(|want| want.effort == Effort::Make)
    }

    /// The pictures that mustn't be deleted: what these wants show, and what they should show.
    pub fn needed(&self, sizes: &Sizes) -> HashSet<Picture> {
        let to_make = (self.rows.iter()).filter(|row| row.want.effort == Effort::Make);
        to_make
            .flat_map(|row| {
                row.file
                    .clone()
                    .into_iter()
                    .chain([right(&row.want, sizes)])
            })
            .collect()
    }

    fn work_out(&mut self, place: usize, around: &Around<'_>, turn: &mut Turn) {
        self.worked_out += 1;
        let row = &mut self.rows[place];
        let wanted = &row.want.picture.fingerprint;
        let file = choose(
            &right(&row.want, around.sizes),
            row.file.as_ref(),
            self.last.get(&row.want.fonso),
            around,
        );
        if (file.as_ref()).is_some_and(|file| file.fingerprint == *wanted)
            && self.last.get(&row.want.fonso) != Some(wanted)
        {
            self.last.insert(row.want.fonso.clone(), Arc::clone(wanted));
        }
        // The color of the picture that is shown, never the new color beside the old face.
        let owner = file.as_ref().map_or(wanted, |file| &file.fingerprint);
        let color = around.colors.get(owner).copied();
        if row.file != file || row.color != color {
            row.file = file;
            row.color = color;
            let file = row.file.as_ref().map(Picture::name);
            turn.act(show(&row.want, Face { file, color }));
        }
    }
}

fn show(want: &Want, face: Face) -> Action {
    Action::Show {
        fonso: want.fonso.clone(),
        place: want.place,
        face,
    }
}

/// The best picture that is there, in place of the right one if need be.
///
/// `shown` is what the row shows now, and `last` the picture that the Fonso has had before this one.
fn choose(
    right: &Picture,
    shown: Option<&Picture>,
    last: Option<&Fingerprint>,
    around: &Around<'_>,
) -> Option<Picture> {
    let own = shown.filter(|shown| shown.fingerprint == right.fingerprint);
    let shown_mood = own.map(|shown| shown.shape.mood);
    if let Some(found) = of_one_genome(right, shown_mood, around) {
        return Some(found);
    }
    if let Some(shown) = shown.filter(|shown| around.folder.has(shown)) {
        return Some(shown.clone());
    }
    let last = last.filter(|last| **last != right.fingerprint)?;
    let of_last = Picture {
        fingerprint: Arc::clone(last),
        shape: right.shape,
    };
    of_one_genome(&of_last, None, around)
}

/// The best picture of the same genome: the right mood before the right size, and any before none.
fn of_one_genome(
    right: &Picture,
    shown_mood: Option<Mood>,
    around: &Around<'_>,
) -> Option<Picture> {
    let there: Vec<Shape> = around.folder.shapes(&right.fingerprint).collect();
    let wanted = right.shape;
    let docks = Shape {
        mood: wanted.mood,
        pixels: around.sizes.of(Use::Dock),
        shadow: true,
    };
    // The mood that is shown already is the best stand-in: nothing moves until the right one is there.
    let moods = [wanted.mood].into_iter().chain(shown_mood).chain(MOODS);
    let good = moods.flat_map(|mood| [Shape { mood, ..wanted }, Shape { mood, ..docks }]);
    let found = good.into_iter().find(|shape| there.contains(shape));
    // Only after a change of the sizes, or when another row of the same Fonso has a picture and this one has none yet.
    let any = || {
        there.into_iter().max_by_key(|shape| {
            let is_shown = shown_mood == Some(shape.mood);
            let missing = Reverse(wanted.pixels.saturating_sub(shape.pixels));
            let too_many = Reverse(shape.pixels.saturating_sub(wanted.pixels));
            let shadow = shape.shadow == wanted.shadow;
            // The names of the moods at last, so that the order of the files never decides.
            let mood = Reverse(MOODS.iter().position(|mood| *mood == shape.mood));
            (
                shape.mood == wanted.mood,
                is_shown,
                missing,
                too_many,
                shadow,
                mood,
            )
        })
    };
    let shape = found.or_else(any)?;
    Some(Picture {
        fingerprint: Arc::clone(&right.fingerprint),
        shape,
    })
}
