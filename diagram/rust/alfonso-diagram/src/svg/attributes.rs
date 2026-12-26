//! What stands in the elements: numbers, colors, paths, places.

use std::borrow::Cow;

use super::{Anchor, LARGEST_SIDE, Moved, NAMESPACE, Style, is_seen};
use crate::{Color, Contour, Ends, Face, Shape, Stroke};

/// The attributes of an element.
pub(super) struct Attributes<'a>(pub(super) Vec<(&'a str, Cow<'a, str>)>);

impl Attributes<'_> {
    pub(super) fn get(&self, name: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, value)| &**value)
    }

    /// `None` when there's any other.
    pub(super) fn only(&self, names: &[&str]) -> Option<()> {
        self.0
            .iter()
            .all(|(name, _)| names.contains(name))
            .then_some(())
    }

    pub(super) fn number(&self, name: &str) -> Option<f64> {
        let [number] = numbers(self.get(name)?)?;
        Some(number)
    }
}

/// The size of the whole drawing.
pub(super) fn size(attributes: &Attributes<'_>) -> Option<[f64; 2]> {
    attributes.only(&["width", "height", "viewBox", "xmlns"])?;
    let is_side = |side: &f64| *side > 0.0 && *side <= LARGEST_SIDE;
    let width = attributes.number("width").filter(is_side)?;
    let height = attributes.number("height").filter(is_side)?;
    let is_right = attributes.get("xmlns").is_none_or(|name| name == NAMESPACE)
        && numbers(attributes.get("viewBox")?)? == [0.0, 0.0, width, height];
    is_right.then_some([width, height])
}

/// `translate(1 2)`, `scale(0.9)`, or both in this order.
pub(super) fn moved(attributes: &Attributes<'_>) -> Option<Moved> {
    attributes.only(&["transform"])?;
    let Some(mut rest) = attributes.get("transform") else {
        return Some(Moved::NOT);
    };
    let mut moved = Moved::NOT;
    if let Some(inside) = rest.strip_prefix("translate(") {
        let (by, behind) = inside.split_once(')')?;
        moved.by = numbers(by)?;
        rest = behind
            .strip_prefix(' ')
            .filter(|behind| !behind.is_empty())
            .unwrap_or(behind);
        if rest.is_empty() {
            return Some(moved);
        }
    }
    let inside = rest.strip_prefix("scale(")?.strip_suffix(')')?;
    let [scale] = numbers(inside)?;
    moved.scale = scale;
    (scale > 0.0 && scale <= 1.0).then_some(moved)
}

/// The outer `None` is for what isn't known, the inner one for what nobody would see.
pub(super) fn shape(attributes: &Attributes<'_>, moved: Moved) -> Option<Option<Shape>> {
    attributes.only(&[
        "d",
        "fill",
        "fill-opacity",
        "stroke",
        "stroke-opacity",
        "stroke-width",
        "stroke-linecap",
        "stroke-linejoin",
    ])?;
    let contours = path(attributes.get("d")?, moved)?;
    let fill = color(
        attributes.get("fill").unwrap_or("#000000"),
        covers(attributes, "fill-opacity")?,
    )?;
    let line = color(
        attributes.get("stroke").unwrap_or("none"),
        covers(attributes, "stroke-opacity")?,
    )?;
    let width = if attributes.get("stroke-width").is_some() {
        attributes.number("stroke-width")?
    } else {
        1.0
    };
    if width < 0.0 {
        return None;
    }
    let ends = match attributes.get("stroke-linecap").unwrap_or("butt") {
        "butt" => Ends::Plain,
        "round" => Ends::Round,
        "square" => Ends::Square,
        _ => return None,
    };
    let corners = match attributes.get("stroke-linejoin").unwrap_or("miter") {
        "miter" => Ends::Plain,
        "round" => Ends::Round,
        "bevel" => Ends::Square,
        _ => return None,
    };
    let width = (width * moved.scale) as f32;
    // For Android a line of the width 0 is a thin one and not none.
    let stroke = line.filter(|_| width > 0.0).map(|color| Stroke {
        color,
        width,
        ends,
        corners,
    });
    let shape = Shape {
        contours,
        fill,
        stroke,
    };
    Some(is_seen(&shape).then_some(shape))
}

pub(super) fn style(attributes: &Attributes<'_>) -> Option<Style> {
    attributes.only(&[
        "x",
        "y",
        "fill",
        "fill-opacity",
        "font-family",
        "font-size",
        "font-style",
        "font-weight",
        "text-anchor",
    ])?;
    let size = attributes.number("font-size").filter(|size| *size > 0.0)?;
    let covers = covers(attributes, "fill-opacity")?;
    let weight = match attributes.get("font-weight").unwrap_or("normal") {
        "normal" => 400,
        "bold" => 700,
        number if number.len() == 3 && number.bytes().all(|sign| sign.is_ascii_digit()) => {
            number.parse().ok()?
        }
        _ => return None,
    };
    let is_slanted = match attributes.get("font-style").unwrap_or("normal") {
        "normal" => false,
        "italic" => true,
        _ => return None,
    };
    let anchor = match attributes.get("text-anchor").unwrap_or("start") {
        "start" => Anchor::Start,
        "middle" => Anchor::Middle,
        "end" => Anchor::End,
        _ => return None,
    };
    let is_code = attributes.get("font-family").map_or(Some(false), is_code)?;
    let face = Face {
        size: size as f32,
        weight,
        is_slanted,
        is_code,
    };
    let color = color(attributes.get("fill").unwrap_or("#000000"), covers)?;
    (100..=900).contains(&weight).then_some(Style {
        face,
        color,
        anchor,
    })
}

