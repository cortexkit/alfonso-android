//! Making a passage and finding it again. The first cases are the iPhone's, one by one and by their names
//! (`MarkdownAnchorTests.swift`). Where they go through the iPhone's own drawing of Markdown, the bytes stand here that it
//! would give.

use std::ops::Range;

use phone_notes::{CannotQuote, Passage, Place, Text, find_all};

use crate::support::{Random, cases, text};

const FAMILY: &str = "👩‍👩‍👧‍👦";

fn bytes(value: &str, file: &str) -> Range<usize> {
    let start = file.find(value).expect("it's there");
    start..start + value.len()
}

fn make(file: &str, bytes: Range<usize>) -> Passage {
    Passage::of(&text(file), bytes).expect("a passage")
}

fn found(bytes: Range<usize>, first_line: u32, last_line: u32) -> Option<Place> {
    Some(Place {
        bytes,
        first_line,
        last_line,
    })
}

#[test]
fn source_anchor_round_trips_with_byte_offsets_lines_and_opaque_encoding() {
    let file = "start\r\n**中👩‍👩‍👧‍👦e\u{301}**\r\nlast";
    let range = bytes("**中👩‍👩‍👧‍👦e\u{301}**", file);
    let passage = make(file, range.clone());
    assert_eq!(&**passage.exact(), "**中👩‍👩‍👧‍👦e\u{301}**");
    assert_eq!(range.start, 7);
    assert_eq!(passage.prefix(), "start\r\n");
    assert_eq!(passage.suffix(), "\r\nlast");
    assert_eq!(passage.find(&text(file)), found(range, 2, 2));
    let kept = serde_json::to_string(&passage).expect("JSON");
    assert_eq!(
        serde_json::from_str::<Passage>(&kept).expect("JSON"),
        passage
    );
}

#[test]
fn rendered_selection_and_block_anchor_quote_source_rather_than_presentation() {
    // The selection "bold and italic" begins behind the first marks and ends before the last one. Those between belong
    // to it.
    let file = "## **bold** and *italic*";
    let passage = make(file, 5..23);
    assert_eq!(&**passage.exact(), "bold** and *italic");
    let whole = make(file, 0..file.len());
    assert_eq!(&**whole.exact(), file);
    assert_eq!((whole.prefix(), whole.suffix()), ("", ""));
}

#[test]
fn edits_elsewhere_move_the_quote_and_recompute_inclusive_lines() {
    let file = "before\nquote\nsecond\nafter";
    let passage = make(file, bytes("quote\nsecond", file));
    let changed = format!("new 👋\n{file}");
    let there = bytes("quote\nsecond", &changed);
    assert_eq!(passage.find(&text(&changed)), found(there, 3, 4));
    // A quote that takes its line's break ends on that line, not the next.
    let line = bytes("quote\n", file);
    assert_eq!(
        make(file, line.clone()).find(&text(file)),
        found(line, 2, 2)
    );
}

#[test]
fn deleted_and_duplicated_quotes_become_outdated() {
    let passage = make("quote", 0..5);
    assert_eq!(passage.find(&text("deleted")), None);
    assert_eq!(passage.find(&text("quote quote")), None);
}

#[test]
fn exactly_one_contextual_match_wins_even_when_the_quote_is_repeated() {
    let file = "left quote right";
    let passage = make(file, bytes("quote", file));
    let changed = format!("other quote elsewhere\n{file}");
    let end = changed.len();
    assert_eq!(
        passage.find(&text(&changed)),
        found(end - 11..end - 6, 2, 2)
    );
}

#[test]
fn unique_exact_match_survives_changed_context() {
    let passage = make("left quote right", 5..10);
    let changed = text("new quote surrounding text");
    assert_eq!(passage.find(&changed), found(4..9, 1, 1));
}

#[test]
fn neither_proximity_nor_one_matching_context_resolves_ambiguity() {
    let passage = make("left quote right", 5..10);
    let halves = text("left quote WRONG; WRONG quote right");
    assert_eq!(passage.find(&halves), None);
    let twice = text("left quote right\nleft quote right");
    assert_eq!(passage.find(&twice), None);
}

