//! The versions of a document: which ones there are, an earlier one as it was, and what has changed since. The iPhone's
//! cases are taken over one by one.

use std::sync::Arc;

use phone_notes::*;
use serde_json::{Value, json};

use crate::computer::Computer;
use crate::support::*;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn round(number: u64, version: &str, snapshot: Value) -> Value {
    json!({
        "number": number, "version": version, "sendId": format!("send-{number}"),
        "createdAtMs": number * 1_000, "snapshot": snapshot,
    })
}

fn stored(artifact: &str, version: &str, bytes: usize) -> Value {
    json!({ "state": "stored", "artifactId": artifact, "sha256": version, "sizeBytes": bytes })
}

fn unavailable(reason: &str) -> Value {
    json!({ "state": "unavailable", "reason": reason })
}

/// A page that was opened from a review with these rounds and notes. Nothing else is read.
fn opened(rounds: Value, notes: Value) -> Phone {
    let review = json!({
        "id": "rv", "agentId": "agent_juniper", "subject": file_subject(TEXT),
        "rounds": rounds, "notes": notes,
    });
    let from = FromReview::read(&"rv".into(), &end(Ok(review))).expect("a review");
    let mut phone = Phone::new(file(), Computer::new());
    phone.does(Event::Open { review: Some(from) });
    phone
}

fn numbers(phone: &Phone) -> Vec<u64> {
    let versions = phone.page().versions.iter();
    versions.map(|version| version.number).collect()
}

fn shows(phone: &mut Phone, version: &str) {
    phone.does(Event::Text(Text::new(version, "Something else.\n")));
}

/// Rounds in a row on one version are one entry, a version that comes back after another one is a new entry, and rounds
/// are taken by their number.
#[test]
fn rounds_in_a_row_on_one_version_are_one_entry_and_a_return_is_a_new_one() {
    let rounds =
        [(4, A), (2, A), (1, A), (3, B)].map(|(n, version)| round(n, version, json!(null)));
    let mut phone = opened(json!(rounds), json!([]));
    // Until a text is there, the last one counts as the one that is shown.
    assert_eq!(numbers(&phone), [3, 1]);
    shows(&mut phone, A);
    assert_eq!(numbers(&phone), [3, 1]);
    let versions = &phone.page().versions;
    assert_eq!((&*versions[0].version, &*versions[1].version), (B, A));
    assert_eq!((versions[0].at, versions[1].at), (Some(3_000), Some(1_000)));
}

/// The Fonso has answered with a new version that nobody has written on yet. This is when a person wants to see what has
/// become of their words, so what they wrote on is an earlier version now.
#[test]
fn a_changed_file_makes_the_last_round_s_version_an_earlier_one() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "three weeks", "Two weeks, not three");
    phone.sends();
    phone.settles();
    assert!(phone.page().versions.is_empty(), "there is only one");
    let output = phone.does(Event::Text(text("# Harbor\n\nWe ship in two weeks.\n")));
    assert!(output.changed.contains(&Changed::Versions));
    let [version] = &phone.page().versions[..] else {
        panic!("one");
    };
    assert_eq!(version.version, crate::support::version(TEXT));
    let row = phone.page().notes().next().expect("the note");
    let before = row.before.clone().expect("it's gone from this version");
    assert_eq!(
        (before.number, before.lines),
        (version.number, Some((3, 3)))
    );
}

/// The earliest stored copy of its rounds. Without one, the last round's reason.
#[test]
fn a_version_of_several_rounds_has_the_first_copy_or_the_last_reason() {
    let copy = |rounds: Value| {
        let mut phone = opened(rounds, json!([]));
        shows(&mut phone, C);
        phone.page().versions[0].copy.clone()
    };
    let its = copy(json!([
        round(1, A, unavailable("file_unreadable")),
        round(2, A, stored("x", A, 10)),
        round(3, A, stored("y", A, 10)),
    ]));
    let x = Copy::Stored {
        artifact: "x".into(),
        sha256: A.into(),
        bytes: 10,
    };
    assert_eq!(its, x);
    let its = copy(json!([
        round(1, A, unavailable("file_unreadable")),
        round(2, A, unavailable("version_mismatch")),
    ]));
    assert_eq!(its, Copy::None(Some("version_mismatch".into())));
    assert_eq!(copy(json!([round(1, A, json!(null))])), Copy::None(None));
}

