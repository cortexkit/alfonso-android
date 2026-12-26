//! The name under which other devices and people see this phone, also when they are asked to approve something.
//!
//! It's made here for whatever it comes from: what Android says about the phone, and what the person types.

use unicode_normalization::UnicodeNormalization as _;
use unicode_segmentation::UnicodeSegmentation as _;

/// In bytes of UTF-8. The account's service takes no longer one.
const LONGEST: usize = 64;

/// What Android says about the phone, unchanged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GivenNames {
    /// The name that the person has given the phone in Android's settings.
    pub by_person: Option<String>,
    /// The maker.
    pub maker: String,
    /// The model.
    pub model: String,
}

impl GivenNames {
    /// The name that the person has given the phone. Without one, it's the maker and the model.
    pub fn name(&self) -> String {
        let by_person = self.by_person.as_deref().and_then(cleaned);
        by_person
            .or_else(|| cleaned(&self.maker_and_model()))
            .unwrap_or_default()
    }

    /// Many models already start with the name of their maker.
    fn maker_and_model(&self) -> String {
        let (maker, model) = (&self.maker, &self.model);
        if model.to_lowercase().starts_with(&maker.to_lowercase()) {
            model.clone()
        } else {
            format!("{maker} {model}")
        }
    }
}

/// The name as the account's service takes it in every place: at most [`LONGEST`] bytes, with a letter and its accent as one character
/// where Unicode has one (NFC), without control characters and without "|". `None` when nothing is left to read.
///
/// Also without the marks that turn the direction of writing, which the service doesn't refuse: this name stands on the approval pages
/// of other people, and with such a mark it could look like another one there.
pub(crate) fn cleaned(name: &str) -> Option<String> {
    let kept = name
        .chars()
        .filter(|sign| !sign.is_control() && !turns_text(*sign))
        .map(|sign| if sign == '|' { '/' } else { sign });
    // After the removal: a letter and its accent can stand on both sides of what is removed.
    let shown: String = kept.nfc().collect();
    let name = beginning(shown.trim()).trim();
    (!name.is_empty()).then(|| name.to_owned())
}

fn turns_text(sign: char) -> bool {
    matches!(sign, '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// As much of the name as fits. It ends after a whole visible character: one emoji can be made of several code points.
fn beginning(name: &str) -> &str {
    let ends = name
        .grapheme_indices(true)
        .map(|(at, visible)| at + visible.len());
    let end = ends.take_while(|end| *end <= LONGEST).last();
    &name[..end.unwrap_or(0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(by_person: Option<&str>, maker: &str, model: &str) -> String {
        GivenNames {
            by_person: by_person.map(str::to_owned),
            maker: maker.to_owned(),
            model: model.to_owned(),
        }
        .name()
    }

    fn named(by_person: &str) -> String {
        name(Some(by_person), "Xiaomi", "POCO C71")
    }

    #[test]
    fn the_name_of_the_person_counts() {
        assert_eq!(named(" Mina's phone\n"), "Mina's phone");
    }

    #[test]
    fn without_one_its_maker_and_model() {
        assert_eq!(name(None, "Xiaomi", "POCO C71"), "Xiaomi POCO C71");
        for nothing in ["", "  ", "\u{202E}\u{7}"] {
            assert_eq!(named(nothing), "Xiaomi POCO C71");
        }
    }

    #[test]
    fn the_maker_isnt_repeated() {
        assert_eq!(name(None, "nokia", "Nokia G22"), "Nokia G22");
    }

    #[test]
    fn marks_that_hide_or_turn_text_are_left_out() {
        let marks = "\u{200E}\u{200F}\u{202A}\u{202B}\u{202C}\u{202D}\u{202E}\u{2066}\u{2067}\u{2068}\u{2069}";
        assert_eq!(named(&format!("ph\0o{marks}\u{85}ne")), "phone");
    }

    #[test]
    fn the_service_takes_no_vertical_line() {
        assert_eq!(named("Mina | work"), "Mina / work");
    }

    #[test]
    fn an_accent_is_written_in_one_way() {
        assert_eq!(named("Zoe\u{301}'s phone"), "Zo\u{E9}'s phone");
        assert_eq!(named("Zoe\u{202E}\u{301}"), "Zo\u{E9}");
        assert_eq!(named(&"e\u{301}".repeat(80)), "\u{E9}".repeat(32));
    }

    /// The service counts bytes. A name with 64 Chinese characters has 192 of them, and no phone with it could join an account.
    #[test]
    fn a_long_name_is_cut_to_the_bytes_that_the_service_takes() {
        let turned = "\u{202E}".repeat(64) + &"a".repeat(80);
        assert_eq!(named(&turned), "a".repeat(64));
        assert_eq!(named(&"\u{624B}".repeat(64)), "\u{624B}".repeat(21));
        assert_eq!(named(&format!("a b{}c", " ".repeat(61))), "a b");
    }

    #[test]
    fn a_long_name_is_cut_between_visible_characters() {
        let phone = "\u{1F4F1}";
        let long = format!("a{}", phone.repeat(80));
        assert_eq!(named(&long), format!("a{}", phone.repeat(15)));
        // One picture of two people: 11 bytes in three code points.
        let pair = "\u{1F469}\u{200D}\u{1F467}";
        assert_eq!(named(&pair.repeat(9)), pair.repeat(5));
    }
}