#[test]
fn overlapping_exact_occurrences_are_ambiguous() {
    assert_eq!(make("aa", 0..2).find(&text("aaa")), None);
}

#[test]
fn quotes_match_literal_bytes_rather_than_canonical_unicode_equivalents() {
    assert_eq!(make("é", 0..2).find(&text("e\u{301}")), None);
}

#[test]
fn contexts_keep_at_most_thirty_two_whole_grapheme_clusters() {
    let before = FAMILY.repeat(4) + &"中".repeat(30);
    let after = "e\u{301}".repeat(34);
    let file = format!("{before}Q{after}");
    let passage = make(&file, bytes("Q", &file));
    assert_eq!(passage.prefix(), FAMILY.repeat(2) + &"中".repeat(30));
    assert_eq!(passage.suffix(), "e\u{301}".repeat(32));
}

#[test]
fn exact_byte_cap_accepts_the_boundary_and_refuses_instead_of_truncating() {
    let boundary = "😀".repeat(1_024);
    assert_eq!(**make(&boundary, 0..4_096).exact(), boundary);
    let large = text(&(boundary + "x"));
    assert_eq!(Passage::of(&large, 0..4_097), Err(CannotQuote::TooLong));
}

#[test]
fn prefix_keeps_the_nearest_whole_clusters_that_fit_in_two_hundred_fifty_six_bytes() {
    // 32 letters of 8 bytes each fill the limit exactly.
    let exact_fit = "😀\u{301}\u{301}".repeat(33) + "Q";
    let fitted = make(&exact_fit, bytes("Q", &exact_fit));
    assert_eq!(fitted.prefix(), "😀\u{301}\u{301}".repeat(32));
    assert_eq!(fitted.prefix().len(), 256);
    // Eleven families of 25 bytes would be 275 bytes.
    let file = FAMILY.repeat(11) + "Q";
    let q = bytes("Q", &file);
    let passage = make(&file, q.clone());
    assert_eq!(passage.prefix(), FAMILY.repeat(10));
    assert_eq!(passage.prefix().len(), 250);
    assert_eq!(passage.find(&text(&file)), found(q, 1, 1));
    // One letter that is larger than the limit ends the surroundings there.
    let huge = format!("xa{}Q", "\u{301}".repeat(300));
    assert_eq!(make(&huge, bytes("Q", &huge)).prefix(), "");
}

#[test]
fn suffix_keeps_the_nearest_whole_clusters_that_fit_in_two_hundred_fifty_six_bytes() {
    let file = format!("Q{}", FAMILY.repeat(11));
    let passage = make(&file, 0..1);
    assert_eq!(passage.suffix(), FAMILY.repeat(10));
    assert_eq!(passage.suffix().len(), 250);
    assert_eq!(passage.find(&text(&file)), found(0..1, 1, 1));
}

#[test]
fn invalid_byte_ranges_and_partial_graphemes_are_typed_refusals() {
    for range in [0..0, 0..1, 1..4, 0..9] {
        let refused = Passage::of(&text("😀"), range);
        assert_eq!(refused, Err(CannotQuote::NotAPassage));
    }
    // Each of these ends between two signs of one letter: before an accent, or within a family.
    let clusters = "xe\u{301}👩‍👩‍👧‍👦y";
    for range in [1..2, 2..4, 4..8, 8..30] {
        let refused = Passage::of(&text(clusters), range);
        assert_eq!(refused, Err(CannotQuote::NotAPassage));
    }
    assert_eq!(&**make(clusters, 1..29).exact(), "e\u{301}👩‍👩‍👧‍👦");
}

// ---- What the iPhone has no case for.

