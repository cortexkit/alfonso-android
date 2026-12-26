//! What a drawing consists of.

use std::fmt;

use crate::Face;

/// A color with how much of it covers what lies below, as Android writes it: `0xAARRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u32);

/// A finished diagram: what to draw, one after the other. Places count from the upper left corner, and nothing outside of
/// [`size`](Self::size) is to be seen. The ground is left free.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// Its width and height.
    pub size: [f32; 2],
    /// What comes later lies on what came before.
    pub items: Vec<Item>,
}

/// One thing in a [`Drawing`].
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// Lines, filled or drawn or both.
    Shape(Shape),
    /// A line of text.
    Text(Text),
}

/// Lines, filled or drawn or both.
#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    /// They're filled together. Where they turn around a point more often than not at all, it's inside.
    pub contours: Vec<Contour>,
    /// What it's filled with.
    pub fill: Option<Color>,
    /// How its lines are drawn, on top of what is filled.
    pub stroke: Option<Stroke>,
}

/// Points that a straight line goes through.
#[derive(Clone, Debug, PartialEq)]
pub struct Contour {
    /// At least one.
    pub points: Vec<[f32; 2]>,
    /// The line goes back from the last to the first.
    pub is_closed: bool,
}

/// How a line is drawn. Where two parts meet in a sharp corner of [`Ends::Plain`], it's cut at four times its width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// Its color.
    pub color: Color,
    /// More than zero.
    pub width: f32,
    /// How it ends.
    pub ends: Ends,
    /// How two parts of it meet.
    pub corners: Ends,
}

/// The shape of an end or of a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    /// An end right at the last point. A corner that comes to a point.
    Plain,
    /// Round.
    Round,
    /// An end that goes on for half a width. A corner that is cut off.
    Square,
}

/// A line of text.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    /// Where it begins at the left, and the line that its letters stand on.
    pub at: [f32; 2],
    /// The whole line is drawn in this size, from `at` on. The letters were measured in the size of their face, and only
    /// what is drawn that way and then made smaller has the measured width.
    pub scale: f32,
    /// The color of all pieces.
    pub color: Color,
    /// Next to each other. Mostly it's one.
    pub pieces: Vec<Piece>,
    /// The line before this one belongs to the same words, which were too long for one line. Whoever reads them aloud reads
    /// them together.
    pub goes_on: bool,
}

/// A part of a line that is written in one way.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// The words.
    pub text: String,
    /// How they're written.
    pub face: Face,
    /// How far to the right of the line's beginning it stands, before the line is made smaller.
    pub x: f32,
}

/// One line for each item, for tests and for whoever looks for a mistake.
impl fmt::Display for Drawing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} x {}", self.size[0], self.size[1])?;
        for item in &self.items {
            match item {
                Item::Shape(shape) => {
                    write!(f, "shape")?;
                    if let Some(Color(color)) = shape.fill {
                        write!(f, " filled {color:08x}")?;
                    }
                    if let Some(Stroke {
                        color: Color(color),
                        width,
                        ends,
                        corners,
                    }) = shape.stroke
                    {
                        write!(f, " drawn {color:08x} {width} {ends:?} {corners:?}")?;
                    }
                    for contour in &shape.contours {
                        write!(f, " {}", if contour.is_closed { "closed" } else { "open" })?;
                        for [x, y] in &contour.points {
                            write!(f, " {x},{y}")?;
                        }
                    }
                }
                Item::Text(text) => {
                    let [x, y] = text.at;
                    let goes_on = if text.goes_on { " goes on" } else { "" };
                    write!(
                        f,
                        "text {x},{y} x{} {:08x}{goes_on}",
                        text.scale, text.color.0
                    )?;
                    for Piece { text, face, x } in &text.pieces {
                        write!(f, " [{x} {} {}", face.size, face.weight)?;
                        if face.is_slanted {
                            write!(f, " slanted")?;
                        }
                        if face.is_code {
                            write!(f, " code")?;
                        }
                        write!(f, " {text:?}]")?;
                    }
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