fn anchored(id: &str, round: u64, anchor: Value) -> Value {
    json!({ "id": id, "round": round, "author": person(), "kind": "comment", "text": id, "anchor": anchor })
}

const fn lines(first: u32, last: u32) -> Where {
    Where::Lines { first, last }
}

/// Without its text, a version still says where its notes were: "Line 8", "Whole file", "Not placed".
#[test]
fn each_version_has_its_own_notes_at_the_lines_that_were_written_down() {
    let anchor =
        |first: i64, last: i64| json!({ "exact": "x", "startLine": first, "endLine": last });
    let notes = json!([
        anchored("n1", 1, json!(null)),
        anchored("n2", 1, anchor(8, 8)),
        anchored("n3", 2, anchor(3, 5)),
        anchored("n4", 1, anchor(5, 3)),
        anchored("n5", 1, json!({ "exact": "x" })),
    ]);
    let rounds = json!([round(1, A, json!(null)), round(2, B, json!(null))]);
    let mut phone = opened(rounds, notes);
    shows(&mut phone, C);
    let versions = &phone.page().versions;
    let its =
        |nth: usize| -> Vec<Where> { versions[nth].notes.iter().map(|note| note.place).collect() };
    assert_eq!(its(0), [lines(3, 5)]);
    assert_eq!(
        its(1),
        [
            Where::Whole,
            lines(8, 8),
            Where::NotPlaced,
            Where::NotPlaced
        ]
    );
}

const SNAPSHOT: &[u8] = include_bytes!("../../fixtures/review-snapshots-v1/snapshot.bin");

