//! The faces of the Fonsos: what whoever makes the pictures has to know, and what the rows get from there.
//!
//! This crate knows which picture a Fonso has and how it looks at the moment. It doesn't know what is drawn already, so
//! the name of a finished picture comes from outside, with [`Input::Faces`](crate::Input::Faces).

use std::{collections::HashMap, sync::Arc};

use phone_merge::FonsoId;

use crate::{facts::Picture, home::Mood};

/// What a row shows of a Fonso's picture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Face {
    /// The name of the finished picture's file, without a folder. It's there. Without one, the row has a quiet circle.
    pub file: Option<Arc<str>>,
    /// The Fonso's color, if it's known: red, green and blue. It always belongs to the file, if there is one.
    pub color: Option<[u8; 3]>,
}

impl Face {
    /// The color behind the Fonso on a dark page: the hue of [`color`](Self::color), with a saturation of 38 % and a
    /// brightness of 15 %, so every Fonso's page is equally dark. It follows from the color, so it's kept nowhere.
    ///
    /// `cortexkit-avatar` calls this `background_colour_dark`. Version 0.3.4, which draws the pictures here, doesn't have it.
    pub fn dark_color(&self) -> Option<[u8; 3]> {
        const SATURATION: f64 = 0.38;
        const BRIGHTNESS: f64 = 0.15;
        let color = self.color?.map(f64::from);
        let lowest = color.into_iter().fold(f64::INFINITY, f64::min);
        let highest = color.into_iter().fold(0.0, f64::max);
        if lowest >= highest {
            // A gray has no hue. This is what the library gives for it.
            return Some([31; 3]);
        }
        Some(color.map(|channel| {
            let share = (channel - lowest) / (highest - lowest);
            let dark = 255.0 * BRIGHTNESS * (1.0 - SATURATION * (1.0 - share));
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it's between 23 and 39"
            )]
            let dark = dark.round() as u8;
            dark
        }))
    }
}

/// The rows that show a face. A picture is drawn in the size in which it's shown, so a Fonso has one face for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FaceIn {
    /// The rows of the home page, and with them the row on the page of a Fonso.
    Home,
    /// Everything that waits, in the bell and on the page of a Fonso.
    Bell,
    /// The head of an open question or approval. It's no row, and only [`Views::asker`](crate::Views::asker) and
    /// [`Views::face`](crate::Views::face) give it.
    Sheet,
}

/// What the rows of one Fonso show from now on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewFace {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Which of its rows.
    pub rows: FaceIn,
    /// What they show.
    pub face: Face,
}

/// A Fonso on a page, as far as its picture depends on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Portrayed {
    /// The Fonso.
    pub fonso: FonsoId,
    /// Which picture it has. `None` when no computer names one.
    pub picture: Option<Arc<Picture>>,
    /// How it looks now.
    pub mood: Mood,
}

/// Everybody whose face is on a page now. See [`Views::portraits`](crate::Views::portraits).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Portraits {
    /// The Fonso whose page is shown, if any computer names it.
    pub page: Option<Portrayed>,
    /// The dock from left to right.
    pub dock: Vec<Portrayed>,
    /// The place of the chosen Fonso in the dock. `None` while it has none, because its computer's names weren't read yet.
    pub chosen: Option<usize>,
    /// Those at whom something waits, each once, in the order of the bell.
    pub bell: Vec<Portrayed>,
}

/// What the rows were told to show.
#[derive(Debug, Default)]
pub(crate) struct Faces {
    home: HashMap<FonsoId, Face>,
    bell: HashMap<FonsoId, Face>,
    sheet: HashMap<FonsoId, Face>,
}

impl Faces {
    /// Whether any of it is news.
    pub fn take(&mut self, new: Vec<NewFace>) -> bool {
        let mut is_news = false;
        for NewFace { fonso, rows, face } in new {
            let faces = match rows {
                FaceIn::Home => &mut self.home,
                FaceIn::Bell => &mut self.bell,
                FaceIn::Sheet => &mut self.sheet,
            };
            let before = if face == Face::default() {
                faces.remove(&fonso)
            } else {
                faces.insert(fonso.clone(), face)
            };
            is_news |= before.as_ref() != faces.get(&fonso);
        }
        is_news
    }

    pub fn of(&self, fonso: &FonsoId, rows: FaceIn) -> Face {
        let faces = match rows {
            FaceIn::Home => &self.home,
            FaceIn::Bell => &self.bell,
            FaceIn::Sheet => &self.sheet,
        };
        faces.get(fonso).cloned().unwrap_or_default()
    }
}
