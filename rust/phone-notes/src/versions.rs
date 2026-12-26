//! The versions of the document on which notes were sent, and one of them as a sheet of its own.
//!
//! A Fonso answers notes with a new version, and then a person wants to see what became of their words. The computer keeps
//! a copy of each version that a round was sent on. Loading it is the caller's part. Whether it is what it claims to be is
//! decided here.

use std::sync::Arc;

use phone_merge::Millis;
use sha2::{Digest, Sha256};

use crate::anchor::{Passage, Place, Text};
use crate::events::NoteKey;
use crate::held::Own;
use crate::limits::VERSION_BYTES;
use crate::lines::LineRows;
use crate::machine::Notes;
use crate::review::{Copy, Note, Review, Round};

/// An earlier version, for the strip above the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    /// The number of the first round that was sent on it. It names the version within its review: when the document goes
    /// back to an older text, that is another version with the same checksum.
    pub number: u64,
    /// The checksum of its text.
    pub version: Arc<str>,
    /// When the first notes on it were sent: "Your notes · 13:20".
    pub at: Option<Millis>,
    /// What the computer has kept of it. Without a copy the version can be opened all the same, and shows its notes.
    pub copy: Copy,
    /// The notes that were written on it, in their order, at the lines that were written down with them.
    pub notes: Vec<VersionNote>,
}

/// A note on the version that it was written on. Everything else about it stands in its [`Row`](crate::Row).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionNote {
    /// The note.
    pub note: NoteKey,
    /// Where it was.
    pub place: Where,
}

/// Where a note was in its own version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Where {
    /// "Line 8", or "Lines 8–10".
    Lines {
        /// The first line, counted from one.
        first: u32,
        /// The last line.
        last: u32,
    },
    /// "Whole file".
    Whole,
    /// "Not placed": its quote isn't in its own version, or nobody can say which one of several places it was. That's a
    /// fault, and the note isn't put on a place that somebody has guessed.
    NotPlaced,
}

/// Why the text of an earlier version can't be shown. Its notes can be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CannotShow {
    /// The computer has kept no copy, for this reason.
    NoCopy(Copy),
    /// The copy isn't this version.
    Mismatch,
    /// It's no text.
    NotText,
    /// It's larger than what the app shows itself.
    TooLarge,
    /// The computer doesn't have the copy any more.
    Gone,
    /// The computer doesn't share it with the phone.
    NotShared,
    /// The computer has refused for another reason.
    Refused,
    /// The computer doesn't answer.
    NotReachable,
    /// It didn't finish loading.
    Interrupted,
}

impl CannotShow {
    /// What the computer's refusal to give out the copy means.
    pub fn refused(code: &str) -> Self {
        match code {
            "artifact_unknown" => Self::Gone,
            "artifact_foreign_project" | "artifact_unauthorized" | "unauthorized" | "forbidden" => {
                Self::NotShared
            }
            _ => Self::Refused,
        }
    }

    /// Whether "Try again" stands there. Only where the next time can be different.
    pub fn can_pass(&self) -> bool {
        match self {
            Self::NotReachable | Self::Interrupted | Self::Refused => true,
            Self::NoCopy(_)
            | Self::Mismatch
            | Self::NotText
            | Self::TooLarge
            | Self::Gone
            | Self::NotShared => false,
        }
    }
}

/// An earlier version with everything that its sheet needs, as it's known now. It's a value of its own, so that another
/// thread can do the work with it: read the copy, find its notes and compare it.
#[derive(Clone, Debug)]
pub struct Sheet {
    version: Version,
    notes: Vec<Noted>,
}

#[derive(Clone, Debug)]
struct Noted {
    key: NoteKey,
    passage: Option<Passage>,
    lines: Option<(u32, u32)>,
    own: Option<Own>,
}

/// An earlier version as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsItWas {
    /// Its lines. `None` if there are more than 20,000.
    pub lines: Option<LineRows>,
    /// The notes that were written on it: those with a passage in the order of their passages, and then the others.
    pub notes: Vec<VersionNote>,
}

impl Sheet {
    /// The version.
    pub fn version(&self) -> &Version {
        &self.version
    }

    /// The copy that has to be loaded, and how many bytes it has.
    ///
    /// # Errors
    ///
    /// When there is nothing to load.
    pub fn copy(&self) -> Result<(&Arc<str>, u64), CannotShow> {
        let copy = &self.version.copy;
        let Copy::Stored {
            artifact,
            sha256,
            bytes,
        } = copy
        else {
            return Err(CannotShow::NoCopy(copy.clone()));
        };
        if *sha256 != self.version.version {
            return Err(CannotShow::Mismatch);
        }
        if *bytes > VERSION_BYTES {
            return Err(CannotShow::TooLarge);
        }
        Ok((artifact, *bytes))
    }

    /// Looks at the bytes that were loaded. They're only shown when their number and their checksum are those of the
    /// copy, and the copy's are those of the version. The text is kept byte for byte.
    ///
    /// # Errors
    ///
    /// When they aren't this version, or no text.
    pub fn check(&self, bytes: Vec<u8>) -> Result<Text, CannotShow> {
        let (_, length) = self.copy()?;
        let sum = Sha256::digest(&bytes);
        let sum: String = sum.iter().map(|byte| format!("{byte:02x}")).collect();
        if bytes.len() as u64 != length || *sum != *self.version.version {
            return Err(CannotShow::Mismatch);
        }
        let text = String::from_utf8(bytes).map_err(|_| CannotShow::NotText)?;
        Ok(Text::new(self.version.version.clone(), text))
    }

