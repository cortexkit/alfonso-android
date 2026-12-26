//! Reads the SVG that Rune writes, and only that: the few elements, attributes and forms of numbers that a diagram of Rune has.
//! Everything else is refused, because a part that's left out would be a wrong drawing.
//!
//! | File | What it has |
//! |---|---|
//! | `mod` | the elements and how they lie in each other |
//! | `attributes` | what stands in them: numbers, colors, paths, places |
//! | `xml` | the signs of XML |

mod attributes;
mod xml;

use attributes::Attributes;
use xml::{Part, Xml};

use crate::layout::{MOST_SHAPES, MOST_TEXTS};
use crate::words::{Asked, Words};
use crate::{Color, Drawing, Face, Item, Piece, Shape, Text};

/// More bytes than any diagram has that a phone could show.
const LONGEST: usize = 2 * 1024 * 1024;

/// No drawing is wider or higher.
const LARGEST_SIDE: f64 = 4_096.0;

const NAMESPACE: &str = "http://www.w3.org/2000/svg";

/// How the places inside of an element become places in the drawing: made smaller, then moved.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Moved {
    scale: f64,
    by: [f64; 2],
}

impl Moved {
    const NOT: Self = Self {
        scale: 1.0,
        by: [0.0, 0.0],
    };

    fn place(self, [x, y]: [f64; 2]) -> [f64; 2] {
        [x * self.scale + self.by[0], y * self.scale + self.by[1]]
    }

    fn inside(self, inner: Self) -> Self {
        Self {
            scale: self.scale * inner.scale,
            by: self.place(inner.by),
        }
    }
}

/// Where a line of text stands at its place.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Anchor {
    Start,
    Middle,
    End,
}

/// What the attributes of a text say.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Style {
    face: Face,
    color: Option<Color>,
    anchor: Anchor,
}

/// The elements that are open, from the outside to the inside.
enum Open {
    Svg,
    Group(Moved),
    Path,
    /// A text of one line. It has its place itself.
    Line(Line),
    /// A text of several lines. Each has a place of its own.
    Lines {
        style: Style,
        count: usize,
    },
    /// One of these lines.
    LineOfLines(Line),
    /// Code within a line.
    Code {
        text: String,
        size: f64,
    },
}

struct Line {
    style: Style,
    at: [f64; 2],
    pieces: Vec<(String, Face)>,
}

impl Line {
    fn add(&mut self, text: String, face: Face) {
        match self.pieces.last_mut() {
            Some((words, last)) if *last == face => words.push_str(&text),
            _ if text.is_empty() => {}
            _ => self.pieces.push((text, face)),
        }
    }
}

struct Reader<'a, W> {
    asked: &'a Asked<W>,
    items: Vec<Item>,
    shapes: usize,
    texts: usize,
}

/// `None` if there's anything in it that isn't known.
pub(crate) fn read<W: Words>(svg: &str, asked: &Asked<W>) -> Option<Drawing> {
    if svg.len() > LONGEST {
        return None;
    }
    let mut size = None;
    let mut open: Vec<Open> = Vec::new();
    let mut reader = Reader {
        asked,
        items: Vec::new(),
        shapes: 0,
        texts: 0,
    };
    for part in Xml::new(svg) {
        match part? {
            Part::Begin { name, attributes } => {
                let next = if open.is_empty() {
                    if name != "svg" || size.is_some() {
                        return None;
                    }
                    size = Some(attributes::size(&attributes)?);
                    Open::Svg
                } else {
                    let moved = moved(&open);
                    reader.begin(open.last_mut()?, moved, name, &attributes)?
                };
                open.push(next);
            }
            Part::Text(text) => match open.last_mut() {
                Some(Open::Line(line) | Open::LineOfLines(line)) => {
                    let face = line.style.face;
                    line.add(text, face);
                }
                Some(Open::Code { text: code, .. }) => code.push_str(&text),
                _ if text.bytes().all(attributes::is_space) => {}
                _ => return None,
            },
            // That it's the end of the right one has been looked at already.
            Part::End => {
                let closed = open.pop()?;
                let moved = moved(&open);
                reader.end(closed, open.last_mut(), moved)?;
            }
        }
    }
    let size = size.filter(|_| open.is_empty())?;
    Some(Drawing {
        size: size.map(|side| side as f32),
        items: reader.items,
    })
}

fn moved(open: &[Open]) -> Moved {
    let groups = open.iter().rev();
    let mut groups = groups.filter_map(|open| {
        if let Open::Group(moved) = open {
            Some(*moved)
        } else {
            None
        }
    });
    groups.next().unwrap_or(Moved::NOT)
}

