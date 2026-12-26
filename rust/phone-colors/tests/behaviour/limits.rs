//! How much is read, and how much is held.

use phone_colors::{LONGEST_LINE, MOST_TEXT};

use crate::code;

#[test]
fn only_what_was_asked_for_is_read_and_nothing_twice() {
    let mut code = code("rust");
    for line in 0..4_000 {
        code.add(&format!("let a{line} = \"text\"; // remark"));
    }
    assert_eq!(code.lines_read(), 0);
    assert_eq!(code.parts(0..40).len(), 40);
    assert_eq!(code.lines_read(), 40);
    code.parts(10..40);
    code.parts(0..0);
    assert_eq!(code.lines_read(), 40);
    // Those in between have to be read, because one of them could begin a remark.
    assert!(code.parts(1_000..1_100).iter().all(|parts| parts.len() > 3));
    assert_eq!(code.lines_read(), 1_100);
}

#[test]
fn a_new_line_is_the_only_one_that_is_read() {
    let mut code = code("rust");
    for line in 0..1_000 {
        code.add("let a = 1;");
        code.parts(line..line + 1);
    }
    let read = code.lines_read();
    assert!(read <= 2_000, "{read} lines were read for 1,000");
}

#[test]
fn a_line_that_is_too_long_has_no_parts_but_what_it_opens_counts() {
    let mut code = code("rust");
    let words = |size: usize| format!("/* {}", "a".repeat(size - 3));
    code.add("1");
    code.add(&words(LONGEST_LINE + 1));
    code.add("still a remark */ 2");
    code.add(&words(LONGEST_LINE));
    let lines = code.parts(0..4);
    assert_eq!(lines.iter().map(Vec::len).collect::<Vec<_>>(), [1, 0, 2, 1]);
    assert_eq!(lines[2][0].kind.name(), "comment");
}

#[test]
fn a_line_that_is_only_known_in_part_has_no_parts() {
    let mut code = code("rust");
    code.add("1");
    code.add_unknown();
    code.add("2");
    assert_eq!(
        code.parts(0..3).iter().map(Vec::len).collect::<Vec<_>>(),
        [1, 0, 1]
    );
}

#[test]
fn what_is_behind_the_limit_has_no_parts_and_costs_nothing() {
    let mut code = code("rust");
    let line = "let a = [1, 2, 3, 4, 5, 6, 7, 8, 9]; // remark";
    let fit = MOST_TEXT / (line.len() + 1);
    for _ in 0..3 * fit {
        code.add(line);
    }
    let last = code.parts(fit - 10..fit + 10);
    let known = last.iter().filter(|parts| !parts.is_empty()).count();
    assert!(
        (9..=11).contains(&known) && last[19].is_empty(),
        "{known} of the last lines are known"
    );
    assert!(code.lines_read() <= fit + 1);
    assert_eq!(code.parts(2 * fit..2 * fit + 5), vec![Vec::new(); 5]);
    // The cheapest phone that counts has 3 GB for everything, and an app gets a small part of them.
    assert!(
        code.memory() < 16 * MOST_TEXT,
        "{} bytes are held for {MOST_TEXT}",
        code.memory()
    );
    code.add(&"a".repeat(10 * MOST_TEXT));
    code.add("1");
    assert!(code.parts(3 * fit + 1..3 * fit + 2)[0].is_empty());
}

#[test]
fn a_line_that_doesnt_exist_has_no_entry() {
    let mut code = code("rust");
    assert!(code.parts(0..10).is_empty());
    code.add("1");
    assert_eq!(code.parts(0..10).len(), 1);
    assert!(code.parts(5..10).is_empty());
    #[allow(clippy::reversed_empty_ranges)]
    let backwards = code.parts(10..0);
    assert!(backwards.is_empty());
}

/// Whatever a Fonso writes: signs in any order never stop the app, and every line gets its entry.
#[test]
fn random_signs_are_read_in_every_language() {
    let signs: Vec<char> = "\"'`/*#<>{}()[]\\$%&|=-+:;,.@!? \tabzEOF01ß日🚢\u{0}\u{301}\u{200D}\r"
        .chars()
        .collect();
    let mut chance = 3_u64;
    let mut next = |below: usize| {
        chance = chance
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (chance >> 33) as usize % below
    };
    for language in rune_highlights::Lang::all() {
        let mut code = code(language.name());
        for _ in 0..60 {
            let line: String = (0..next(60)).map(|_| signs[next(signs.len())]).collect();
            code.add(&line);
            let parts = code.parts(code.count() - 1..code.count());
            let units = line.encode_utf16().count();
            assert!(
                parts[0].iter().all(|part| part.units.end as usize <= units),
                "{}: {line:?}",
                language.name()
            );
        }
        assert_eq!(code.parts(0..60).len(), 60);
        assert!(
            code.lines_read() >= 60,
            "Rune gave up on {}",
            language.name()
        );
    }
}