/// Rune knows two typefaces, one for words and one for code, and writes what a browser takes for each. A name of any other
/// is `None`.
pub(super) fn is_code(family: &str) -> Option<bool> {
    match family.split(',').next()? {
        "system-ui" => Some(false),
        "ui-monospace" => Some(true),
        _ => None,
    }
}

/// How much of what lies below a color covers: from 0 to 1, and all of it if nothing is said.
fn covers(attributes: &Attributes<'_>, name: &str) -> Option<f64> {
    if attributes.get(name).is_none() {
        return Some(1.0);
    }
    attributes
        .number(name)
        .filter(|covers| (0.0..=1.0).contains(covers))
}

/// The outer `None` is for what isn't known, the inner one for no color.
fn color(value: &str, covers: f64) -> Option<Option<Color>> {
    if value == "none" {
        return Some(None);
    }
    let digits = value.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    // `from_str_radix` also takes a sign.
    if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let covers = (covers * 255.0).round() as u32;
    let color = Color(covers << 24 | u32::from_str_radix(digits, 16).ok()?);
    Some((covers > 0).then_some(color))
}

/// `M` for a new line, `L` for a line to a point, `Z` for back to the first. Rune writes everything round as many short
/// lines.
fn path(value: &str, moved: Moved) -> Option<Vec<Contour>> {
    let mut signs = Signs(value.as_bytes());
    signs.skip_space();
    if signs.next() != Some(b'M') {
        return None;
    }
    let mut contours: Vec<Contour> = Vec::new();
    while signs.next().is_some() {
        if signs.take(b'Z') {
            contours.last_mut()?.is_closed = true;
            signs.skip_space();
            continue;
        }
        let mut is_new = signs.take(b'M');
        if !is_new && !signs.take(b'L') {
            return None;
        }
        signs.skip_space();
        loop {
            let x = signs.number()?;
            // Numbers may also stand together when a sign or a point shows where the next one begins.
            signs.separator();
            let y = signs.number()?;
            let point = moved.place([x, y]).map(|place| place as f32);
            if !point.iter().all(|place| place.is_finite()) {
                return None;
            }
            match contours.last_mut() {
                // More pairs behind an `M` are lines.
                Some(contour) if !is_new && !contour.is_closed => contour.points.push(point),
                // Behind a `Z` it goes on at the point where the closed line began.
                Some(contour) if !is_new => {
                    let points = vec![contour.points[0], point];
                    contours.push(Contour {
                        points,
                        is_closed: false,
                    });
                }
                _ => contours.push(Contour {
                    points: vec![point],
                    is_closed: false,
                }),
            }
            is_new = false;
            signs.skip_space();
            if signs.take(b',') {
                signs.skip_space();
                if !signs.starts_number() {
                    return None;
                }
            }
            if !signs.starts_number() {
                break;
            }
        }
    }
    Some(contours)
}

pub(super) fn is_space(sign: u8) -> bool {
    matches!(sign, b' ' | b'\t' | b'\n' | b'\r')
}

/// Exactly so many numbers, with spaces or commas between them.
fn numbers<const COUNT: usize>(value: &str) -> Option<[f64; COUNT]> {
    let mut signs = Signs(value.as_bytes());
    let mut numbers = [0.0; COUNT];
    signs.skip_space();
    for (at, number) in numbers.iter_mut().enumerate() {
        if at > 0 && !signs.separator() {
            return None;
        }
        *number = signs.number()?;
    }
    signs.skip_space();
    signs.next().is_none().then_some(numbers)
}

/// Goes through the numbers as SVG writes them. Rust alone would also read "nan" and "inf".
struct Signs<'a>(&'a [u8]);

impl Signs<'_> {
    fn next(&self) -> Option<u8> {
        self.0.first().copied()
    }

    fn take(&mut self, sign: u8) -> bool {
        let is_there = self.next() == Some(sign);
        if is_there {
            self.0 = &self.0[1..];
        }
        is_there
    }

    fn skip(&mut self, is_it: impl Fn(u8) -> bool) -> bool {
        let count = self.0.iter().take_while(|sign| is_it(**sign)).count();
        self.0 = &self.0[count..];
        count > 0
    }

    fn skip_space(&mut self) -> bool {
        self.skip(is_space)
    }

    /// Spaces, a comma, or both.
    fn separator(&mut self) -> bool {
        let has_space = self.skip_space();
        let has_comma = self.take(b',');
        if has_comma {
            self.skip_space();
        }
        has_space || has_comma
    }

    fn starts_number(&self) -> bool {
        self.next()
            .is_some_and(|sign| sign.is_ascii_digit() || matches!(sign, b'+' | b'-' | b'.'))
    }

    fn sign(&mut self) {
        if !self.take(b'+') {
            self.take(b'-');
        }
    }

    fn digits(&mut self) -> bool {
        self.skip(|sign| sign.is_ascii_digit())
    }

    fn number(&mut self) -> Option<f64> {
        let begins = self.0;
        self.sign();
        let has_whole = self.digits();
        let has_part = self.take(b'.') && self.digits();
        if !has_whole && !has_part {
            return None;
        }
        if self.take(b'e') || self.take(b'E') {
            self.sign();
            if !self.digits() {
                return None;
            }
        }
        let number = &begins[..begins.len() - self.0.len()];
        let number: f64 = std::str::from_utf8(number).ok()?.parse().ok()?;
        number.is_finite().then_some(number)
    }
}
