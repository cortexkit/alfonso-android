//! The creatures of the Fonsos that an open chat names: those in its rows, and those on the page of the open step.
//!
//! The chat says whom it names. Their pictures are asked for as for the page of a feature, and the screen gets a list of how all of them look
//! whenever something in it is new.

use std::sync::Arc;

use phone_chat::NamedFonso;
use phone_feature::{Portrait, PortraitSize, Whose};
use phone_views::{Face, FonsoId};

use super::Chatting;
use crate::meeting::Meeting;

/// How some Fonsos look, each once.
type FacesOf = Vec<(FonsoId, Face)>;

#[derive(Default)]
struct Named {
    fonsos: Arc<[NamedFonso]>,
    /// What the screen has of them.
    told: FacesOf,
}

impl Named {
    fn now(&self, meeting: &Meeting) -> FacesOf {
        let ids = self.fonsos.iter().map(|its| FonsoId::from(&*its.id));
        ids.map(|id| (id.clone(), meeting.face_in_a_row(&id)))
            .collect()
    }
}

#[derive(Default)]
pub(super) struct Faces {
    rows: Named,
    step: Named,
    /// All of them, for whoever has the pictures made.
    portraits: Vec<Portrait>,
}

impl Faces {
    /// The screen gets a batch of rows, on which these are named.
    pub fn rows_name(&mut self, fonsos: &Arc<[NamedFonso]>, is_new: bool) {
        if is_new {
            self.rows.told.clear();
        }
        if !Arc::ptr_eq(&self.rows.fonsos, fonsos) {
            self.rows.fonsos = fonsos.clone();
            self.lists_them_anew();
        }
    }

    /// The page of the open step names these, and nobody when no step is open.
    pub fn step_names(&mut self, fonsos: Arc<[NamedFonso]>) {
        if self.step.fonsos != fonsos {
            self.step.fonsos = fonsos;
            self.lists_them_anew();
        }
    }

    fn lists_them_anew(&mut self) {
        self.portraits.clear();
        // What lies on top comes first.
        for its in self.step.fonsos.iter().chain(&*self.rows.fonsos) {
            let portrait = Portrait {
                of: Whose::Fonso((&*its.id).into()),
                size: PortraitSize::Row,
            };
            if !self.portraits.contains(&portrait) {
                self.portraits.push(portrait);
            }
        }
    }
}

impl Chatting {
    /// The pictures that the chat and the open step need.
    pub fn portraits(&self) -> &[Portrait] {
        &self.faces.portraits
    }

    pub fn has_news_of_faces(&self, meeting: &Meeting) -> bool {
        self.faces.rows.now(meeting) != self.faces.rows.told
    }

    /// How those that are named in the rows look, all of them.
    pub fn take_faces(&mut self, meeting: &Meeting) -> Vec<(FonsoId, Face)> {
        let now = self.faces.rows.now(meeting);
        self.faces.rows.told.clone_from(&now);
        now
    }

    pub(super) fn step_has_news_of_faces(&self, meeting: &Meeting) -> bool {
        self.faces.step.now(meeting) != self.faces.step.told
    }

    /// The same for the page of the step.
    pub(super) fn take_faces_of_the_step(&mut self, meeting: &Meeting) -> Vec<(FonsoId, Face)> {
        let now = self.faces.step.now(meeting);
        self.faces.step.told.clone_from(&now);
        now
    }
}