/// The rule of the iPhone in its plainest form, which reads the text once for each passage.
fn plainly(text: &Text, passage: &Passage) -> Option<Range<usize>> {
    let source = text.text().as_bytes();
    let quote = passage.exact().as_bytes();
    let all: Vec<usize> = (0..source.len())
        .filter(|start| source[*start..].starts_with(quote))
        .collect();
    let around: Vec<usize> = (all.iter().copied())
        .filter(|start| {
            source[..*start].ends_with(passage.prefix().as_bytes())
                && source[start + quote.len()..].starts_with(passage.suffix().as_bytes())
        })
        .collect();
    let start = match (&around[..], &all[..]) {
        ([one], _) | (_, [one]) => *one,
        _ => return None,
    };
    Some(start..start + quote.len())
}

/// Many passages at once are found as each one is alone, in texts that repeat themselves a lot.
#[test]
fn many_passages_are_found_as_each_one_is_alone() {
    cases("many_passages_are_found", 400, |case| {
        let mut random = Random::new(case);
        let letters = [
            "a", "b", "ab", "\n", "é", "👍🏽", FAMILY, "\r\n", "ש", "e\u{301}",
        ];
        let kinds = 1 + random.below(letters.len());
        let write = |length: usize, random: &mut Random| {
            (0..length)
                .map(|_| letters[random.below(kinds)])
                .collect::<String>()
        };
        let old = text(&write(60, &mut random));
        let new = text(&write(60, &mut random));
        let mut passages = Vec::new();
        for _ in 0..40 {
            let (one, other) = (random.below(old.text().len() + 1), random.below(12));
            passages.extend(Passage::of(&old, one..one + other).ok());
        }
        let wanted: Vec<&Passage> = passages.iter().collect();
        for text in [&old, &new] {
            let found = find_all(text, &wanted).places;
            for (passage, place) in passages.iter().zip(found) {
                let place = place.map(|place| place.bytes);
                assert_eq!(place, plainly(text, passage), "{:?}", passage.exact());
            }
        }
    });
}

/// A selection from any letter to any letter gives a quote that stands in the source, and finding it gives the same place.
#[test]
fn any_selection_of_a_mixed_document_comes_back_to_its_place() {
    let file = "# שלום 👋🏽\n\n- [Plan](https://example.org/plan) with **three** phases\n\n| A | B |\n|---|---|\n| e\u{301}t\u{e9} | 👩‍👩‍👧‍👦 |\n\n```rust\nfn main() {}\n```\n";
    let shown = text(file);
    let mut count = 0;
    for start in 0..file.len() {
        for end in start + 1..=file.len() {
            let Ok(passage) = Passage::of(&shown, start..end) else {
                continue;
            };
            count += 1;
            assert_eq!(&**passage.exact(), &file[start..end]);
            let place = passage.find(&shown).expect("it's there");
            assert_eq!(place.bytes, start..end);
        }
    }
    assert!(count > 5_000, "{count}");
}

/// A hundred passages in the largest document read it once, and look at a few bytes around each place that fits.
#[test]
fn a_hundred_passages_read_half_a_megabyte_once() {
    let mut file = String::new();
    let mut line = 0;
    while file.len() < 512 * 1024 {
        line += 1;
        file += &format!("Line {line} says that the pier needs lamp {line} before the winter.\n");
    }
    let shown = text(&file);
    let passages: Vec<Passage> = (1..=100)
        .map(|nth| make(&file, bytes(&format!("needs lamp {}", nth * 50), &file)))
        .collect();
    let found = find_all(&shown, &passages.iter().collect::<Vec<_>>());
    assert!(found.places.iter().all(Option::is_some));
    let more = found.read - file.len();
    assert!(
        more < 100_000,
        "{more} bytes beside the {} of the text",
        file.len()
    );
}

/// The worst text for a search: one letter only, and quotes that are everywhere in it.
#[test]
fn a_text_of_one_letter_is_read_once_too() {
    let file = "a".repeat(512 * 1024);
    let shown = text(&file);
    let passages: Vec<Passage> = (1..=100)
        .map(|nth| make(&file, nth * 100..nth * 100 + nth * 40))
        .collect();
    let found = find_all(&shown, &passages.iter().collect::<Vec<_>>());
    assert!(found.places.iter().all(Option::is_none));
    // The rest is what stands around the first places of each quote, until two of them fit.
    assert!(found.read < file.len() + 250_000, "{}", found.read);
}
