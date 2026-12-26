//! How wide the words are.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use rune_mermaid::{Family, Lines, Measure, TextStyle};

/// How a text is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// In the units of the layout. A phone shows each as one of its own, or fewer when the drawing is made smaller.
    pub size: f32,
    /// 400 is ordinary, 700 is bold.
    pub weight: u16,
    /// Leaning to the right.
    pub is_slanted: bool,
    /// Every letter as wide as the next.
    pub is_code: bool,
}

/// A place where a line may end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Break {
    /// The next line would begin at this byte.
    pub at: usize,
    /// How far it is from the beginning of the text to this place.
    pub width: f32,
    /// The same without the spaces right before it, which nobody sees at the end of a line.
    pub seen: f32,
}

/// What is known about a text.
#[derive(Clone, Debug, PartialEq)]
pub struct Widths {
    /// How far the letters go up from the line that they stand on. A positive number.
    pub ascent: f32,
    /// How far they go down from it. A positive number.
    pub descent: f32,
    /// Where the text may break, from the first place to the last. The last one is its end.
    pub breaks: Vec<Break>,
}

/// Knows how wide a text is and where it may break. It has to be what draws the text later, or the words leave their boxes.
pub trait Words {
    /// `text` is never empty and has no end of a line in it. `None` ends the diagram: it can't be drawn.
    fn measure(&self, text: &str, face: Face) -> Option<Widths>;

    /// Whether the diagram is still wanted. It's asked every few milliseconds, so whoever has little time can end a layout with it.
    fn go_on(&self) -> bool {
        true
    }
}

/// So many different texts are measured for one diagram, those included that were too long for a line.
pub const MOST_MEASURED: usize = 2_000;

/// All of them together have at most so many bytes. A source has 16 KB, and Rune can write a name of it more than once.
pub const MOST_MEASURED_BYTES: usize = 64 * 1024;

/// What was asked in one diagram, so that each text is measured once.
pub(crate) struct Asked<W> {
    words: W,
    known: RefCell<Known>,
    /// A text couldn't be measured, so there will be no drawing.
    is_missing: Cell<bool>,
}

#[derive(Default)]
struct Known {
    texts: HashMap<Key, Rc<Widths>>,
    bytes: usize,
}

/// The size by its bits, because a number with a point can't be looked up.
type Key = (String, u32, u16, bool, bool);

impl<W: Words> Asked<W> {
    pub(crate) fn new(words: W) -> Self {
        Self {
            words,
            known: RefCell::default(),
            is_missing: Cell::new(false),
        }
    }

    /// Whether a width was asked for that nobody could say.
    pub(crate) fn is_missing(&self) -> bool {
        self.is_missing.get()
    }

    /// `None` when the text can't be measured. Then the whole diagram isn't drawn.
    fn ask(&self, text: &str, face: Face) -> Option<Rc<Widths>> {
        let widths = self.ask_or_none(text, face);
        if widths.is_none() {
            self.is_missing.set(true);
        }
        widths
    }

    fn ask_or_none(&self, text: &str, face: Face) -> Option<Rc<Widths>> {
        if self.is_missing() {
            return None;
        }
        let key = (
            text.to_owned(),
            face.size.to_bits(),
            face.weight,
            face.is_slanted,
            face.is_code,
        );
        {
            let mut known = self.known.borrow_mut();
            if let Some(widths) = known.texts.get(&key) {
                return Some(Rc::clone(widths));
            }
            known.bytes += text.len();
            if known.texts.len() >= MOST_MEASURED || known.bytes > MOST_MEASURED_BYTES {
                return None;
            }
        }
        // Not held while the phone measures. Whatever it answers is looked at, because a wrong place would cut a letter in
        // two and end as a panic somewhere else.
        let widths = self.words.measure(text, face)?;
        let widths = Rc::new(is_right(text, &widths).then_some(widths)?);
        self.known
            .borrow_mut()
            .texts
            .insert(key, Rc::clone(&widths));
        Some(widths)
    }

