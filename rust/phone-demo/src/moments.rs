//! Moves the moments in a body, so that a world that was written once begins at the present moment.

use std::collections::BTreeSet;

use phone_core::Millis;
use serde_json::Value;

/// More digits after the seconds than any computer writes. With them the arithmetic below can't overflow.
const MOST_DIGITS: usize = 18;

/// Which members hold moments, and how far each is moved.
pub(crate) struct Moments<'a> {
    pub names: &'a [String],
    pub distance: Millis,
}

impl Moments<'_> {
    /// Moves every moment in `value`, and notes in `seen` which of the names it has met. `Err` names a member that should hold
    /// a moment and holds something else.
    pub fn move_in(
        &self,
        value: &mut Value,
        is_mark: &impl Fn(&str) -> bool,
        seen: &mut BTreeSet<String>,
    ) -> Result<(), String> {
        match value {
            Value::Array(values) => {
                for value in values {
                    self.move_in(value, is_mark, seen)?;
                }
            }
            Value::Object(members) => {
                for (name, value) in members {
                    if self.names.contains(name) {
                        seen.insert(name.clone());
                        let wrong = |value: &Value| format!("\"{name}\" isn't a moment: {value}");
                        match value {
                            Value::Array(values) => {
                                for value in values {
                                    self.move_one(value, is_mark).map_err(|()| wrong(value))?;
                                }
                            }
                            _ => {
                                self.move_one(value, is_mark).map_err(|()| wrong(value))?;
                            }
                        }
                    }
                    self.move_in(value, is_mark, seen)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Moves one value. What can't be a moment at all, such as an object, stays as it is. `Err` for a plain value that should
    /// have been one.
    fn move_one(&self, value: &mut Value, is_mark: &impl Fn(&str) -> bool) -> Result<(), ()> {
        match value {
            Value::Null | Value::Object(_) | Value::Array(_) => {}
            Value::Bool(_) => return Err(()),
            Value::Number(number) => {
                let millis = number.as_i64().ok_or(())?;
                *value = millis.checked_add(self.distance).ok_or(())?.into();
            }
            Value::String(text) if is_mark(text) => {}
            Value::String(text) => *text = moved(text, self.distance).ok_or(())?,
        }
        Ok(())
    }
}

/// An RFC 3339 text that is so many milliseconds later: in UTC, with as many digits after the seconds as before. Digits that
/// don't fit are cut off. `None` if it isn't such a text.
fn moved(text: &str, distance: Millis) -> Option<String> {
    let (seconds, digits) = read(text)?;
    let kept = digits.len();
    // A millisecond has three digits, so at least that many are needed on the way.
    let places = kept.max(3);
    let one_second = 10_i128.pow(places as u32);
    let fraction: i128 = if digits.is_empty() {
        0
    } else {
        digits.parse::<i128>().ok()? * 10_i128.pow((places - kept) as u32)
    };
    let all = i128::from(seconds) * one_second
        + fraction
        + i128::from(distance) * 10_i128.pow((places - 3) as u32);
    let seconds = i64::try_from(all.div_euclid(one_second)).ok()?;
    let fraction = all.rem_euclid(one_second) / 10_i128.pow((places - kept) as u32);
    let (day, second) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let (year, month, day) = date_of(day);
    let (hour, minute, second) = (second / 3_600, second / 60 % 60, second % 60);
    if !(0..=9_999).contains(&year) {
        return None;
    }
    let point = if kept == 0 {
        String::new()
    } else {
        format!(".{fraction:0kept$}")
    };
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{point}Z"
    ))
}

/// The seconds since 1970 in UTC, and the digits after them.
fn read(text: &str) -> Option<(i64, &str)> {
    let number = |from: usize, to: usize| -> Option<i64> {
        let digits = text.get(from..to)?;
        let is_number = digits.bytes().all(|byte| byte.is_ascii_digit());
        is_number.then(|| digits.parse().ok())?
    };
    let is = |at: usize, byte: u8| text.as_bytes().get(at) == Some(&byte);
    let has_marks = is(4, b'-') && is(7, b'-') && is(13, b':') && is(16, b':');
    if !has_marks || !(is(10, b'T') || is(10, b't')) {
        return None;
    }
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let is_time = hour < 24 && minute < 60 && second < 60;
    let days = days_until(year, month, day);
    // A day that doesn't exist, such as the 30th of February, comes back as another one.
    if !is_time || !(1..=12).contains(&month) || date_of(days) != (year, month, day) {
        return None;
    }
    let mut zone = 19;
    let mut digits = "";
    if is(19, b'.') {
        let rest = &text[20..];
        let end = rest.find(|one: char| !one.is_ascii_digit())?;
        digits = &rest[..end];
        if digits.is_empty() || digits.len() > MOST_DIGITS {
            return None;
        }
        zone = 20 + end;
    }
    let minutes_ahead = match text.as_bytes().get(zone)? {
        b'Z' | b'z' if text.len() == zone + 1 => 0,
        sign @ (b'+' | b'-') if text.len() == zone + 6 && is(zone + 3, b':') => {
            let (hours, minutes) = (number(zone + 1, zone + 3)?, number(zone + 4, zone + 6)?);
            if hours > 23 || minutes > 59 {
                return None;
            }
            (hours * 60 + minutes) * if *sign == b'-' { -1 } else { 1 }
        }
        _ => return None,
    };
    let seconds = days * 86_400 + hour * 3_600 + minute * 60 + second - minutes_ahead * 60;
    Some((seconds, digits))
}

/// The days from 1970 until this date. The year is counted from March, so that the 29th of February is its last day.
fn days_until(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let (era, in_era) = (year.div_euclid(400), year.rem_euclid(400));
    let in_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + in_era * 365 + in_era / 4 - in_era / 100 + in_year - 719_468
}

/// The other way round: year, month and day.
fn date_of(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let (era, in_era) = (days.div_euclid(146_097), days.rem_euclid(146_097));
    let year = (in_era - in_era / 1_460 + in_era / 36_524 - in_era / 146_096) / 365;
    let in_year = in_era - (365 * year + year / 4 - year / 100);
    let month = (5 * in_year + 2) / 153;
    let day = in_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_keeps_its_digits_and_is_written_in_utc() {
        for (text, distance, expected) in [
            // Around the end of a year, and of a February with 29 days.
            ("2027-12-31T23:59:59Z", 1_000, "2028-01-01T00:00:00Z"),
            ("2028-02-28T23:30:00Z", 3_600_000, "2028-02-29T00:30:00Z"),
            ("2100-02-28T23:30:00Z", 3_600_000, "2100-03-01T00:30:00Z"),
            // A zone, also over midnight.
            ("2027-01-01T01:00:00+02:30", 0, "2026-12-31T22:30:00Z"),
            ("2027-01-01T23:00:00-02:00", 0, "2027-01-02T01:00:00Z"),
            // Digits are cut and never rounded.
            ("2027-01-01T00:00:00Z", 999, "2027-01-01T00:00:00Z"),
            ("2027-01-01T00:00:00.9Z", 199, "2027-01-01T00:00:01.0Z"),
            (
                "2027-01-01T00:00:00.123456789Z",
                1,
                "2027-01-01T00:00:00.124456789Z",
            ),
            ("2027-01-01T00:00:00.25Z", -1, "2027-01-01T00:00:00.24Z"),
        ] {
            assert_eq!(moved(text, distance).as_deref(), Some(expected), "{text}");
        }
    }

    #[test]
    fn what_only_looks_like_a_moment_is_none() {
        for text in [
            "",
            "yesterday",
            "2027-01-01",
            "2027-02-29T00:00:00Z",
            "2027-13-01T00:00:00Z",
            "2027-01-01T24:00:00Z",
            "2027-01-01T00:00:00",
            "2027-01-01T00:00:00.Z",
            "2027-01-01T00:00:00+0200",
            "2027-01-01T00:00:00Z and more",
            "2027-01-01T00:00:0é",
        ] {
            assert_eq!(moved(text, 0), None, "{text}");
        }
    }
}
