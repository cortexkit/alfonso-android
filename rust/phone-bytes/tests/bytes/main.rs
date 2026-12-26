//! What Rust can say alone about the bytes. That Kotlin reads the same out of them is tested in `bridge/`.

use phone_bytes::examples::{self, Example, FeaturePages, Pages, Random, Up};
use phone_bytes::{Malformed, arrived, command, opening, signal, view};
use phone_core::Kind;
use phone_flat as flat;
use phone_flat::flatbuffers;

#[test]
fn everything_that_is_written_can_be_read() {
    let mut random = Random::new(1);
    let (mut pages, mut features) = (Pages::default(), FeaturePages::default());
    for _ in 0..1_000 {
        for example in [
            examples::next(&mut random),
            pages.change(&mut random),
            features.change(&mut random),
        ] {
            let read = flatbuffers::root::<flat::Down<'_>>(&example.bytes);
            assert!(read.is_ok(), "{}", example.text);
        }
    }
}

/// The names of ids, which differ from each other in the examples.
fn ids(text: &str) -> impl Iterator<Item = &str> {
    text.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '-')
        .filter(|word| word.starts_with("id-"))
}

/// Whatever Rust keeps out of its records, Kotlin's `toString` keeps out of them, too. Both the rule for Kotlin and the text in the
/// examples come from phone-mirror. What Rust writes doesn't, so a mistake there is found here.
#[test]
fn kotlins_texts_show_nothing_that_rust_hides() {
    let words: Vec<_> = examples::plain_words().collect();
    assert!(words.len() > 5);
    let mut random = Random::new(7);
    let mut seen = 0;
    for _ in 0..3_000 {
        let down = examples::next(&mut random);
        let up = Up::ALL.map(|up| up.example(&mut random));
        let of_an_alert = [
            examples::alert_says(&mut random),
            examples::target(&mut random),
        ];
        for Example { text, record, .. } in up.iter().chain([&down]).chain(&of_an_alert) {
            for id in ids(text) {
                assert!(
                    record.contains(id),
                    "{id} is only in\n{text}\nand not in\n{record}"
                );
                seen += 1;
            }
            for word in &words {
                let (shown, by_rust) = (text.matches(word).count(), record.matches(word).count());
                assert!(
                    shown <= by_rust,
                    "{word:?} is in\n{text}\nand not as often in\n{record}"
                );
                seen += shown;
            }
        }
    }
    assert!(seen > 10_000, "the texts say hardly anything: {seen}");
}

#[test]
fn everything_that_comes_up_is_read_as_it_was() {
    let mut random = Random::new(3);
    for up in Up::ALL {
        for _ in 0..1_000 {
            let Example { bytes, text, .. } = up.example(&mut random);
            let again = up.again(&bytes);
            assert_eq!(again.as_deref(), Some(&*bytes), "{up:?}: {text}");
        }
    }
}

/// The core has to be able to say no by name, whatever has happened to the bytes.
#[test]
fn a_command_that_cant_be_read_keeps_its_id() {
    let mut random = Random::new(4);
    for _ in 0..50 {
        let whole = Up::Command.example(&mut random).bytes;
        // The last few bytes can be there only to fill up, so that nobody misses them.
        for end in 0..whole.len().saturating_sub(8) {
            let read = command(7, &whole[..end]);
            assert_eq!(read.id, 7);
            assert_eq!(read.kind, Kind::Malformed, "cut off after {end}");
        }
    }
}

/// Nothing that comes from the other side may lead out of its memory or cause a panic.
#[test]
fn damaged_bytes_never_panic() {
    let mut random = Random::new(2);
    for round in 0..10_000 {
        let mut damaged = Up::ALL[round % Up::ALL.len()]
            .example(&mut random)
            .bytes
            .to_vec();
        for _ in 0..=random.below(3) {
            let place = random.below(damaged.len());
            damaged[place] = random.below(256) as u8;
        }
        assert_eq!(command(7, &damaged).id, 7);
        let _ = (signal(&damaged), opening(&damaged), view(&damaged));
        let _ = arrived(&damaged);
    }
}

/// A test that fails prints values, and the app's record gets them, too.
#[test]
fn no_text_shows_a_secret() {
    let mut random = Random::new(5);
    for _ in 0..2_000 {
        let text = Up::Command.example(&mut random).text;
        assert!(!text.contains("Joining(what"), "{text}");
        assert!(!text.contains("Secret(text"), "{text}");
    }
}

#[test]
fn no_bytes_name_no_page() {
    assert_eq!(view(&[]), Ok(None));
    assert_eq!(view(&[1, 2, 3]), Err(Malformed));
}

/// Not a test: `ALFONSO_PAGES=<folder> cargo test --release -p phone-bytes -- --ignored --nocapture large` prints a table and leaves the
/// bytes in the folder, where MeasureTest in `bridge/` reads them. No time of a build server says how long a phone needs.
#[test]
#[ignore = "it measures"]
fn how_large_pages_are_and_how_long_they_take() {
    let folder = std::env::var_os("ALFONSO_PAGES").map(std::path::PathBuf::from);
    for (at, page) in examples::large().iter().enumerate() {
        let (name, bytes) = (page.name, page.bytes());
        let mut times: Vec<_> = (0..2_000)
            .map(|_| {
                let began = std::time::Instant::now();
                std::hint::black_box(std::hint::black_box(page).bytes());
                began.elapsed()
            })
            .collect();
        times.sort();
        let (half, most) = (times[times.len() / 2], times[times.len() * 95 / 100]);
        println!(
            "RUST {name}: {} bytes, half under {half:?}, 95 of 100 under {most:?}",
            bytes.len()
        );
        if let Some(folder) = &folder {
            std::fs::create_dir_all(folder).expect("a folder for the pages");
            std::fs::write(folder.join(format!("{at} {name}")), &*bytes).expect("a file");
        }
    }
}

/// The list of a run is the largest thing that crosses. It mustn't cross again because its computer doesn't answer just then.
#[test]
fn a_piece_that_has_not_changed_does_not_cross_again() {
    let sizes: Vec<_> = (examples::large().iter())
        .filter(|page| page.name.starts_with("run"))
        .map(|page| page.bytes().len())
        .collect();
    let [whole, same, changed] = sizes[..] else {
        panic!("three pages of a run: {sizes:?}")
    };
    assert!(whole > 50_000 && changed > 50_000, "{sizes:?}");
    assert!(same < 500, "{sizes:?}");
}
