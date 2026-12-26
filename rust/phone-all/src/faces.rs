//! The pictures of the Fonsos that a page names beside its own, all in the size of a row.

use std::collections::BTreeSet;

use phone_feature::{Face, Facts, FonsoId, Portrait, PortraitSize, Whose};

/// How a Fonso looks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceOf {
    /// Who.
    pub fonso: FonsoId,
    /// Its picture.
    pub face: Face,
}

pub(crate) fn row(fonso: &FonsoId) -> Portrait {
    Portrait {
        of: Whose::Fonso(fonso.clone()),
        size: PortraitSize::Row,
    }
}

/// The pictures of these, each once: to be asked for, and as they look now.
pub(crate) fn faces_of(
    fonsos: impl IntoIterator<Item = FonsoId>,
    facts: &Facts,
) -> (Vec<Portrait>, Vec<FaceOf>) {
    let mut seen = BTreeSet::new();
    let new = fonsos.into_iter().filter(|its| seen.insert(its.clone()));
    let both = new.map(|fonso| {
        let portrait = row(&fonso);
        let face = facts.face(&portrait);
        (portrait, FaceOf { fonso, face })
    });
    both.unzip()
}
