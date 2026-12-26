//! The names of the finished pictures. They're made and read here and nowhere else.

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use phone_views::Mood;

/// What a Fonso can look like, the calm one first: it's the best stand-in for another.
pub(crate) const MOODS: [Mood; 5] = [
    Mood::Neutral,
    Mood::Working,
    Mood::Waiting,
    Mood::Blocked,
    Mood::Sleepy,
];

/// The words are part of the files' names, so they never change.
fn word(mood: Mood) -> &'static str {
    match mood {
        Mood::Neutral => "neutral",
        Mood::Working => "working",
        Mood::Waiting => "waiting",
        Mood::Blocked => "blocked",
        Mood::Sleepy => "sleepy",
    }
}

/// Whether this can be a fingerprint: 8 to 64 small hexadecimal digits.
///
/// It comes from a computer and becomes part of a file's name. So nothing else may stand in it, above all no `/`.
pub(crate) fn is_fingerprint(text: &str) -> bool {
    (8..=64).contains(&text.len())
        && (text.bytes()).all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether two files show the same creature, perhaps in another mood or size.
pub fn are_of_the_same_creature(one: &str, other: &str) -> bool {
    let creature = |name: &str| Picture::from_name(name).map(|picture| picture.fingerprint);
    creature(one).is_some_and(|one| creature(other) == Some(one))
}

/// How a genome is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shape {
    pub mood: Mood,
    pub pixels: u32,
    pub shadow: bool,
}

impl Shape {
    /// The bytes of the finished file: a head of eight, and four for each pixel.
    pub fn bytes(self) -> u64 {
        8 + 4 * u64::from(self.pixels) * u64::from(self.pixels)
    }
}

impl Hash for Shape {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (word(self.mood), self.pixels, self.shadow).hash(state);
    }
}

/// One finished picture, or one that could be made.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Picture {
    pub fingerprint: Arc<str>,
    pub shape: Shape,
}

impl Picture {
    pub fn name(&self) -> Arc<str> {
        let Shape {
            mood,
            pixels,
            shadow,
        } = self.shape;
        let end = if shadow { "" } else { "-n" };
        format!("{}-{}-{pixels}{end}", self.fingerprint, word(mood)).into()
    }

    /// The picture that has this name. `None` for everything that [`name`](Self::name) doesn't write.
    pub fn from_name(name: &str) -> Option<Self> {
        let mut parts = name.split('-');
        let fingerprint = parts.next().filter(|text| is_fingerprint(text))?;
        let mood = parts.next()?;
        let pixels = parts.next()?;
        let picture = Self {
            fingerprint: fingerprint.into(),
            shape: Shape {
                mood: MOODS.into_iter().find(|one| word(*one) == mood)?,
                pixels: pixels.parse().ok().filter(|pixels| *pixels > 0)?,
                shadow: parts.next().is_none(),
            },
        };
        // "+64" and "064" are numbers, too.
        (*picture.name() == *name).then_some(picture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_says_everything_and_is_read_again() {
        for (mood, shadow, name) in [
            (Mood::Neutral, true, "0123456789abcdef-neutral-128"),
            (Mood::Sleepy, false, "0123456789abcdef-sleepy-128-n"),
        ] {
            let picture = Picture {
                fingerprint: "0123456789abcdef".into(),
                shape: Shape {
                    mood,
                    pixels: 128,
                    shadow,
                },
            };
            assert_eq!(&*picture.name(), name);
            assert_eq!(Picture::from_name(name), Some(picture));
        }
    }

    #[test]
    fn nothing_else_is_a_name() {
        for name in [
            "",
            "0123456789abcdef",
            "0123456789abcdef-neutral",
            "0123456789abcdef-happy-128",
            "0123456789abcdef-neutral-0",
            "0123456789abcdef-neutral-0128",
            "0123456789abcdef-neutral-+128",
            "0123456789abcdef-neutral-99999999999",
            "0123456789abcdef-neutral-128-x",
            "0123456789abcdef-neutral-128-n-n",
            "0123456789abcdef-neutral-128.new",
            "0123456789ABCDEF-neutral-128",
            "../../databases-neutral-128",
            "0123-neutral-128",
        ] {
            assert_eq!(Picture::from_name(name), None, "{name}");
        }
    }
}