    /// The version as it was, with its notes at their places in it. `text` is what [`check`](Self::check) has given, or
    /// the text that is shown now if it's the same version.
    pub fn as_it_was(&self, text: &Text) -> AsItWas {
        let mut notes: Vec<(usize, VersionNote)> = (self.notes.iter())
            .map(|noted| {
                let place = (noted.passage.as_ref()).map(|passage| noted.place(passage, text));
                let start = match &place {
                    Some(Some(place)) => place.bytes.start,
                    _ => usize::MAX,
                };
                let note = VersionNote {
                    note: noted.key.clone(),
                    place: match place {
                        None => Where::Whole,
                        Some(None) => Where::NotPlaced,
                        Some(Some(place)) => Where::Lines {
                            first: place.first_line,
                            last: place.last_line,
                        },
                    },
                };
                (start, note)
            })
            .collect();
        notes.sort_by_key(|(start, _)| *start);
        let notes: Vec<VersionNote> = notes.into_iter().map(|(_, note)| note).collect();
        let lines: Vec<_> = (notes.iter())
            .map(|note| match note.place {
                Where::Lines { first, last } => Some((first, last)),
                _ => None,
            })
            .collect();
        AsItWas {
            lines: LineRows::of(text, &lines),
            notes,
        }
    }
}

impl Noted {
    fn place(&self, passage: &Passage, text: &Text) -> Option<Place> {
        (self.own.as_ref())
            .filter(|own| own.version == *text.version())
            .and_then(|own| passage.at_its_own_place(text, own.start))
            .or_else(|| passage.find(text))
            .or_else(|| passage.on_its_lines(text, self.lines?))
    }
}

/// Rounds that were sent one after the other on the same version.
struct Run<'a>(Vec<&'a Round>);

impl Run<'_> {
    fn number(&self) -> u64 {
        self.0.first().map_or(0, |round| round.number)
    }

    fn version(&self) -> &str {
        self.0.first().map_or("", |round| &round.version)
    }

    fn has(&self, note: &Note) -> bool {
        self.0.iter().any(|round| round.number == note.round)
    }

    /// All its rounds name the same bytes, so the first copy will do. Without one, the last round says why.
    fn copy(&self) -> Copy {
        let mut copies = self.0.iter().map(|round| round.copy());
        (copies
            .clone()
            .find(|copy| matches!(copy, Copy::Stored { .. })))
        .or_else(|| copies.next_back())
        .unwrap_or(Copy::None(None))
    }
}

/// The versions that the review has seen, the oldest first.
fn runs(review: &Review) -> Vec<Run<'_>> {
    let mut rounds: Vec<&Round> = review.rounds.iter().collect();
    rounds.sort_by_key(|round| round.number);
    let mut runs: Vec<Run<'_>> = Vec::new();
    for round in rounds {
        match runs.last_mut() {
            Some(run) if *run.version() == *round.version => run.0.push(round),
            _ => runs.push(Run(vec![round])),
        }
    }
    runs
}

/// The number of the version that this note was written on.
pub(crate) fn number_of(review: &Review, note: &Note) -> Option<u64> {
    runs(review)
        .iter()
        .find(|run| run.has(note))
        .map(Run::number)
}

impl Notes {
    /// The earlier versions of the review that the page is about, the newest first.
    ///
    /// What the last round was sent on is an earlier version, too, once another one is shown. That is the very moment at
    /// which a person wants to see what has changed since their notes.
    pub(crate) fn versions(&self) -> Vec<Version> {
        let mut versions = Vec::new();
        let Some(review) = self.review_now() else {
            return versions;
        };
        let mut runs = runs(review);
        let shown = self.text.as_ref().map(Text::version);
        if runs
            .last()
            .is_some_and(|last| shown.is_none_or(|shown| **shown == *last.version()))
        {
            runs.pop();
        }
        if runs.is_empty() {
            return versions;
        }
        let sources = self.sources();
        for run in runs.iter().rev() {
            let notes = (sources.iter())
                .filter(|source| source.is_here())
                .filter_map(|source| Some((&source.key, source.sent()?.1)))
                .filter(|(_, note)| run.has(note))
                .map(|(key, note)| VersionNote {
                    note: key.clone(),
                    place: match note.anchor.as_ref().map(|anchor| anchor.lines()) {
                        None => Where::Whole,
                        Some(None) => Where::NotPlaced,
                        Some(Some((first, last))) => Where::Lines { first, last },
                    },
                })
                .collect();
            versions.push(Version {
                number: run.number(),
                version: run.version().into(),
                at: run.0.first().and_then(|round| round.created_at_ms),
                copy: run.copy(),
                notes,
            });
        }
        versions
    }

    /// Everything that the sheet of this version needs, by its [`Version::number`]. `None` when the review doesn't have it
    /// any more: "This version isn't in the review anymore."
    pub fn sheet(&self, number: u64) -> Option<Sheet> {
        let version = (self.page.versions.iter()).find(|version| version.number == number)?;
        let sources = self.sources();
        let notes = (version.notes.iter())
            .filter_map(|noted| {
                let source = sources.iter().find(|source| source.key == noted.note)?;
                Some(Noted {
                    key: noted.note.clone(),
                    passage: source.passage(),
                    lines: match noted.place {
                        Where::Lines { first, last } => Some((first, last)),
                        _ => None,
                    },
                    own: source.own(self),
                })
            })
            .collect();
        Some(Sheet {
            version: version.clone(),
            notes,
        })
    }

    /// The review that the page is about, if it's here and the computer still has it.
    fn review_now(&self) -> Option<&Review> {
        let current = self.current().filter(|_| !self.look.is_gone())?;
        self.held.get(current).map(|held| &held.review)
    }
}
