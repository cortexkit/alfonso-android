//! Where the notes on a document go: to the computer that runs its Fonso now.
//!
//! | From | To | Rule | In |
//! |---|---|---|---|
//! | the pages: where every Fonso is | [`Doing`](crate::doing::Doing) | for a thing on a question, the Fonso is the one that the question counts for | [`sees_notes`](Meeting::sees_notes) |
//! | a computer has refused something because its Fonso may be elsewhere | keeper `MustRead` | every computer with a session says it once more | [`places_are_old`](Meeting::places_are_old) |

use phone_notes::Document;
use phone_views::{Millis, Part, Runs};

use super::Meeting;
use crate::doing::{SeenNotes, Wants};

impl Meeting {
    pub(super) fn sees_notes(&self, wants: &Wants) -> Vec<SeenNotes> {
        let notes = wants.notes.iter().map(|(document, fonso)| {
            let asked_by = match document {
                Document::Attachment { question, .. } if fonso.is_none() => {
                    let row = self.views.listed_question(question);
                    row.and_then(|row| row.fonso)
                }
                _ => None,
            };
            let fonso = fonso.clone().or(asked_by);
            let of = fonso.as_ref();
            let moves = of.and_then(|fonso| match self.views.runs(fonso) {
                Runs::On { moves, .. } => moves,
                Runs::Moving | Runs::NotPaired | Runs::Unknown => None,
            });
            SeenNotes {
                document: document.clone(),
                computer: of.and_then(|fonso| self.views.computer_of(fonso)),
                moves,
                moving: of.is_some_and(|fonso| self.views.is_moving(fonso)),
                fonso,
            }
        });
        notes.collect()
    }

    /// When the oldest answer about the places that is there was asked for. `None` while a computer with a session hasn't said
    /// it.
    pub(super) fn places_asked(&self) -> Option<Millis> {
        let here = self.computers.iter().filter(|its| its.session.is_some());
        let asked = here.map(|its| its.asked.get(&Part::Places).copied());
        asked.min_by_key(|asked| asked.unwrap_or(Millis::MIN))?
    }
}
