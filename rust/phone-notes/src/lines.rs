//! A text as numbered lines, and what has changed from one text to another, line by line.
//!
//! The comparison is a smallest one: it finds a longest list of lines that both texts have in the same order, in Myers'
//! way, in the form that holds no more than a few numbers for each line. So every line that is called new or gone had to
//! be, and the same two texts always give the same rows. Its work grows with the lines times the lines that have changed.
//! That's why there is a most of [`LINES`], and why whoever runs it can break it off.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::Arc;

use crate::anchor::Text;
use crate::limits::{AROUND_A_CHANGE, LINE, LINES, WINDOW_BYTES, WINDOW_ROWS};

/// What a row of a version's sheet is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowIs {
    /// A line of the version as it was, with its number.
    Line(u32),
    /// A line that both have, with its number in the earlier version and in the one that is shown now.
    Same {
        /// In the earlier version.
        old: u32,
        /// In the version that is shown now. This one stands beside the line.
        new: u32,
    },
    /// A line that went, with its number in the earlier version.
    Gone(u32),
    /// A line that is new, with its number in the version that is shown now.
    New(u32),
    /// Unchanged lines that are left out here: "14 unchanged lines". The row has no text.
    Folded {
        /// The number of the first one in the version that is shown now.
        first: u32,
        /// How many.
        count: u32,
    },
}

/// One row of a version's sheet, with everything that is drawn in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineRow {
    /// What it is.
    pub is: RowIs,
    /// The line without its end. Of a long one it's the beginning.
    pub text: String,
    /// So many of its bytes are missing here. When it isn't zero, the screen says that the line is cut.
    pub missing: u64,
    /// The passage of a note covers it or a part of it.
    pub is_noted: bool,
    /// The numbers of the notes whose passage begins here: their places in [`AsItWas::notes`](crate::AsItWas::notes),
    /// counted from one.
    pub notes: Vec<u32>,
}

/// Some rows of a sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowWindow {
    /// The place of the first one among all rows, counted from zero.
    pub first: usize,
    /// At most 200 rows, and at most 64 KB of text. There is one at least, unless none was left.
    pub rows: Vec<LineRow>,
}

/// The rows of a sheet. The texts themselves are held once, however many rows there are, and a screen asks for a
/// [window](Self::window) of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineRows {
    old: Text,
    /// The version that is shown now, for the changes.
    new: Option<Text>,
    rows: Arc<[RowIs]>,
    noted: Vec<(u32, u32)>,
    begins: BTreeMap<u32, Vec<u32>>,
}

impl LineRows {
    /// All lines of a text, with the lines of its notes in their order. `None` if there are too many lines.
    pub(crate) fn of(text: &Text, notes: &[Option<(u32, u32)>]) -> Option<Self> {
        let count = text.line_count();
        if count > LINES {
            return None;
        }
        let mut begins: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for (number, lines) in (1..).zip(notes) {
            if let Some((first, _)) = lines {
                begins.entry(*first).or_default().push(number);
            }
        }
        Some(Self {
            old: text.clone(),
            new: None,
            rows: (1..=count as u32).map(RowIs::Line).collect(),
            noted: notes.iter().flatten().copied().collect(),
            begins,
        })
    }

    /// How many rows there are.
    pub fn count(&self) -> usize {
        self.rows.len()
    }

    /// The place of the row in which this line of the earlier version stands, or the one that it's folded into.
    pub fn row_of(&self, line: u32) -> Option<usize> {
        // How much further the lines of the shown version are counted at this row.
        let mut behind = 0;
        self.rows.iter().position(|row| match *row {
            RowIs::Line(old) | RowIs::Gone(old) => old == line,
            RowIs::Same { old, new } => {
                behind = i64::from(new) - i64::from(old);
                old == line
            }
            RowIs::New(_) => false,
            // It's either the first row, where both count alike, or it stands behind lines that both have.
            RowIs::Folded { first, count } => {
                let old = i64::from(first) - behind;
                (old..old + i64::from(count)).contains(&i64::from(line))
            }
        })
    }

