//! What a changed instruction says no more and says now, from the comparison that the computer sends as a "unified diff".

use std::sync::Arc;

/// One line of a changed text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// It was there before.
    Before(Arc<str>),
    /// It's there afterwards.
    After(Arc<str>),
}

/// The lines that are different. Lines that stay, headers and marks are left out.
///
/// The header of a file begins with `---` and `+++`, and so can a line that was taken away or added. Only the numbers in front
/// of each piece tell them apart.
pub(crate) fn lines(diff: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    // How many lines of the text before and after still belong to this piece.
    let mut left: Option<(usize, usize)> = None;
    for line in diff.lines() {
        if line.starts_with("@@") {
            left = Some(counts(line).unwrap_or((usize::MAX, usize::MAX)));
            continue;
        }
        let Some((before, after)) = &mut left else {
            continue;
        };
        if let Some(text) = line.strip_prefix('-') {
            lines.push(Line::Before(text.into()));
            *before = before.saturating_sub(1);
        } else if let Some(text) = line.strip_prefix('+') {
            lines.push(Line::After(text.into()));
            *after = after.saturating_sub(1);
        } else if !line.starts_with('\\') {
            *before = before.saturating_sub(1);
            *after = after.saturating_sub(1);
        }
        if (*before, *after) == (0, 0) {
            left = None;
        }
    }
    lines
}

/// The numbers of lines in `@@ -1,2 +1,3 @@`. One that isn't there is one line.
fn counts(header: &str) -> Option<(usize, usize)> {
    let mut parts = header.split(' ').skip(1);
    let mut count = |sign| {
        let range = parts.next()?.strip_prefix(sign)?;
        match range.split_once(',') {
            Some((_, count)) => count.parse().ok(),
            None => range.parse::<usize>().ok().map(|_| 1),
        }
    };
    Some((count('-')?, count('+')?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(diff: &str) -> Vec<String> {
        let line = |line: &Line| match line {
            Line::Before(text) => format!("- {text}"),
            Line::After(text) => format!("+ {text}"),
        };
        lines(diff).iter().map(line).collect()
    }

    #[test]
    fn headers_are_left_out_and_lines_that_look_like_them_are_not() {
        let diff = "--- a\n+++ b\n@@ -1,3 +1,3 @@\n stays\n--- was a rule\n+++ is one\n stays\n\\ No newline\n--- c\n+++ d\n@@ -9 +9 @@\r\n-old\r\n+new\r\n";
        let expected = ["- -- was a rule", "+ ++ is one", "- old", "+ new"];
        assert_eq!(told(diff), expected);
    }

    #[test]
    fn a_piece_without_readable_numbers_goes_on_to_the_next() {
        assert_eq!(
            told("@@ what @@\n-a\n+b\n@@ -1 +1 @@\n-c\nx\n-d"),
            ["- a", "+ b", "- c"]
        );
        assert_eq!(told("no diff\n-a"), [""; 0]);
    }
}
