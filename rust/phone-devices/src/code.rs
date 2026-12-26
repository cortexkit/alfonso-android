//! The 12 digits: comparing what was typed, and keeping a name from telling them.

use std::hint::black_box;

use crate::facts::Entry;

const DIGITS: usize = 12;

/// What the typed text is worth.
///
/// The digits may stand in groups, and a pasted text often brings words along: "Code: 1234 5678 9012". So everything else is
/// passed over, and the text counts only if it has **exactly 12 digits in the whole of it.** One too many is never cut off,
/// because then two texts would be the same code, and nobody could say which 12 were meant. Digits of another script are
/// counted and never read, so they can't be the reason why a text fits.
///
/// Before there are 12 it says only how many are missing, and never whether those that are there are right. So nobody can feel
/// their way from digit to digit.
pub(crate) fn compare(typed: &str, expected: &str) -> Entry {
    let mut entered = [0_u8; DIGITS];
    let mut count = 0_usize;
    let mut is_readable = true;
    for sign in typed.chars().filter(|sign| sign.is_numeric()) {
        if let Some(slot) = entered.get_mut(count) {
            *slot = u8::try_from(sign).unwrap_or(0);
        }
        is_readable &= sign.is_ascii_digit();
        count += 1;
    }
    if count > DIGITS {
        return Entry::TooMany;
    }
    if count < DIGITS {
        let missing = u8::try_from(DIGITS - count).unwrap_or(u8::MAX);
        return Entry::Incomplete { missing };
    }
    let mut wanted = [0_u8; DIGITS];
    let mut wanted_count = 0_usize;
    for digit in expected.bytes().filter(u8::is_ascii_digit) {
        if let Some(slot) = wanted.get_mut(wanted_count) {
            *slot = digit;
        }
        wanted_count += 1;
    }
    // Every digit is looked at, whatever the first one was, so the time tells nothing about where a code goes wrong.
    let difference = entered
        .iter()
        .zip(&wanted)
        .fold(0_u8, |sum, (one, other)| black_box(sum | (one ^ other)));
    let is_right = difference == 0 && wanted_count == DIGITS && is_readable;
    if is_right { Entry::Right } else { Entry::Wrong }
}

/// The name that a device has given itself, if it may be shown.
///
/// A device knows its own code. One that calls itself by it would put the code on this very page, and the person would type it
/// from here instead of looking at the device. So a name with room for 12 digits isn't shown at all, whatever script they
/// are written in.
pub(crate) fn name(display: String) -> Option<String> {
    let digits = display.chars().filter(|sign| sign.is_numeric()).count();
    (digits < DIGITS && !display.trim().is_empty()).then_some(display)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "8770-3785-4794";

    #[test]
    fn a_code_can_be_written_in_many_ways() {
        for text in [
            "877037854794",
            "8770-3785-4794",
            "8770 3785 4794",
            " 8770\u{2011}3785\u{2013}4794\n",
            "8770\u{a0}3785\u{2212}4794",
            "8 7 7 0 3 7 8 5 4 7 9 4",
            "Code: 8770 3785 4794",
            "Der Code ist \u{201c}8770-3785-4794\u{201d}.",
        ] {
            assert_eq!(compare(text, CODE), Entry::Right, "{text:?}");
        }
    }

    #[test]
    fn before_the_twelfth_digit_only_their_number_is_said() {
        for (text, missing) in [
            ("", 12),
            ("Code:", 12),
            ("8", 11),
            ("1111", 8),
            ("8770-3785-479", 1),
            ("0000-0000-000", 1),
        ] {
            assert_eq!(
                compare(text, CODE),
                Entry::Incomplete { missing },
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_wrong_code_is_wrong() {
        for text in [
            "8770-3785-4793",
            "0770-3785-4794",
            "Code: 4794 3785 8770",
            // The last digit is of another script. It looks like the right one.
            "8770-3785-479\u{ff14}",
            "\u{ff18}\u{ff17}\u{ff17}\u{ff10}37854794",
        ] {
            assert_eq!(compare(text, CODE), Entry::Wrong, "{text:?}");
        }
    }

    #[test]
    fn thirteen_digits_are_never_cut_into_twelve() {
        for text in [
            "8770-3785-47940",
            "08770-3785-4794",
            "8770-3785-4794 8770-3785-4794",
            "2. Code: 8770-3785-4794",
            "8770-3785-4794\u{0664}",
            "8770-3785-4794\u{00b2}",
        ] {
            assert_eq!(compare(text, CODE), Entry::TooMany, "{text:?}");
        }
        assert_eq!(compare(&"7".repeat(100_000), CODE), Entry::TooMany);
    }

    #[test]
    fn an_expected_code_that_isnt_one_fits_nothing() {
        assert_eq!(compare("000000000000", ""), Entry::Wrong);
        assert_eq!(compare("123400000000", "1234"), Entry::Wrong);
        assert_eq!(compare("877037854794", "8770-3785-4794-1"), Entry::Wrong);
    }

    #[test]
    fn a_name_cannot_tell_the_code() {
        for text in [
            "8770-3785-4794",
            "Type 8770 3785 4794",
            "\u{0668}\u{0667}\u{0667}\u{0660}\u{0663}\u{0667}\u{0668}\u{0665}\u{0664}\u{0667}\u{0669}\u{0664}",
            "\u{ff18}77037854794",
            "",
            "  ",
        ] {
            assert_eq!(name(text.to_owned()), None, "{text:?}");
        }
        let plain = "Mila’s laptop 2026 (3)".to_owned();
        assert_eq!(name(plain.clone()), Some(plain));
    }
}