    /// The rows from this place on.
    pub fn window(&self, first: usize) -> RowWindow {
        let mut rows = Vec::new();
        let mut size = 0;
        for is in self.rows.iter().skip(first).take(WINDOW_ROWS) {
            let row = self.row(*is);
            size += row.text.len();
            if size > WINDOW_BYTES && !rows.is_empty() {
                break;
            }
            rows.push(row);
        }
        RowWindow { first, rows }
    }

    fn row(&self, is: RowIs) -> LineRow {
        let new = self.new.as_ref().unwrap_or(&self.old);
        let (text, line) = match is {
            RowIs::Line(line) | RowIs::Gone(line) => (&self.old, line),
            RowIs::Same { new: line, .. } | RowIs::New(line) => (new, line),
            RowIs::Folded { .. } => {
                return LineRow {
                    is,
                    text: String::new(),
                    missing: 0,
                    is_noted: false,
                    notes: Vec::new(),
                };
            }
        };
        let bytes = text.line_bytes(line);
        let shown = text.whole_letters(bytes.clone(), LINE);
        let is_noted =
            |line: &u32| (self.noted.iter()).any(|(first, last)| (first..=last).contains(&line));
        LineRow {
            is,
            text: text.text()[shown.clone()].to_owned(),
            missing: (bytes.end - shown.end) as u64,
            is_noted: matches!(is, RowIs::Line(_)) && is_noted(&line),
            notes: match is {
                RowIs::Line(_) => self.begins.get(&line).cloned().unwrap_or_default(),
                _ => Vec::new(),
            },
        }
    }
}

/// What has changed since an earlier version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Changes {
    /// These rows.
    Rows(LineRows),
    /// "Nothing changed since this version."
    Nothing,
    /// One of the two has more than 20,000 lines: "This file is too long to show line by line on the phone."
    TooLong,
}

/// Nobody waits for the comparison any more, so it was broken off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stopped;

/// What has changed from an earlier version to the one that is shown now.
///
/// For two long and very different texts this takes seconds on a slow phone, so it belongs on a thread of its own.
/// `is_over` is asked again and again meanwhile, at least once in every few thousand steps: as soon as it says yes, the
/// comparison ends.
///
/// Lines are the same when their text is, and when both end or both don't. The two signs with which Windows ends a line
/// count like the one of everybody else.
///
/// # Errors
///
/// When it was broken off.
pub fn changes_since(
    old: &Text,
    new: &Text,
    mut is_over: impl FnMut() -> bool,
) -> Result<Changes, Stopped> {
    if old.line_count() > LINES || new.line_count() > LINES {
        return Ok(Changes::TooLong);
    }
    let mut names = HashMap::new();
    let a = named(old, &mut names);
    let b = named(new, &mut names);
    drop(names);
    if a == b {
        return Ok(Changes::Nothing);
    }
    let pairs = pairs(&a, &b, &mut is_over)?;
    Ok(Changes::Rows(LineRows {
        old: old.clone(),
        new: Some(new.clone()),
        rows: rows(&pairs, a.len() as u32, b.len() as u32).into(),
        noted: Vec::new(),
        begins: BTreeMap::new(),
    }))
}

/// How a line ends. The rarer ends all count as one.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum End {
    None,
    Line,
    Return,
    Other,
}

/// Gives equal lines of both texts the same number.
fn named<'a>(text: &'a Text, names: &mut HashMap<(&'a str, End), u32>) -> Vec<u32> {
    (1..=text.line_count() as u32)
        .map(|line| {
            let bytes = text.line_bytes(line);
            let end = match text.line_end(line) {
                "" => End::None,
                "\n" | "\r\n" => End::Line,
                "\r" => End::Return,
                _ => End::Other,
            };
            let next = names.len() as u32;
            *(names.entry((&text.text()[bytes], end))).or_insert(next)
        })
        .collect()
}

/// The rows between the pairs of equal lines. Where lines have gone and come at one place, those that went stand first.
fn rows(pairs: &[(u32, u32)], a: u32, b: u32) -> Vec<RowIs> {
    let mut rows = Vec::new();
    let mut same: Vec<RowIs> = Vec::new();
    let (mut old, mut new) = (1, 1);
    // One pair behind both ends closes the last stretch.
    let ends = pairs.iter().map(|(old, new)| (old + 1, new + 1));
    for (next_old, next_new) in ends.chain([(a + 1, b + 1)]) {
        if next_old > old || next_new > new {
            let is_first = rows.is_empty();
            folds(&mut rows, std::mem::take(&mut same), is_first, false);
            rows.extend((old..next_old).map(RowIs::Gone));
            rows.extend((new..next_new).map(RowIs::New));
        }
        if next_old <= a && next_new <= b {
            same.push(RowIs::Same {
                old: next_old,
                new: next_new,
            });
        }
        (old, new) = (next_old + 1, next_new + 1);
    }
    let is_first = rows.is_empty();
    folds(&mut rows, same, is_first, true);
    rows
}

