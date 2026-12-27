//! Reuse the approval page's sentence transport without treating a cause as approval text.

use approval_words::{Moment, Part, Whose};
use sentences::{Of, Piece, TimeForm};

use super::{Piece as Shown, Sentence};

pub(super) fn of(sentence: sentences::Sentence, clock_ahead: Option<i64>) -> Sentence {
    Sentence {
        parts: sentence
            .pieces
            .into_iter()
            .map(|piece| part(piece, clock_ahead))
            .collect(),
    }
}

fn part(piece: Piece, clock_ahead: Option<i64>) -> Shown {
    let part = match piece {
        Piece::Words(text) => Part::Words(text),
        Piece::Name { text, of, id } => Part::Name {
            text,
            of: match of {
                Of::Computer => Whose::Computer(id),
                Of::Fonso => Whose::Fonso(id),
                Of::Project => Whose::Project(id),
                Of::Program => Whose::Program,
                Of::Module | Of::Provider => id.map_or(Whose::Thing, Whose::Service),
                _ => Whose::Thing,
            },
        },
        Piece::Quote { text, .. } => Part::Quoted(text),
        Piece::Count(count) => Part::Number(count),
        Piece::Time {
            at,
            form: TimeForm::Left,
        } => Part::Moment(clock_ahead.map_or(Moment::At { at }, |ahead| Moment::Left {
            until: at.saturating_sub(ahead),
        })),
        Piece::Time { at, .. } => Part::Moment(Moment::At { at }),
        Piece::Size(bytes) => return Shown::Size { bytes },
        Piece::Duration(millis) => return Shown::Duration { millis },
        Piece::Money { nanos, currency } => return Shown::Money { nanos, currency },
    };
    Shown::Approval { part }
}

#[test]
fn a_countdown_does_not_treat_a_unix_time_as_a_steady_time() {
    let time = Piece::Time {
        at: 1_800_000_005_000,
        form: TimeForm::Left,
    };
    assert_eq!(
        part(time.clone(), Some(1_800_000_000_000)),
        Shown::Approval {
            part: Part::Moment(Moment::Left { until: 5_000 })
        }
    );
    assert_eq!(
        part(time, None),
        Shown::Approval {
            part: Part::Moment(Moment::At {
                at: 1_800_000_005_000
            })
        }
    );
}
