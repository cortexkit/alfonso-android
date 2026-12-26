//! The signs of XML, as far as Rune writes them: elements, attributes and texts. Remarks, instructions, declarations and
//! anything that isn't well formed end the reading.

use std::borrow::Cow;

use super::attributes::{Attributes, is_space};

pub(super) enum Part<'a> {
    Begin {
        name: &'a str,
        attributes: Attributes<'a>,
    },
    /// Never empty. Two can follow each other.
    Text(String),
    /// The end of the element that began last.
    End,
}

/// Gives the parts one after the other, and a `None` in place of the first one that is wrong.
pub(super) struct Xml<'a> {
    rest: &'a str,
    /// The names of the elements that are open.
    open: Vec<&'a str>,
    /// The element that was given last is empty, `<path/>`, so its end comes next.
    is_empty: bool,
    has_failed: bool,
}

impl<'a> Xml<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            rest: text,
            open: Vec::new(),
            is_empty: false,
            has_failed: false,
        }
    }

    fn part(&mut self) -> Option<Part<'a>> {
        if self.is_empty {
            self.is_empty = false;
            return Some(Part::End);
        }
        let Some(inside) = self.rest.strip_prefix('<') else {
            let end = self.rest.find('<').unwrap_or(self.rest.len());
            let (text, rest) = self.rest.split_at(end);
            self.rest = rest;
            // This row of signs ends another kind of text and may not stand in an ordinary one.
            return if text.contains("]]>") {
                None
            } else {
                Some(Part::Text(plain(text)?.into_owned()))
            };
        };
        if let Some(end) = inside.strip_prefix('/') {
            let (name, rest) = end.split_once('>')?;
            self.rest = rest;
            return (self.open.pop()? == name.trim_end_matches(is_blank)).then_some(Part::End);
        }
        let name;
        (name, self.rest) = name_of(inside)?;
        let mut attributes: Vec<(&str, Cow<'_, str>)> = Vec::new();
        loop {
            let rest = self.rest.trim_start_matches(is_blank);
            if let Some(rest) = rest.strip_prefix("/>") {
                self.is_empty = true;
                self.rest = rest;
                break;
            }
            if let Some(rest) = rest.strip_prefix('>') {
                self.open.push(name);
                self.rest = rest;
                break;
            }
            if rest.len() == self.rest.len() {
                return None;
            }
            let (attribute, rest) = name_of(rest)?;
            let rest = rest
                .trim_start_matches(is_blank)
                .strip_prefix('=')?
                .trim_start_matches(is_blank);
            let mark = rest
                .chars()
                .next()
                .filter(|sign| matches!(sign, '"' | '\''))?;
            let (value, rest) = rest[1..].split_once(mark)?;
            if value.contains('<') || attributes.iter().any(|(known, _)| *known == attribute) {
                return None;
            }
            attributes.push((attribute, plain(value)?));
            self.rest = rest;
        }
        Some(Part::Begin {
            name,
            attributes: Attributes(attributes),
        })
    }
}

impl<'a> Iterator for Xml<'a> {
    type Item = Option<Part<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.has_failed || self.rest.is_empty() && !self.is_empty {
            return None;
        }
        let part = self.part();
        self.has_failed = part.is_none();
        Some(part)
    }
}

fn is_blank(sign: char) -> bool {
    u8::try_from(sign).is_ok_and(is_space)
}

/// Rune's names have only these signs.
fn name_of(text: &str) -> Option<(&str, &str)> {
    let end = text.find(|sign: char| !sign.is_ascii_alphanumeric() && sign != '-')?;
    let is_name = text.starts_with(|sign: char| sign.is_ascii_alphabetic());
    is_name.then(|| text.split_at(end))
}

/// The text without the short forms for signs: `&amp;`, `&#39;`, `&#x26;`.
fn plain(text: &str) -> Option<Cow<'_, str>> {
    if !text.chars().all(is_allowed) {
        return None;
    }
    if !text.contains('&') {
        return Some(Cow::Borrowed(text));
    }
    let mut found = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, behind)) = rest.split_once('&') {
        let (name, behind) = behind.split_once(';')?;
        found.push_str(before);
        found.push(match name {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let digits = name.strip_prefix('#')?;
                let (digits, base) = digits
                    .strip_prefix('x')
                    .map_or((digits, 10), |digits| (digits, 16));
                // Rust also takes a sign in front.
                if digits.starts_with('+') {
                    return None;
                }
                char::from_u32(u32::from_str_radix(digits, base).ok()?)
                    .filter(|sign| is_allowed(*sign))?
            }
        });
        rest = behind;
    }
    found.push_str(rest);
    Some(Cow::Owned(found))
}

/// XML has no place for the signs that steer old printers.
fn is_allowed(sign: char) -> bool {
    !matches!(sign, '\0'..='\x08' | '\x0B' | '\x0C' | '\x0E'..='\x1F' | '\u{FFFE}' | '\u{FFFF}')
}
