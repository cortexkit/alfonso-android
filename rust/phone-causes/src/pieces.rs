//! Reuse the approval page's sentence transport without treating a cause as approval text.

use approval_words::{Key, Moment, Part, Sentence, Whose};
use sentences::{Of, Piece, TimeForm};

pub(super) fn of(sentence: sentences::Sentence, clock_ahead: Option<i64>) -> Sentence {
    Sentence {
        key: Key::Parts,
        parts: sentence
            .pieces
            .into_iter()
            .map(|piece| part(piece, clock_ahead))
            .collect(),
    }
}

fn part(piece: Piece, clock_ahead: Option<i64>) -> Part {
    match piece {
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
        // The sentence transport has no size or duration piece. Keep the exact amounts and units.
        Piece::Size(bytes) => Part::Plain(format!("{bytes} B")),
        Piece::Duration(millis) => Part::Plain(format!("{millis} ms")),
        Piece::Money { nanos, currency } => Part::Money(format!(
            "{}.{:09} {currency}",
            nanos / 1_000_000_000,
            nanos % 1_000_000_000
        )),
    }
}

#[test]
fn a_countdown_does_not_treat_a_unix_time_as_a_steady_time() {
    let time = Piece::Time {
        at: 1_800_000_005_000,
        form: TimeForm::Left,
    };
    assert_eq!(
        part(time.clone(), Some(1_800_000_000_000)),
        Part::Moment(Moment::Left { until: 5_000 })
    );
    assert_eq!(
        part(time, None),
        Part::Moment(Moment::At {
            at: 1_800_000_005_000
        })
    );
}
