//! Moments and schedules as they stand in a row.

use phone_merge::Millis;

/// The end of the year 9999. What is outside of 1970 to there is no moment but a mistake, and Kotlin couldn't write it.
const LAST: Millis = 253_402_300_799_999;

pub(crate) fn is_moment(at: Millis) -> bool {
    (0..=LAST).contains(&at)
}

/// Reads a moment such as `2026-05-01T00:30:00Z` or `2026-05-01T02:30:00.5+02:00`.
pub(crate) fn read_moment(text: &str) -> Option<Millis> {
    let text = text.trim();
    if !text.is_ascii() || text.len() < 20 {
        return None;
    }
    let part = |from: usize, to: usize| number(text.get(from..to)?);
    let sign = |at: usize, one: u8| text.as_bytes().get(at) == Some(&one);
    let is_dated = sign(4, b'-') && sign(7, b'-') && sign(13, b':') && sign(16, b':');
    if !is_dated || !matches!(text.as_bytes()[10], b'T' | b't' | b' ') {
        return None;
    }
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    let (hour, minute, second) = (part(11, 13)?, part(14, 16)?, part(17, 19)?);
    let is_real = (1..=12).contains(&month)
        && (1..=days_in(year, month)).contains(&day)
        && hour < 24
        && minute < 60
        // 60 is a leap second.
        && second <= 60;
    if !is_real {
        return None;
    }
    let mut rest = &text[19..];
    let mut millis = 0;
    if let Some(after) = rest.strip_prefix('.') {
        let length = after.bytes().take_while(u8::is_ascii_digit).count();
        if length == 0 {
            return None;
        }
        for place in 0..3 {
            let digit = after.as_bytes()[..length]
                .get(place)
                .map_or(0, |b| b - b'0');
            millis = millis * 10 + i64::from(digit);
        }
        rest = &after[length..];
    }
    let ahead = match rest.as_bytes() {
        b"Z" | b"z" => 0,
        [sign @ (b'+' | b'-'), _, _, b':', _, _] => {
            let (hours, minutes) = (number(&rest[1..3])?, number(&rest[4..6])?);
            if hours >= 24 || minutes >= 60 {
                return None;
            }
            let ahead = hours * 60 + minutes;
            if *sign == b'-' { -ahead } else { ahead }
        }
        _ => return None,
    };
    let minutes = (days_since_1970(year, month, day) * 24 + hour) * 60 + minute - ahead;
    let at = (minutes * 60 + second) * 1_000 + millis;
    is_moment(at).then_some(at)
}

fn number(digits: &str) -> Option<i64> {
    let is_plain = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    is_plain.then(|| digits.parse().ok()).flatten()
}

fn days_in(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// With years that begin in March, a leap day is the last day of its year, and no month needs a table.
fn days_since_1970(year: i64, month: i64, day: i64) -> i64 {
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let before = year * 365 + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
    before + (month * 153 + 2) / 5 + day - 1 - 719_468
}

/// A daily time such as `30 9 * * 1-5`: whether it's only on weekdays, the hour and the minute. Any other cron expression has
/// no form that a person reads at once.
pub(crate) fn read_daily(cron: &str) -> Option<(bool, u8, u8)> {
    let fields: Vec<&str> = cron.split_whitespace().collect();
    let [minute, hour, "*", "*", days] = fields[..] else {
        return None;
    };
    let on_weekdays = match days {
        "*" => false,
        "1-5" => true,
        _ => return None,
    };
    let up_to = |digits: &str, end: i64| {
        let number = number(digits).filter(|number| *number < end)?;
        u8::try_from(number).ok()
    };
    Some((on_weekdays, up_to(hour, 24)?, up_to(minute, 60)?))
}

/// An interval of one unit, such as `5m`, in seconds.
pub(crate) fn read_interval(text: &str) -> Option<u64> {
    let unit = match text.as_bytes().last()? {
        b's' => 1,
        b'm' => 60,
        b'h' => 3_600,
        b'd' => 86_400,
        _ => return None,
    };
    let count = u64::try_from(number(&text[..text.len() - 1])?).ok()?;
    count.checked_mul(unit).filter(|seconds| *seconds > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_are_read_in_each_spelling() {
        for (text, at) in [
            ("1970-01-01T00:00:00Z", 0),
            ("2026-05-01T00:30:00Z", 1_777_595_400_000),
            ("2026-05-01 02:30:00.25+02:00", 1_777_595_400_250),
            ("2026-04-30T19:00:00-05:30", 1_777_595_400_000),
            ("2024-02-29T00:00:00Z", 1_709_164_800_000),
            ("2000-03-01T00:00:00Z", 951_868_800_000),
        ] {
            assert_eq!(read_moment(text), Some(at), "{text}");
        }
        for text in [
            "",
            "tomorrow",
            "2026-13-01T00:00:00Z",
            "2025-02-29T00:00:00Z",
            "2026-05-01T24:00:00Z",
            "2026-05-01T00:00:00",
            "2026-05-01T00:00:00.Z",
            "2026-05-01T00:00:00+2:00",
            "1969-12-31T23:59:59Z",
            "+026-05-01T00:30:00Z",
        ] {
            assert_eq!(read_moment(text), None, "{text}");
        }
    }

    #[test]
    fn only_plain_schedules_are_understood() {
        assert_eq!(read_daily("30 9 * * 1-5"), Some((true, 9, 30)));
        assert_eq!(read_daily("0 0 * * *"), Some((false, 0, 0)));
        for cron in [
            "*/5 * * * *",
            "0 24 * * *",
            "0 9 1 * *",
            "0 9 * *",
            "0 9 * * 1,3",
        ] {
            assert_eq!(read_daily(cron), None, "{cron}");
        }
        assert_eq!(read_interval("90s"), Some(90));
        assert_eq!(read_interval("6h"), Some(21_600));
        for interval in ["", "m", "0m", "-5m", "1h30m", "5 m", "5w", "é"] {
            assert_eq!(read_interval(interval), None, "{interval}");
        }
    }
}