fn recorded(name: &str) -> Value {
    let path = format!(
        "{}/fixtures/review-snapshots-v1/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let sample = std::fs::read_to_string(path).expect("a recording");
    serde_json::from_str(&sample.replace("\"<served-at>\"", "5")).expect("JSON")
}

/// The recorded history of five rounds with these notes, while another text is shown.
fn history(notes: Value) -> Phone {
    let mut review = recorded("review-get.json")["reply"].clone();
    review["notes"] = notes;
    let from = FromReview::read(&"<review-id>".into(), &end(Ok(review))).expect("it");
    let mut phone = Phone::new(from.document().clone(), Computer::new());
    phone.does(Event::Open { review: Some(from) });
    shows(&mut phone, C);
    phone
}

/// The recorded copy is shown byte for byte, with the ends of lines of Windows and a zero in it, and its notes stand at
/// their passages in the order of them, and the one on the whole document behind them.
#[test]
fn the_recorded_copy_is_shown_with_its_notes() {
    let anchor = |exact: &str| json!({ "exact": exact, "prefix": "", "suffix": "" });
    let phone = history(json!([
        anchored("exact", 1, anchor("Exact bytes")),
        anchored("whole", 2, json!(null)),
        anchored("heading", 1, anchor("Reviewed")),
        anchored("other", 1, anchor("These words aren't in it.")),
        anchored("later", 3, anchor("Exact bytes")),
    ]));
    assert_eq!(numbers(&phone), [5, 4, 3, 1]);
    let sheet = phone.notes.sheet(1).expect("the first");
    let stat = &recorded("artifact-stat.json");
    let (artifact, bytes) = sheet.copy().expect("a copy");
    assert_eq!(
        **artifact,
        *stat["request"]["params"]["artifactId"]
            .as_str()
            .expect("an id")
    );
    assert_eq!(bytes, SNAPSHOT.len() as u64);
    let text = sheet.check(SNAPSHOT.to_vec()).expect("it's this version");
    assert_eq!(text.text().as_bytes(), SNAPSHOT);
    let as_it_was = sheet.as_it_was(&text);
    let its: Vec<Where> = as_it_was.notes.iter().map(|note| note.place).collect();
    assert_eq!(
        its,
        [lines(1, 1), lines(2, 2), Where::Whole, Where::NotPlaced]
    );
    let rows = as_it_was.lines.expect("two lines").window(0).rows;
    let shown: Vec<_> = (rows.iter())
        .map(|row| (row.is, &*row.text, row.is_noted, &row.notes[..]))
        .collect();
    assert_eq!(
        shown,
        [
            (RowIs::Line(1), "# Reviewed document", true, &[1][..]),
            (
                RowIs::Line(2),
                "Exact bytes, including NUL: \0",
                true,
                &[2][..]
            ),
        ]
    );
}

/// Whatever isn't this very version isn't shown.
#[test]
fn a_copy_is_shown_only_when_it_is_that_version() {
    let phone = history(json!([]));
    let sheet = |number| phone.notes.sheet(number).expect("a version");
    let mut other = SNAPSHOT.to_vec();
    other[0] = b'-';
    assert_eq!(sheet(1).check(other), Err(CannotShow::Mismatch));
    let short = SNAPSHOT[1..].to_vec();
    assert_eq!(sheet(1).check(short), Err(CannotShow::Mismatch));
    assert_eq!(sheet(4).copy(), Err(CannotShow::NoCopy(Copy::TooLarge)));
    let unreadable = Copy::None(Some("file_unreadable".into()));
    assert_eq!(sheet(5).copy(), Err(CannotShow::NoCopy(unreadable)));
    assert!(
        phone.notes.sheet(2).is_none(),
        "that round belongs to the first version"
    );

    // The checksum of the bytes FF FE is right, and they're no text.
    let sum = "b3d510ef04275ca8e698e5b3cbb0ece3949ef9252f0cdc839e9ee347409a2209";
    let mut phone = opened(json!([round(1, sum, stored("x", sum, 2))]), json!([]));
    shows(&mut phone, C);
    let sheet = phone.notes.sheet(1).expect("it");
    assert_eq!(sheet.check(vec![0xFF, 0xFE]), Err(CannotShow::NotText));

    // A record that names other bytes than the version, and one that is too large for a phone.
    let mut phone = opened(json!([round(1, A, stored("x", B, 2))]), json!([]));
    shows(&mut phone, C);
    assert_eq!(
        phone.notes.sheet(1).expect("it").copy(),
        Err(CannotShow::Mismatch)
    );
    let mut phone = opened(json!([round(1, A, stored("x", A, 9 << 20))]), json!([]));
    shows(&mut phone, C);
    assert_eq!(
        phone.notes.sheet(1).expect("it").copy(),
        Err(CannotShow::TooLarge)
    );
}

#[test]
fn only_what_can_be_different_next_time_is_tried_again() {
    use CannotShow::*;
    for (why, again) in [
        (NotReachable, true),
        (Interrupted, true),
        (CannotShow::refused("artifact_unknown"), false),
        (CannotShow::refused("artifact_unauthorized"), false),
        (CannotShow::refused("something_new"), true),
        (NotText, false),
        (TooLarge, false),
        (Mismatch, false),
        (NoCopy(Copy::TooLarge), false),
    ] {
        assert_eq!(why.can_pass(), again, "{why:?}");
    }
    assert_eq!(CannotShow::refused("artifact_unknown"), Gone);
    assert_eq!(CannotShow::refused("forbidden"), NotShared);
}

/// The same words with the same surroundings stand twice. Nobody could say which one a note from the iPhone means, but
/// for the line that was written down with it.
#[test]
fn words_that_stand_twice_are_placed_by_their_line() {
    let block = format!("{}TODO{}", "x".repeat(40), "x".repeat(40));
    let old = text(&format!("{block}\n{block}\n{block} TODO\n"));
    let anchor = |line: u32| json!({ "exact": "TODO", "startLine": line, "endLine": line });
    let notes = json!([
        anchored("n1", 1, anchor(2)),
        anchored("n2", 1, anchor(3)),
        anchored("n3", 1, anchor(9)),
    ]);
    let rounds = json!([round(1, old.version(), json!(null))]);
    let mut phone = opened(rounds, notes);
    shows(&mut phone, C);
    let as_it_was = phone.notes.sheet(1).expect("it").as_it_was(&old);
    let its: Vec<Where> = as_it_was.notes.iter().map(|note| note.place).collect();
    // On the third line it stands twice, and there is no ninth.
    assert_eq!(its, [lines(2, 2), Where::NotPlaced, Where::NotPlaced]);
}

// ---- What has changed.

fn split(text: &str) -> Text {
    Text::new(version(text), text)
}

fn compare(old: &str, new: &str) -> Changes {
    changes_since(&split(old), &split(new), || false).expect("nobody stops it")
}

/// The rows as a person sees them: the sign, the number and the line.
fn seen(changes: &Changes) -> Vec<String> {
    let Changes::Rows(rows) = changes else {
        return vec![format!("{changes:?}")];
    };
    let mut seen = Vec::new();
    while seen.len() < rows.count() {
        seen.extend(rows.window(seen.len()).rows.iter().map(|row| {
            let text = &row.text;
            match row.is {
                RowIs::Line(number) => format!(" {number} {text}"),
                RowIs::Same { new, .. } => format!("={new} {text}"),
                RowIs::Gone(old) => format!("-{old} {text}"),
                RowIs::New(new) => format!("+{new} {text}"),
                RowIs::Folded { first, count } => format!("{count} from {first}"),
            }
        }));
    }
    seen
}

#[test]
fn lines_are_compared_as_on_the_iphone() {
    for (name, old, new, rows) in [
        ("both empty", "", "", &["Nothing"][..]),
        ("from an empty file", "", "a\nb\n", &["+1 a", "+2 b"]),
        ("to an empty file", "a\nb\n", "", &["-1 a", "-2 b"]),
        ("identical", "a\nb\nc\n", "a\nb\nc\n", &["Nothing"]),
        (
            "one line changed",
            "a\nb\nc\n",
            "a\nx\nc\n",
            &["=1 a", "-2 b", "+2 x", "=3 c"],
        ),
        (
            "a block moved down",
            "a\nb\nc\nd\n",
            "c\nd\na\nb\n",
            &["-1 a", "-2 b", "=1 c", "=2 d", "+3 a", "+4 b"],
        ),
        (
            "two lines swapped",
            "a\nb\n",
            "b\na\n",
            &["-1 a", "=1 b", "+2 a"],
        ),
        ("the ends of Windows", "a\r\nb\r\n", "a\nb\n", &["Nothing"]),
        (
            "the ends of Windows with a change",
            "a\r\nb\r\nc\r\n",
            "a\nx\nc\n",
            &["=1 a", "-2 b", "+2 x", "=3 c"],
        ),
        ("a lone return", "a\rb", "a\nb", &["-1 a", "+1 a", "=2 b"]),
        (
            "the last end went",
            "a\nb\n",
            "a\nb",
            &["=1 a", "-2 b", "+2 b"],
        ),
        ("the last end came", "a", "a\n", &["-1 a", "+1 a"]),
        ("empty lines count", "\n\n", "\n", &["=1 ", "-2 "]),
    ] {
        assert_eq!(seen(&compare(old, new)), rows, "{name}");
        assert_eq!(compare(old, new), compare(old, new), "{name}");
    }
}

/// Three unchanged lines stay on each side of a change, none before the first and behind the last, and a row never stands
/// for a single line that could stand there itself.
#[test]
fn unchanged_stretches_are_folded() {
    let text = |lines: std::ops::RangeInclusive<u32>, changed: &[u32]| -> String {
        lines
            .map(|n| match changed.contains(&n) {
                true => format!("new {n}\n"),
                false => format!("{n}\n"),
            })
            .collect()
    };
    let rows = seen(&compare(&text(1..=40, &[]), &text(1..=40, &[10, 25])));
    assert_eq!(
        rows,
        [
            "6 from 1",
            "=7 7",
            "=8 8",
            "=9 9",
            "-10 10",
            "+10 new 10",
            "=11 11",
            "=12 12",
            "=13 13",
            "8 from 14",
            "=22 22",
            "=23 23",
            "=24 24",
            "-25 25",
            "+25 new 25",
            "=26 26",
            "=27 27",
            "=28 28",
            "12 from 29",
        ]
    );
    // Seven between two changes stay, and eight become three, a row for two, and three.
    let between = |second: u32| {
        seen(&compare(
            &text(1..=second, &[]),
            &text(1..=second, &[1, second]),
        ))
    };
    assert_eq!(between(9).len(), 4 + 7);
    assert!(between(10).contains(&"2 from 5".to_owned()));

    // "Show where this was" finds the row, also of a line that is folded.
    let Changes::Rows(rows) = compare(&text(1..=40, &[]), &text(3..=40, &[10])) else {
        panic!("it has changed");
    };
    let row = |line| rows.window(rows.row_of(line).expect("a row")).rows[0].is;
    assert_eq!(row(1), RowIs::Gone(1));
    assert_eq!(row(3), RowIs::Same { old: 3, new: 1 });
    assert_eq!(row(10), RowIs::Gone(10));
    assert_eq!(
        row(30),
        RowIs::Folded {
            first: 12,
            count: 27
        }
    );
    assert_eq!(rows.row_of(41), None);
}

/// Over many pairs of short texts, as many lines stay as a table of all possibilities allows, and the rows give both
/// texts back.
#[test]
fn the_comparison_is_a_smallest_one_and_gives_both_texts_back() {
    let mut random = Random::new(0x5EED);
    for _ in 0..3_000 {
        let letters = [2, 4, 12][random.below(3)];
        let mut some = |most: usize| -> Vec<String> {
            let count = random.below(most);
            (0..count)
                .map(|_| format!("l{}", random.below(letters)))
                .collect()
        };
        let (a, b) = (some(24), some(24));
        let whole = |lines: &[String]| {
            lines
                .iter()
                .map(|line| format!("{line}\n"))
                .collect::<String>()
        };
        let (old, new) = (split(&whole(&a)), split(&whole(&b)));
        let (mut stays, mut before, mut after) = (0, Vec::new(), Vec::new());
        match changes_since(&old, &new, || false).expect("nobody stops it") {
            Changes::Rows(rows) => {
                for row in rows.window(0).rows {
                    match row.is {
                        RowIs::Same { old, new } => {
                            stays += 1;
                            assert_eq!(
                                (old as usize, new as usize),
                                (before.len() + 1, after.len() + 1)
                            );
                            before.push(a[old as usize - 1].clone());
                            after.push(row.text);
                        }
                        RowIs::Gone(old) => {
                            assert_eq!(old as usize, before.len() + 1);
                            before.push(row.text);
                        }
                        RowIs::New(new) => {
                            assert_eq!(new as usize, after.len() + 1);
                            after.push(row.text);
                        }
                        RowIs::Folded { first, count } => {
                            let first = first as usize - 1;
                            assert_eq!(first, after.len());
                            let lines = &b[first..first + count as usize];
                            stays += lines.len();
                            before.extend_from_slice(lines);
                            after.extend_from_slice(lines);
                        }
                        RowIs::Line(_) => panic!("that's for one text alone"),
                    }
                }
                assert_ne!(a, b);
            }
            Changes::Nothing => {
                assert_eq!(a, b);
                continue;
            }
            Changes::TooLong => panic!("it's short"),
        }
        assert_eq!((&before, &after), (&a, &b));
        assert_eq!(stays, longest(&a, &b), "{a:?} to {b:?}");
    }
}

fn longest(a: &[String], b: &[String]) -> usize {
    let mut table = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            table[i][j] = if a[i] == b[j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    table[0][0]
}

#[test]
fn a_text_of_more_than_20_000_lines_is_too_long() {
    let most = "x\n".repeat(20_000);
    let changed = format!("{}y\n", "x\n".repeat(19_999));
    let rows = seen(&compare(&most, &changed));
    assert_eq!(rows[0], "19996 from 1");
    assert_eq!(rows[4..], ["-20000 x", "+20000 y"]);
    let more = format!("{most}x");
    assert_eq!(compare(&more, "x\n"), Changes::TooLong);
    assert_eq!(compare("x\n", &more), Changes::TooLong);

    // Its notes are listed all the same.
    let old = split(&more);
    let rounds = json!([round(1, old.version(), json!(null))]);
    let mut phone = opened(rounds, json!([anchored("n1", 1, json!(null))]));
    shows(&mut phone, C);
    let as_it_was = phone.notes.sheet(1).expect("it").as_it_was(&old);
    assert_eq!((as_it_was.lines, as_it_was.notes.len()), (None, 1));
}

/// Nobody has to wait for a comparison that nobody wants any more.
#[test]
fn a_long_comparison_can_be_broken_off() {
    let mut random = Random::new(1);
    let mut some = || -> String {
        (0..4_000)
            .map(|_| format!("{}\n", random.below(40)))
            .collect()
    };
    let (old, new) = (split(&some()), split(&some()));
    let mut asked = 0;
    let end = changes_since(&old, &new, || {
        asked += 1;
        asked == 3
    });
    assert_eq!((end, asked), (Err(Stopped), 3));
}

/// The screen gets a piece at a time, and a long line is cut between two letters and says how much is missing.
#[test]
fn a_screen_gets_at_most_200_rows_and_long_lines_are_cut() {
    let long = "🏳️‍🌈".repeat(1_000);
    let old = split(&format!("{long}\n{}", "line\n".repeat(500)));
    let rounds = json!([round(1, old.version(), json!(null))]);
    let mut phone = opened(rounds, json!([]));
    shows(&mut phone, C);
    let lines = phone
        .notes
        .sheet(1)
        .expect("it")
        .as_it_was(&old)
        .lines
        .expect("lines");
    assert_eq!(lines.count(), 501);
    let window = lines.window(0);
    assert_eq!(window.rows.len(), 200);
    let (row, letter) = (&window.rows[0], "🏳️‍🌈".len());
    assert_eq!(row.text.len(), 2_000 / letter * letter);
    assert_eq!(row.missing as usize, long.len() - row.text.len());
    assert_eq!(lines.window(400).rows.len(), 101);
    assert_eq!(lines.window(501).rows.len(), 0);
}

/// One more letter in a note asks for no list of versions.
#[test]
fn a_typed_letter_changes_nothing_of_the_versions() {
    let mut phone = Phone::reading(Computer::new());
    phone.writes(Writes::Comment, "three weeks", "Two");
    phone.sends();
    phone.settles();
    phone.does(Event::Text(text("# Harbor\n\nNew.\n")));
    let key = phone.writes(Writes::Comment, "New", "O");
    let before: Vec<Arc<str>> = (phone.page().versions.iter())
        .map(|version| version.version.clone())
        .collect();
    let output = phone.types(Field::Words(key.clone()), "Oh");
    assert_eq!(output.changed, [Changed::Row(key)]);
    let after = phone.page().versions.iter().map(|version| &version.version);
    assert!(
        before
            .iter()
            .zip(after)
            .all(|(one, other)| Arc::ptr_eq(one, other))
    );
}
