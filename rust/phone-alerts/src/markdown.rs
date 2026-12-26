//! Takes the marks of Markdown out of one line that a Fonso has written.
//!
//! It knows the marks that people use: bold, italics, code, links, and at the beginning a heading or a point of a list.
//! It only ever leaves characters out. So whatever somebody writes, the result is never longer than the line and has
//! nothing in it that wasn't there.

/// The line without its marks.
pub(crate) fn without_marks(line: &str) -> String {
    let text: Vec<char> = line.chars().collect();
    let mut line = Line {
        gone: vec![false; text.len()],
        runs: Vec::new(),
        text: &text,
    };
    let start = line.beginning();
    line.gone[..start].fill(true);
    line.walk(start);
    line.pair_the_stars();
    (text.iter().zip(&line.gone))
        .filter_map(|(c, gone)| (!gone).then_some(c))
        .collect()
}

struct Line<'a> {
    text: &'a [char],
    /// Which characters are left out.
    gone: Vec<bool>,
    runs: Vec<Run>,
}

/// Several `*` or `_` in a row that may begin or end something bold or in italics.
struct Run {
    mark: char,
    /// Those of them that are still free.
    start: usize,
    end: usize,
    opens: bool,
    closes: bool,
}

impl Line<'_> {
    fn at(&self, at: usize) -> Option<char> {
        self.text.get(at).copied()
    }

    /// The end of a row of the same character.
    fn end_of_row(&self, start: usize) -> usize {
        let row = self.text[start..].iter();
        start + row.take_while(|c| **c == self.text[start]).count()
    }

    /// How much of the line is the mark of a heading or of a point in a list.
    fn beginning(&self) -> usize {
        let end = match self.at(0) {
            Some('#') if self.end_of_row(0) <= 6 => self.end_of_row(0),
            Some('-' | '*' | '+') => 1,
            Some('0'..='9') => {
                let digits = self.text.iter().take_while(|c| c.is_ascii_digit()).count();
                match self.at(digits) {
                    Some('.' | ')') if digits <= 9 => digits + 1,
                    _ => return 0,
                }
            }
            _ => return 0,
        };
        let spaces = self.text[end..].iter().take_while(|c| **c == ' ').count();
        if spaces > 0 && end + spaces < self.text.len() {
            end + spaces
        } else {
            0
        }
    }

    /// Finds code and links, and gathers the rows of stars outside of code.
    fn walk(&mut self, start: usize) {
        let mut at = start;
        while let Some(c) = self.at(at) {
            if self.gone[at] {
                // The end of a link that began further left.
                at += 1;
                continue;
            }
            at = match c {
                '\\' if self.at(at + 1).is_some_and(|c| c.is_ascii_punctuation()) => {
                    self.gone[at] = true;
                    at + 2
                }
                '`' => self.code(at),
                '[' => self.link(at),
                '!' if self.at(at + 1) == Some('[') => {
                    let next = self.link(at + 1);
                    self.gone[at] = self.gone[at + 1];
                    next
                }
                '*' | '_' => self.stars(at),
                _ => at + 1,
            };
        }
    }

    /// Code goes from a row of backticks to the next row of the same length. What is inside stays as it is.
    fn code(&mut self, start: usize) -> usize {
        let inside = self.end_of_row(start);
        let length = inside - start;
        let mut at = inside;
        while at < self.text.len() {
            if self.text[at] != '`' {
                at += 1;
                continue;
            }
            let end = self.end_of_row(at);
            if end - at == length && !self.gone[at..end].contains(&true) {
                self.gone[start..inside].fill(true);
                self.gone[at..end].fill(true);
                return end;
            }
            at = end;
        }
        inside
    }

    /// `[words](address)`. The words stay and may have marks of their own.
    fn link(&mut self, start: usize) -> usize {
        let after = start + 1;
        let found = self.closing(start, '[', ']').and_then(|close| {
            (self.at(close + 1) == Some('(')).then_some(())?;
            let end = self.closing(close + 1, '(', ')')?;
            // An address has no spaces. After it there may be a title in quotation marks.
            let inside = &self.text[close + 2..end];
            let address = inside.iter().take_while(|c| **c != ' ').count();
            let rest = &inside[address..];
            let title = rest.iter().find(|c| **c != ' ');
            matches!(title, None | Some('"' | '\'')).then_some((close, end))
        });
        if let Some((close, end)) = found
            && !self.gone[close..=end].contains(&true)
        {
            self.gone[start] = true;
            self.gone[close..=end].fill(true);
        }
        after
    }

    /// Where the bracket at `start` is closed.
    fn closing(&self, start: usize, open: char, close: char) -> Option<usize> {
        let mut depth = 0_usize;
        let mut escaped = false;
        for (at, c) in self.text.iter().enumerate().skip(start) {
            if escaped {
                escaped = false;
            } else if *c == '\\' {
                escaped = true;
            } else if *c == open {
                depth += 1;
            } else if *c == close {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
        }
        None
    }

    /// Whether a row of stars can begin or end something depends on what is beside it: `2 * 3` and `a_name` have none.
    fn stars(&mut self, start: usize) -> usize {
        let end = self.end_of_row(start);
        let before = start.checked_sub(1).map_or(' ', |before| self.text[before]);
        let after = self.at(end).unwrap_or(' ');
        let is_mark = |c: char| !c.is_alphanumeric() && !c.is_whitespace();
        let left = !after.is_whitespace()
            && (!is_mark(after) || before.is_whitespace() || is_mark(before));
        let right = !before.is_whitespace()
            && (!is_mark(before) || after.is_whitespace() || is_mark(after));
        let mark = self.text[start];
        let in_a_word = mark == '_' && left && right;
        self.runs.push(Run {
            mark,
            start,
            end,
            opens: left && (!in_a_word || is_mark(before)),
            closes: right && (!in_a_word || is_mark(after)),
        });
        end
    }

    /// Takes the stars away that belong together, from the inside to the outside.
    fn pair_the_stars(&mut self) {
        let mut runs = std::mem::take(&mut self.runs);
        for closer in 0..runs.len() {
            while runs[closer].closes && runs[closer].start < runs[closer].end {
                let mark = runs[closer].mark;
                let opener = (runs[..closer].iter())
                    .rposition(|run| run.mark == mark && run.opens && run.start < run.end);
                let Some(opener) = opener else { break };
                // What was left open between the two can't be closed any more.
                for run in &mut runs[opener + 1..closer] {
                    run.opens = false;
                }
                let free = |run: &Run| run.end - run.start;
                let used = free(&runs[opener]).min(free(&runs[closer])).min(2);
                let (from, to) = (runs[opener].end, runs[closer].start);
                self.gone[from - used..from].fill(true);
                self.gone[to..to + used].fill(true);
                runs[opener].end -= used;
                runs[closer].start += used;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marks_that_people_use_go() {
        for (line, expected) in [
            ("**Release** is *blocked*", "Release is blocked"),
            (
                "***both*** and __bold__ and _italics_",
                "both and bold and italics",
            ),
            ("run `cargo **test**` now", "run cargo **test** now"),
            ("see ``a ` b``", "see a ` b"),
            (
                "[the **plan**](https://example.com/a_(b)) is ready",
                "the plan is ready",
            ),
            ("[plan](https://example.com \"a title\")", "plan"),
            ("![a picture](picture.png)", "a picture"),
            ("## Status: done", "Status: done"),
            ("- one - two", "one - two"),
            ("1. first 2. second", "first 2. second"),
            ("\\*not italics\\*", "*not italics*"),
            ("*a **b** c*", "a b c"),
        ] {
            assert_eq!(without_marks(line), expected, "{line}");
        }
    }

    #[test]
    fn what_only_looks_like_a_mark_stays() {
        for line in [
            "2 * 3 * 4",
            "a_name_with_lines",
            "f(*args, **kwargs",
            "#hashtag",
            "-5 degrees",
            "3.5 is enough",
            "[x] done",
            "[a](b c)",
            "`open",
            "**open",
            "2024.",
            "- ",
            "#",
            "*",
            "[",
            "![",
            "](",
            "",
            "5 < 6 & 7 > 2",
            "~~stays~~",
        ] {
            assert_eq!(without_marks(line), line);
        }
    }

    /// Whatever comes, the result is the same line with some characters left out.
    #[test]
    fn nothing_is_ever_added() {
        const PARTS: [&str; 16] = [
            "*", "**", "_", "`", "``", "[", "](", ")", "!", "\\", "#", "- ", " ", "a", "é", "👍",
        ];
        let mut state = 7_u64;
        for _ in 0..20_000 {
            let mut line = String::new();
            for _ in 0..24 {
                state = state.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(11);
                line += PARTS[(state >> 60) as usize];
            }
            let shown = without_marks(&line);
            let mut rest = line.chars();
            assert!(
                shown.chars().all(|c| rest.any(|other| other == c)),
                "{line}"
            );
        }
    }

    #[test]
    fn a_long_line_of_marks_ends() {
        for part in ["[", "*a ", "`", "[a](", "_*", "**a** "] {
            without_marks(&part.repeat(2_000));
        }
    }
}