/// Takes over a stretch of equal lines. Only those beside a change stay, and the rest becomes one row, unless that row
/// would stand for a single line.
fn folds(rows: &mut Vec<RowIs>, same: Vec<RowIs>, is_first: bool, is_last: bool) {
    let head = if is_first { 0 } else { AROUND_A_CHANGE };
    let tail = if is_last { 0 } else { AROUND_A_CHANGE };
    if same.len() <= head + tail + 1 {
        return rows.extend(same);
    }
    let folded = same.len() - head - tail;
    rows.extend(&same[..head]);
    if let RowIs::Same { new, .. } = same[head] {
        rows.push(RowIs::Folded {
            first: new,
            count: folded as u32,
        });
    }
    rows.extend(&same[head + folded..]);
}

/// The places of a longest list of numbers that both have in the same order.
///
/// Two steps make the search cheaper, and the result stays a longest one. What both have at their beginning and end always
/// belongs to some longest list. And a line that the other text doesn't have can't be in any, so it's left out before the
/// search: a text that was written anew then costs little.
fn pairs(
    a: &[u32],
    b: &[u32],
    is_over: &mut impl FnMut() -> bool,
) -> Result<Vec<(u32, u32)>, Stopped> {
    let before = (a.iter().zip(b))
        .take_while(|(one, other)| one == other)
        .count();
    let (a_rest, b_rest) = (&a[before..], &b[before..]);
    let behind = (a_rest.iter().rev().zip(b_rest.iter().rev()))
        .take_while(|(one, other)| one == other)
        .count();
    let a_middle = &a_rest[..a_rest.len() - behind];
    let b_middle = &b_rest[..b_rest.len() - behind];

    let most = a.iter().chain(b).max().map_or(0, |most| *most as usize + 1);
    let there = |lines: &[u32]| {
        let mut there = vec![false; most];
        lines.iter().for_each(|line| there[*line as usize] = true);
        there
    };
    let (in_a, in_b) = (there(a_middle), there(b_middle));
    let kept = |lines: &[u32], other: &[bool]| -> Vec<(u32, u32)> {
        (lines.iter().enumerate())
            .filter(|(_, line)| other[**line as usize])
            .map(|(at, line)| ((before + at) as u32, *line))
            .collect()
    };
    let (a_kept, b_kept) = (kept(a_middle, &in_b), kept(b_middle, &in_a));

    let mut search = Search {
        a: a_kept.iter().map(|(_, line)| *line).collect(),
        b: b_kept.iter().map(|(_, line)| *line).collect(),
        pairs: Vec::new(),
        steps: 0,
        is_over,
    };
    search.solve(0..a_kept.len(), 0..b_kept.len())?;
    let found = (search.pairs.iter()).map(|(one, other)| (a_kept[*one].0, b_kept[*other].0));

    let mut pairs: Vec<(u32, u32)> = (0..before as u32).map(|at| (at, at)).collect();
    pairs.extend(found);
    pairs.extend((0..behind).map(|at| {
        let from = |lines: &[u32]| (lines.len() - behind + at) as u32;
        (from(a), from(b))
    }));
    Ok(pairs)
}

/// After so many steps it's asked whether anybody still waits.
const STEPS: usize = 4_096;

/// Myers' search in the form that finds the middle of a best way and then solves both halves.
struct Search<'a, F> {
    a: Vec<u32>,
    b: Vec<u32>,
    pairs: Vec<(usize, usize)>,
    steps: usize,
    is_over: &'a mut F,
}