    /// How wide a line is.
    pub(crate) fn width(&self, text: &str, face: Face) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let widths = self.ask(text, face);
        widths.map_or(0.0, |widths| {
            widths.breaks.last().map_or(0.0, |end| end.width)
        })
    }

    /// The lines of a text that are at most `most` wide. A single word can be wider.
    fn lines(
        &self,
        text: &str,
        style: TextStyle,
        spans: &[(Range<usize>, TextStyle)],
        most: Option<f32>,
    ) -> Option<Lines> {
        let height = style.line_px();
        let mut out = Lines::default();
        let mut begins = 0;
        for part in text.split('\n') {
            let bytes = begins..begins + part.len();
            begins = bytes.end + 1;
            let line = self.one_line(text, bytes.clone(), style, spans)?;
            for (bytes, width) in line.cut(bytes, most) {
                let top = out.lines.len() as f32 * height;
                let letters = line.ascent + line.descent;
                let foot = top + (height - letters) / 2.0 + line.ascent;
                out.size[0] = out.size[0].max(width);
                out.lines.push((bytes, foot));
            }
        }
        out.size[1] = out.lines.len() as f32 * height;
        Some(out)
    }

    /// All that is known of a line before it's cut, whose parts can be in different faces.
    fn one_line(
        &self,
        text: &str,
        line: Range<usize>,
        style: TextStyle,
        spans: &[(Range<usize>, TextStyle)],
    ) -> Option<Line> {
        let mut out = Line::default();
        let mut wide = 0.0;
        let mut is_ordinary = false;
        for (bytes, piece) in pieces(line.clone(), style, spans) {
            let widths = self.ask(&text[bytes.clone()], face_of(piece)?)?;
            // All lines of a text stand equally far apart, so the letters of the words say where a line stands, and only without any
            // those of the code.
            if out.breaks.is_empty() || (!is_ordinary && piece == style) {
                (out.ascent, out.descent) = (widths.ascent, widths.descent);
                is_ordinary = piece == style;
            }
            for place in &widths.breaks {
                let at = bytes.start + place.at;
                // The end of a piece is no place to break by itself: a full stop can come right behind the code.
                let is_place = at < bytes.end
                    || bytes.end == line.end
                    || text[..at].ends_with(char::is_whitespace);
                if is_place {
                    out.breaks.push(Break {
                        at,
                        width: wide + place.width,
                        seen: wide + place.seen,
                    });
                }
            }
            wide += widths.breaks.last().map_or(0.0, |end| end.width);
        }
        Some(out)
    }
}

/// Measured, but not yet cut.
#[derive(Default)]
struct Line {
    ascent: f32,
    descent: f32,
    /// Places in the whole text, and widths from the beginning of the line.
    breaks: Vec<Break>,
}

impl Line {
    /// The bytes of each line, and how wide it is. `all` is what is cut.
    fn cut(&self, all: Range<usize>, most: Option<f32>) -> Vec<(Range<usize>, f32)> {
        if self.breaks.is_empty() {
            return vec![(all, 0.0)];
        }
        let mut lines = Vec::new();
        let (mut begins, mut left) = (all.start, 0.0);
        let mut last: Option<Break> = None;
        for place in &self.breaks {
            // A hair more than `most` is a sum of rounded numbers and no word too many.
            let is_too_wide = most.is_some_and(|most| place.seen - left > most + 0.01);
            if let Some(end) = last.filter(|_| is_too_wide) {
                lines.push((begins..end.at, end.seen - left));
                (begins, left) = (end.at, end.width);
            }
            last = Some(*place);
        }
        if let Some(end) = last {
            lines.push((begins..end.at, end.seen - left));
        }
        lines
    }
}

/// The parts of a line, each in one style. None is empty.
fn pieces(
    line: Range<usize>,
    style: TextStyle,
    spans: &[(Range<usize>, TextStyle)],
) -> Vec<(Range<usize>, TextStyle)> {
    let mut out = Vec::new();
    let mut at = line.start;
    for (span, its) in spans {
        let (start, end) = (span.start.max(at), span.end.min(line.end));
        if start < end {
            out.push((at..start, style));
            out.push((start..end, *its));
            at = end;
        }
    }
    out.push((at..line.end, style));
    out.retain(|(bytes, _)| !bytes.is_empty());
    out
}

fn face_of(style: TextStyle) -> Option<Face> {
    Some(Face {
        size: style.size,
        weight: style.weight.round() as u16,
        is_slanted: style.italic,
        is_code: match style.family {
            Family::Sans => false,
            Family::Mono | Family::SystemMono => true,
            // Rune names one only if its caller has chosen it, and we choose none.
            Family::Named(_) => return None,
        },
    })
}

impl<W: Words> Measure for Asked<W> {
    fn measure(
        &self,
        text: &str,
        style: TextStyle,
        spans: &[(Range<usize>, TextStyle)],
        max_width: Option<f32>,
    ) -> Lines {
        // Without an answer `go_on` says no from here on.
        let lines = self.lines(text, style, spans, max_width);
        if lines.is_none() {
            self.is_missing.set(true);
        }
        lines.unwrap_or_default()
    }

    fn go_on(&self) -> bool {
        !self.is_missing() && self.words.go_on()
    }
}

/// Nothing but real numbers and places between two letters, in their order, up to the end of the text.
fn is_right(text: &str, widths: &Widths) -> bool {
    let is_length = |number: f32| number.is_finite() && number >= 0.0;
    let mut last = 0;
    for place in &widths.breaks {
        let is_right = place.at > last
            && text.is_char_boundary(place.at)
            && is_length(place.width)
            && is_length(place.seen);
        if !is_right {
            return false;
        }
        last = place.at;
    }
    last == text.len() && is_length(widths.ascent) && is_length(widths.descent)
}
