//! Moments that a service writes as text.

/// A moment such as `2026-07-14T12:00:00.000000000+00:00`, in Unix milliseconds. Usage Limits writes all of its moments this
/// way, with up to nine digits of a second and either `Z` or an offset.
///
/// `None` if the text is anything else, also when only its beginning is a moment: half a moment would be a wrong one.
pub fn read_moment(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    let number = |from: usize, to: usize| {
        let digits = bytes.get(from..to)?;
        digits.iter().try_fold(0_i64, |sum, digit| {
            digit
                .is_ascii_digit()
                .then(|| sum * 10 + i64::from(digit - b'0'))
        })
    };
    let is = |at: usize, sign: &[u8]| bytes.get(at).is_some_and(|byte| sign.contains(byte));
    if !(is(4, b"-") && is(7, b"-") && is(10, b"Tt") && is(13, b":") && is(16, b":")) {
        return None;
    }
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    // A leap second counts as the first one after it.
    let is_a_time = hour < 24 && minute < 60 && second <= 60;
    if !(1..=12).contains(&month) || day < 1 || day > days_in(year, month) || !is_a_time {
        return None;
    }
    let mut at = 19;
    let mut millis = 0;
    if is(at, b".") {
        let digits = (bytes[at + 1..].iter())
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        if digits == 0 {
            return None;
        }
        let shown = digits.min(3);
        millis = number(at + 1, at + 1 + shown)? * [1, 100, 10, 1][shown];
        at += 1 + digits;
    }
    let offset = if is(at, b"Zz") {
        at += 1;
        0
    } else if is(at, b"+-") && is(at + 3, b":") {
        let (hours, minutes) = (number(at + 1, at + 3)?, number(at + 4, at + 6)?);
        if hours >= 24 || minutes >= 60 {
            return None;
        }
        let sign = if is(at, b"-") { -1 } else { 1 };
        at += 6;
        sign * (hours * 60 + minutes)
    } else {
        return None;
    };
    if at != bytes.len() {
        return None;
    }
    let minutes = (days_since_1970(year, month, day) * 24 + hour) * 60 + minute - offset;
    Some((minutes * 60 + second) * 1_000 + millis)
}

fn days_in(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The year is counted from March on, so that the leap day is the last one of its year.
fn days_since_1970(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let month = (month + 9) % 12;
    let leap_days = year / 4 - year / 100 + year / 400;
    year * 365 + leap_days + (month * 153 + 2) / 5 + day - 1 - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_are_read_with_any_fraction_and_offset() {
        for (text, moment) in [
            ("1970-01-01T00:00:00Z", 0),
            ("2026-07-14T12:00:00.000000000+00:00", 1_784_030_400_000),
            ("2026-07-14T14:30:00.5+02:30", 1_784_030_400_500),
            ("2026-07-14T07:00:00.123456789-05:00", 1_784_030_400_123),
            ("2024-02-29T00:00:00Z", 1_709_164_800_000),
            ("2000-03-01T00:00:00.04Z", 951_868_800_040),
        ] {
            assert_eq!(read_moment(text), Some(moment), "{text}");
        }
    }

    #[test]
    fn half_a_moment_is_none() {
        for text in [
            "",
            "unreadable",
            "2026-07-14",
            "2026-07-14T12:00:00",
            "2026-07-14T12:00:00.Z",
            "2026-02-29T12:00:00Z",
            "2026-07-14T12:00:00.0Z trailing",
            "2026-13-14T12:00:00Z",
            "2026-07-14T12:00:00+0000",
            "2026-07-1é4T12:00:00Z",
        ] {
            assert_eq!(read_moment(text), None, "{text}");
        }
    }
}
