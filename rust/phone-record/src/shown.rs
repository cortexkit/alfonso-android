//! The record as a text, for the page and for the file that the person shares. Both are the same text.

use std::fmt::Write as _;
use std::ops::Range;
use std::sync::Arc;

use crate::files::Kept;

/// A piece of the text has about so many bytes. So one is quickly brought to the screen, and no line is ever cut.
const PIECE: usize = 16 * 1024;

/// The record at one moment. It doesn't change while somebody looks at it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    /// When the first line was written, in Unix milliseconds. `None` when there is no line.
    pub from: Option<i64>,
    /// The same for the last line. It can be earlier than the first one, if somebody has set the clock of the phone back.
    pub until: Option<i64>,
    /// How many lines there are, without those that only say the date.
    pub lines: u32,
    /// All of the text.
    pub text: Arc<str>,
    pieces: Arc<[Range<usize>]>,
}

impl Shown {
    /// A record without a line.
    pub fn nothing() -> Self {
        Self::new(&[])
    }

    pub(crate) fn new(kept: &[Kept]) -> Self {
        let mut text = String::new();
        let mut day = None;
        let mut pieces = Vec::new();
        let mut begins = 0;
        for line in kept {
            let time = Local::of(line.real, line.ahead);
            if day != Some(time.date) {
                day = Some(time.date);
                let (year, month, day) = time.date;
                // Writing to a text can't fail.
                let _ = writeln!(text, "{year:04}-{month:02}-{day:02}");
            }
            let (hour, minute, second) = time.clock;
            let (run, words) = (line.run, &line.words);
            let _ = writeln!(text, "{hour:02}:{minute:02}:{second:02} run {run}: {words}");
            if text.len() - begins >= PIECE {
                pieces.push(begins..text.len());
                begins = text.len();
            }
        }
        if text.len() > begins {
            pieces.push(begins..text.len());
        }
        Self {
            from: kept.first().map(|line| line.real),
            until: kept.last().map(|line| line.real),
            lines: u32::try_from(kept.len()).unwrap_or(u32::MAX),
            text: text.into(),
            pieces: pieces.into(),
        }
    }

    /// In how many pieces the text comes.
    pub fn pieces(&self) -> u32 {
        u32::try_from(self.pieces.len()).unwrap_or(u32::MAX)
    }

    /// One of them, counted from 0. Each has whole lines, and one behind the other they are the text.
    pub fn piece(&self, number: u32) -> Option<&str> {
        let range = self.pieces.get(usize::try_from(number).ok()?)?;
        self.text.get(range.clone())
    }
}

/// The name of the file that the person shares at this moment.
pub fn file_name(real: i64, ahead: i32) -> String {
    let (year, month, day) = Local::of(real, ahead).date;
    format!("alfonso-record-{year:04}-{month:02}-{day:02}.txt")
}

/// A moment as the phone's own clock and calendar show it.
struct Local {
    date: (i64, i64, i64),
    clock: (i64, i64, i64),
}

impl Local {
    fn of(real: i64, ahead: i32) -> Self {
        const DAY: i64 = 24 * 60 * 60;
        let seconds = real.div_euclid(1_000).saturating_add(i64::from(ahead) * 60);
        let of_day = seconds.rem_euclid(DAY);
        Self {
            date: date_of(seconds.div_euclid(DAY)),
            clock: (of_day / 3_600, of_day / 60 % 60, of_day % 60),
        }
    }
}

/// Year, month and day of the day with this number, counted from 1 January 1970. Years are counted from March on, so that the leap day is the
/// last one of a year and needs no rule of its own. 400 years always have the same number of days.
fn date_of(day: i64) -> (i64, i64, i64) {
    const FROM_MARCH_OF_YEAR_0: i64 = 719_468;
    const IN_400_YEARS: i64 = 146_097;
    let day = day + FROM_MARCH_OF_YEAR_0;
    let era = day.div_euclid(IN_400_YEARS);
    let of_era = day.rem_euclid(IN_400_YEARS);
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * from_march + 2) / 5 + 1;
    let month = if from_march < 10 {
        from_march + 3
    } else {
        from_march - 9
    };
    (year + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_written_as_the_phone_shows_it() {
        let shows = |real, ahead| {
            let Local { date, clock } = Local::of(real, ahead);
            (date, clock)
        };
        assert_eq!(shows(0, 0), ((1970, 1, 1), (0, 0, 0)));
        assert_eq!(shows(-1, 0), ((1969, 12, 31), (23, 59, 59)));
        assert_eq!(shows(951_782_400_000, 0), ((2000, 2, 29), (0, 0, 0)));
        assert_eq!(shows(1_798_761_599_000, 0), ((2026, 12, 31), (23, 59, 59)));
        assert_eq!(shows(1_798_761_599_000, 330), ((2027, 1, 1), (5, 29, 59)));
        assert_eq!(
            shows(1_798_761_599_000, -480),
            ((2026, 12, 31), (15, 59, 59))
        );
        assert_eq!(
            file_name(1_798_761_599_000, 60),
            "alfonso-record-2027-01-01.txt"
        );
    }

    #[test]
    fn the_pieces_are_the_text_and_cut_no_line() {
        let line = |number: i64| Kept {
            ran: number,
            real: number * 60_000,
            ahead: 0,
            run: 1,
            words: format!("’{}", "x".repeat(usize::try_from(number).unwrap() % 200)),
        };
        let kept: Vec<_> = (0..3_000).map(line).collect();
        let shown = Shown::new(&kept);
        assert!(shown.pieces() > 5);
        let mut all = String::new();
        for number in 0..shown.pieces() {
            let piece = shown.piece(number).unwrap();
            assert!(piece.ends_with('\n') && piece.len() < PIECE + 1_000);
            all.push_str(piece);
        }
        assert_eq!(all, *shown.text);
        assert_eq!(shown.piece(shown.pieces()), None);
        assert_eq!(
            (shown.from, shown.until, shown.lines),
            (Some(0), Some(2_999 * 60_000), 3_000)
        );
        assert!(
            shown
                .text
                .starts_with("1970-01-01\n00:00:00 run 1: ’\n00:01:00 run 1: ’x\n")
        );
        // 3,000 minutes are two days and two hours.
        assert_eq!(
            shown
                .text
                .lines()
                .filter(|line| line.starts_with("1970"))
                .count(),
            3
        );

        let nothing = Shown::new(&[]);
        assert_eq!(
            (nothing.pieces(), nothing.from, &*nothing.text),
            (0, None, "")
        );
    }
}