impl<W: Words> Reader<'_, W> {
    fn begin(
        &mut self,
        around: &mut Open,
        moved: Moved,
        name: &str,
        attributes: &Attributes<'_>,
    ) -> Option<Open> {
        match (around, name) {
            (Open::Svg | Open::Group(_), "g") => {
                let moved = moved.inside(attributes::moved(attributes)?);
                let is_real = moved.scale > 0.0 && moved.by.iter().all(|by| by.is_finite());
                is_real.then_some(Open::Group(moved))
            }
            (Open::Svg | Open::Group(_), "path") => {
                self.shapes += 1;
                if self.shapes > MOST_SHAPES {
                    return None;
                }
                let shape = attributes::shape(attributes, moved)?;
                self.items.extend(shape.map(Item::Shape));
                Some(Open::Path)
            }
            (Open::Svg | Open::Group(_), "text") => {
                self.count_a_text()?;
                let style = attributes::style(attributes)?;
                let x = attributes.number("x")?;
                match attributes.get("y") {
                    Some(_) => {
                        let at = [x, attributes.number("y")?];
                        Some(Open::Line(Line {
                            style,
                            at,
                            pieces: Vec::new(),
                        }))
                    }
                    None => Some(Open::Lines { style, count: 0 }),
                }
            }
            (Open::Lines { style, count }, "tspan") => {
                self.count_a_text()?;
                *count += 1;
                attributes.only(&["x", "y"])?;
                let at = [attributes.number("x")?, attributes.number("y")?];
                Some(Open::LineOfLines(Line {
                    style: *style,
                    at,
                    pieces: Vec::new(),
                }))
            }
            (Open::Line(_) | Open::LineOfLines(_), "tspan") => {
                attributes.only(&["font-family", "font-size"])?;
                let is_code = attributes::is_code(attributes.get("font-family")?)?;
                let size = attributes.number("font-size").filter(|size| *size > 0.0)?;
                is_code.then_some(Open::Code {
                    text: String::new(),
                    size,
                })
            }
            _ => None,
        }
    }

    fn end(&mut self, closed: Open, around: Option<&mut Open>, moved: Moved) -> Option<()> {
        match (closed, around) {
            (Open::Line(line), _) => self.line(line, moved, false),
            (Open::LineOfLines(line), Some(Open::Lines { count, .. })) => {
                let goes_on = *count > 1;
                self.line(line, moved, goes_on)
            }
            (Open::Lines { count, .. }, _) => (count > 0).then_some(()),
            (Open::Code { text, size }, Some(Open::Line(line) | Open::LineOfLines(line))) => {
                let face = Face {
                    size: size as f32,
                    is_code: true,
                    ..line.style.face
                };
                line.add(text, face);
                Some(())
            }
            (Open::Svg | Open::Group(_) | Open::Path, _) => Some(()),
            _ => None,
        }
    }

    fn count_a_text(&mut self) -> Option<()> {
        self.texts += 1;
        (self.texts <= MOST_TEXTS).then_some(())
    }

    /// Finds out where the line begins. An SVG can name its middle or its end instead, and only here its width is known.
    fn line(&mut self, line: Line, moved: Moved, goes_on: bool) -> Option<()> {
        let Line {
            style,
            at: [x, y],
            mut pieces,
        } = line;
        // A line that was wrapped ends with the space where it was. In the middle of its box it would stand too far left.
        if let Some((last, _)) = pieces.last_mut() {
            last.truncate(last.trim_end().len());
        }
        pieces.retain(|(text, _)| !text.is_empty());
        let Some(color) = style.color.filter(|_| !pieces.is_empty()) else {
            return Some(());
        };
        let mut width = 0.0;
        let mut found = Vec::with_capacity(pieces.len());
        for (text, face) in pieces {
            let piece_width = self.asked.width(&text, face);
            found.push(Piece {
                text,
                face,
                x: width,
            });
            width += piece_width;
        }
        let left = match style.anchor {
            Anchor::Start => x,
            Anchor::Middle => x - f64::from(width) / 2.0,
            Anchor::End => x - f64::from(width),
        };
        let at = moved.place([left, y]).map(|place| place as f32);
        let text = Text {
            at,
            scale: moved.scale as f32,
            color,
            pieces: found,
            goes_on,
        };
        self.items.push(Item::Text(text));
        Some(())
    }
}

/// Whether anything of a shape is to be seen.
fn is_seen(shape: &Shape) -> bool {
    shape.fill.is_some() || shape.stroke.is_some()
}