impl<F: FnMut() -> bool> Search<'_, F> {
    fn solve(&mut self, mut a: Range<usize>, mut b: Range<usize>) -> Result<(), Stopped> {
        while !a.is_empty() && !b.is_empty() && self.a[a.start] == self.b[b.start] {
            self.pairs.push((a.start, b.start));
            a.start += 1;
            b.start += 1;
        }
        let mut behind = 0;
        while !a.is_empty() && !b.is_empty() && self.a[a.end - 1] == self.b[b.end - 1] {
            a.end -= 1;
            b.end -= 1;
            behind += 1;
        }
        if !a.is_empty()
            && !b.is_empty()
            && let Some((x, y)) = self.middle(&a, &b)?
        {
            self.solve(a.start..x, b.start..y)?;
            self.solve(x..a.end, y..b.end)?;
        }
        (self.pairs).extend((0..behind).map(|at| (a.end + at, b.end + at)));
        Ok(())
    }

    /// A point on a best way through both, where the way from the beginning meets the one from the end. `None` when they
    /// have no equal line.
    ///
    /// On each diagonal `k`, which is a place in `a` less the place in `b`, it's kept how far one gets with `d` changes.
    fn middle(
        &mut self,
        a: &Range<usize>,
        b: &Range<usize>,
    ) -> Result<Option<(usize, usize)>, Stopped> {
        let (n, m) = (a.len() as isize, b.len() as isize);
        let most = (n + m + 1) / 2;
        // One diagonal more on each side, so that the neighbours of the outermost one can be asked for.
        let zero = most + 1;
        let mut forward = vec![-1_i32; (2 * most + 3) as usize];
        let mut backward = forward.clone();
        forward[(zero + 1) as usize] = 0;
        backward[(zero + 1) as usize] = 0;
        let delta = n - m;
        // With an odd difference the ways meet while the one from the beginning goes on, otherwise the other one.
        let meets_forward = delta % 2 != 0;
        // Diagonals that have left the field are passed over from then on.
        let (mut low, mut high, mut low_back, mut high_back) = (0, 0, 0, 0);
        let furthest = |ways: &[i32], k: isize, d: isize| -> isize {
            let (less, more) = (ways[(zero + k - 1) as usize], ways[(zero + k + 1) as usize]);
            let goes_down = k == -d || (k != d && less < more);
            isize::try_from(if goes_down { more } else { less + 1 }).unwrap_or(0)
        };
        for d in 0..most {
            let mut k = -d + low;
            while k <= d - high {
                self.goes_on()?;
                let mut x = furthest(&forward, k, d);
                let mut y = x - k;
                while x < n && y < m && self.a[a.start + x as usize] == self.b[b.start + y as usize]
                {
                    x += 1;
                    y += 1;
                    self.steps += 1;
                }
                forward[(zero + k) as usize] = x as i32;
                if x > n {
                    high += 2;
                } else if y > m {
                    low += 2;
                } else if meets_forward {
                    let other = delta - k;
                    if other.abs() <= most {
                        let back = isize::try_from(backward[(zero + other) as usize]).unwrap_or(-1);
                        if back != -1 && x >= n - back {
                            return Ok(Some((a.start + x as usize, b.start + y as usize)));
                        }
                    }
                }
                k += 2;
            }
            let mut k = -d + low_back;
            while k <= d - high_back {
                self.goes_on()?;
                let mut x = furthest(&backward, k, d);
                let mut y = x - k;
                while x < n
                    && y < m
                    && self.a[a.end - 1 - x as usize] == self.b[b.end - 1 - y as usize]
                {
                    x += 1;
                    y += 1;
                    self.steps += 1;
                }
                backward[(zero + k) as usize] = x as i32;
                if x > n {
                    high_back += 2;
                } else if y > m {
                    low_back += 2;
                } else if !meets_forward {
                    let other = delta - k;
                    if other.abs() <= most {
                        let there = isize::try_from(forward[(zero + other) as usize]).unwrap_or(-1);
                        if there != -1 && there >= n - x {
                            let down = there - other;
                            return Ok(Some((a.start + there as usize, b.start + down as usize)));
                        }
                    }
                }
                k += 2;
            }
        }
        Ok(None)
    }

    fn goes_on(&mut self) -> Result<(), Stopped> {
        self.steps += 1;
        if self.steps >= STEPS {
            self.steps = 0;
            if (self.is_over)() {
                return Err(Stopped);
            }
        }
        Ok(())
    }
}
