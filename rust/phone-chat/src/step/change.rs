//! What a call has changed in a file, as lines with their signs.
//!
//! It's made from the arguments of the call. Some name the lines of the file, and most don't: an edit says which words it
//! has replaced, and nobody says where they stood. Then the lines have no numbers, and none are invented.

use alfonso_chat::rows::tools::{Input, home};
use serde_json::Value;

use phone_shells::{Body, Changed as How, Head, What, Whats};

/// A change as one text, in which each line says what it is, and the numbers of all of it.
#[derive(Debug)]
pub(crate) struct Changed {
    pub body: Body,
    pub files: u32,
    pub changes: u32,
    pub added: u32,
    pub removed: u32,
    /// The file, if there's only one.
    pub path: Option<String>,
}

/// One place of a file.
#[derive(Debug)]
struct Hunk {
    path: String,
    to: Option<String>,
    how: How,
    at: Option<String>,
    lines: Vec<(What, String)>,
}

impl Hunk {
    fn new(path: &str, how: How) -> Self {
        Self {
            path: home(path),
            to: None,
            how,
            at: None,
            lines: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.how == How::Changed && self.to.is_none()
    }
}

/// The change that a call has made, if its arguments say it.
pub(crate) fn of(tool: &str, input: &Input) -> Option<Changed> {
    let word = |names: &[&str]| {
        names
            .iter()
            .find_map(|name| input.get(*name)?.as_str())
            .filter(|word| !word.is_empty())
    };
    let path = || word(&["filePath", "path", "file_path"]);
    let hunks = match tool {
        "write" => {
            let mut hunk = Hunk::new(path()?, How::Written);
            let content = input.get("content")?.as_str()?;
            hunk.lines = new_lines(content, Some(1));
            vec![hunk]
        }
        "edit" => edits(path()?, input)?,
        "patch" | "apply_patch" => patch(word(&["patchText", "patch", "input"])?),
        _ => return None,
    };
    (!hunks.is_empty()).then(|| together(hunks))
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.strip_suffix('\n')
        .unwrap_or(text)
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
}

fn new_lines(text: &str, from: Option<u32>) -> Vec<(What, String)> {
    if text.is_empty() {
        return Vec::new();
    }
    let lines = lines(text).zip(0..);
    lines
        .map(|(line, nth)| (What::New(from.map(|from| from + nth)), line.to_owned()))
        .collect()
}

fn edits(path: &str, input: &Input) -> Option<Vec<Hunk>> {
    if let Some(edits) = input.get("edits").and_then(Value::as_array) {
        let edits: Option<Vec<&Input>> = edits.iter().map(Value::as_object).collect();
        let edits = edits?;
        // How far the lines behind an edit have moved. The numbers in the arguments are those of the old file.
        let moved = |line: u32| {
            let before = edits.iter().filter_map(|edit| range(edit));
            let before = before.filter(|(_, to, _)| *to < line);
            before
                .map(|(from, to, new)| i64::from(new) - i64::from(to + 1 - from))
                .sum::<i64>()
        };
        return edits.iter().map(|edit| one(path, edit, &moved)).collect();
    }
    one(path, input, &|_| 0).map(|hunk| vec![hunk])
}

/// An edit by the numbers of its lines: the first and the last one that go, and how many come.
fn range(edit: &Input) -> Option<(u32, u32, u32)> {
    let number = |key: &str| u32::try_from(edit.get(key)?.as_u64()?).ok();
    let (from, to) = (number("startLine")?, number("endLine")?);
    let content = edit.get("content")?.as_str()?;
    let new = new_lines(content, None).len();
    (from >= 1 && to < u32::MAX).then_some((from, to.max(from - 1), u32::try_from(new).ok()?))
}

fn one(path: &str, edit: &Input, moved: &dyn Fn(u32) -> i64) -> Option<Hunk> {
    let mut hunk = Hunk::new(path, How::Changed);
    let word = |names: &[&str]| names.iter().find_map(|name| edit.get(*name)?.as_str());
    if let Some((from, to, _)) = range(edit) {
        if to >= from {
            hunk.lines
                .push((What::GoneUnseen { from, to }, String::new()));
        }
        let first = i64::from(from) + moved(from);
        let first = u32::try_from(first).ok();
        hunk.lines
            .extend(new_lines(word(&["content"]).unwrap_or_default(), first));
        return Some(hunk);
    }
    let old = word(&["oldString", "oldText", "old_string"]);
    let new = word(&["newString", "newText", "new_string"]);
    if let Some(old) = old {
        hunk.lines = compare(old, new.unwrap_or_default());
        return Some(hunk);
    }
    if let Some(end) = word(&["appendContent"]) {
        hunk.lines = new_lines(end, None);
        return Some(hunk);
    }
    // A whole function was written anew. What it was before isn't in the call.
    let symbol = word(&["symbol"])?;
    hunk.at = Some(symbol.to_owned());
    hunk.lines = new_lines(word(&["content"])?, None);
    Some(hunk)
}

/// Comparing two texts line by line takes as many steps as the product of their lines. Beyond this all old lines go and
/// all new ones come, which is right as well and only longer to read.
const STEPS: usize = 250_000;

fn compare(old: &str, new: &str) -> Vec<(What, String)> {
    let split = |text| -> Vec<&str> {
        if str::is_empty(text) {
            Vec::new()
        } else {
            lines(text).collect()
        }
    };
    let (old, new) = (split(old), split(new));
    let same = |a: &[&str], b: &[&str]| a.iter().zip(b).take_while(|(a, b)| a == b).count();
    let head = same(&old, &new);
    let tail = {
        let (old, new) = (old[head..].iter().rev(), new[head..].iter().rev());
        old.zip(new).take_while(|(a, b)| a == b).count()
    };
    let (a, b) = (&old[head..old.len() - tail], &new[head..new.len() - tail]);
    let stays = |line: &&str| {
        (
            What::Same {
                old: None,
                new: None,
            },
            (*line).to_owned(),
        )
    };
    let gone = |line: &&str| (What::Gone(None), (*line).to_owned());
    let came = |line: &&str| (What::New(None), (*line).to_owned());
    let mut out: Vec<(What, String)> = old[..head].iter().map(stays).collect();
    if a.is_empty() || b.is_empty() || a.len().saturating_mul(b.len()) > STEPS {
        out.extend(a.iter().map(gone));
        out.extend(b.iter().map(came));
    } else {
        // How many lines the rests from each place on have in common at most.
        let width = b.len() + 1;
        let mut common = vec![0_u32; (a.len() + 1) * width];
        for i in (0..a.len()).rev() {
            for j in (0..b.len()).rev() {
                common[i * width + j] = if a[i] == b[j] {
                    common[(i + 1) * width + j + 1] + 1
                } else {
                    common[(i + 1) * width + j].max(common[i * width + j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            if a[i] == b[j] {
                out.push(stays(&a[i]));
                (i, j) = (i + 1, j + 1);
            } else if common[(i + 1) * width + j] >= common[i * width + j + 1] {
                out.push(gone(&a[i]));
                i += 1;
            } else {
                out.push(came(&b[j]));
                j += 1;
            }
        }
        out.extend(a[i..].iter().map(gone));
        out.extend(b[j..].iter().map(came));
    }
    out.extend(old[old.len() - tail..].iter().map(stays));
    out
}

/// Reads a patch: the kind with `*** Update File:`, and the one that `diff` writes.
fn patch(text: &str) -> Vec<Hunk> {
    let mut hunks: Vec<Hunk> = Vec::new();
    // The file that the next hunk belongs to, and the numbers of its next lines.
    let mut file: Option<Hunk> = None;
    let mut numbers: Option<(u32, u32)> = None;
    // How many lines of the hunk are still to come, if its head says it. Within them every line belongs to the file, also
    // one that looks like the head of another one.
    let mut left: Option<(u32, u32)> = None;
    let mut open: Option<Hunk> = None;
    let mut old_name = "";
    for line in text.lines() {
        let named = |mark: &str| line.strip_prefix(mark).map(str::trim);
        let is_inside = left.is_some_and(|(old, new)| old + new > 0);
        let begins = [
            ("*** Update File:", How::Changed),
            ("*** Add File:", How::Written),
            ("*** Delete File:", How::Deleted),
        ];
        let begins = begins
            .into_iter()
            .find_map(|(mark, how)| Some((named(mark)?, how)));
        if let Some((path, how)) = begins.filter(|_| !is_inside) {
            hunks.extend(open.take().filter(|hunk| !hunk.is_empty()));
            let hunk = Hunk::new(path, how);
            file = Some(Hunk::new(path, how));
            numbers = (how == How::Written).then_some((1, 1));
            left = None;
            open = Some(hunk);
            continue;
        }
        if let Some(to) = named("*** Move to:").filter(|_| !is_inside) {
            for hunk in [&mut file, &mut open].into_iter().flatten() {
                hunk.to = Some(home(to));
            }
            continue;
        }
        if line.starts_with("*** ") && !is_inside {
            continue;
        }
        if let Some(name) = named("--- ").filter(|_| !is_inside) {
            old_name = name;
            continue;
        }
        if let Some(name) = named("+++ ").filter(|_| !is_inside) {
            hunks.extend(open.take().filter(|hunk| !hunk.is_empty()));
            let bare = |name: &str| {
                let name = name.split('\t').next().unwrap_or(name);
                let cut = name.strip_prefix("a/").or(name.strip_prefix("b/"));
                cut.unwrap_or(name).to_owned()
            };
            let (how, path) = match (old_name, name) {
                (_, "/dev/null") => (How::Deleted, bare(old_name)),
                ("/dev/null", name) => (How::Written, bare(name)),
                (_, name) => (How::Changed, bare(name)),
            };
            file = Some(Hunk::new(&path, how));
            continue;
        }
        if let Some(rest) = line.strip_prefix("@@").filter(|_| !is_inside) {
            let Some(of) = &file else { continue };
            let mut next = Hunk::new("", of.how);
            (next.path, next.to) = (of.path.clone(), of.to.clone());
            // The part before the first of these lines is empty.
            hunks.extend(open.take().filter(|hunk| !hunk.lines.is_empty()));
            let (ranges, at) = match rest.split_once("@@") {
                Some((ranges, at)) => (Some(ranges), at),
                None => (None, rest),
            };
            let ranges = ranges.and_then(ranges_of);
            numbers = ranges.map(|((old, _), (new, _))| (old, new));
            left = ranges.map(|((_, old), (_, new))| (old, new));
            next.at = Some(at.trim())
                .filter(|at| !at.is_empty())
                .map(str::to_owned);
            open = Some(next);
            continue;
        }
        let Some(hunk) = &mut open else { continue };
        let (old, new) = numbers.unzip();
        // Nobody writes a sign before an empty line, and a line without one is a line that stays.
        let (sign, words) = match line.chars().next() {
            Some(sign @ ('+' | '-' | ' ')) => (sign, &line[1..]),
            Some('\\') => continue,
            _ => (' ', line),
        };
        let (what, steps) = match sign {
            '+' => (What::New(new), (0, 1)),
            '-' => (What::Gone(old), (1, 0)),
            _ => (What::Same { old, new }, (1, 1)),
        };
        numbers = numbers.map(|(old, new)| (old + steps.0, new + steps.1));
        left = left.map(|(old, new)| (old.saturating_sub(steps.0), new.saturating_sub(steps.1)));
        hunk.lines.push((what, words.to_owned()));
    }
    hunks.extend(open.take().filter(|hunk| !hunk.is_empty()));
    hunks
}

type Lines = (u32, u32);

/// `-8,3 +8,4` names the first line and how many there are, in the old file and in the new one.
fn ranges_of(text: &str) -> Option<(Lines, Lines)> {
    let mut words = text.split_whitespace();
    let mut range = |sign: char| {
        let word = words.next()?.strip_prefix(sign)?;
        let (from, count) = word.split_once(',').unwrap_or((word, "1"));
        Some((from.parse().ok()?, count.parse().ok()?))
    };
    Some((range('-')?, range('+')?))
}

fn together(hunks: Vec<Hunk>) -> Changed {
    let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    let of = count(hunks.len());
    let mut paths: Vec<&str> = hunks.iter().map(|hunk| hunk.path.as_str()).collect();
    paths.sort_unstable();
    paths.dedup();
    let files = count(paths.len());
    let path = (files == 1).then(|| hunks[0].path.clone());
    let (mut text, mut whats) = (String::new(), Vec::new());
    let (mut added, mut removed) = (0, 0);
    for (hunk, nth) in hunks.into_iter().zip(1..) {
        let mut head = Head {
            nth: (nth, of),
            path: hunk.path,
            to: hunk.to,
            how: hunk.how,
            line: None,
            at: hunk.at,
            is_numbered: false,
            added: 0,
            removed: 0,
        };
        for (what, _) in &hunk.lines {
            let line = match what {
                What::New(new) => {
                    head.added += 1;
                    *new
                }
                What::Gone(old) => {
                    head.removed += 1;
                    *old
                }
                What::GoneUnseen { from, to } => {
                    head.removed += to + 1 - from;
                    Some(*from)
                }
                What::Same { new, .. } => *new,
                _ => None,
            };
            head.is_numbered |= line.is_some();
            head.line = head.line.or(line);
        }
        added += head.added;
        removed += head.removed;
        whats.push(What::Head(Box::new(head)));
        text.push('\n');
        for (what, line) in hunk.lines {
            whats.push(what);
            text.push_str(&line);
            text.push('\n');
        }
    }
    Changed {
        body: Body::with(text, Whats::Each(whats)),
        files,
        changes: of,
        added,
        removed,
        path,
    }
}
