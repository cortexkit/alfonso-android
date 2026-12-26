//! Prints how long one picture of each kind takes, and how long its color.
//!
//! ```text
//! cargo run --release -p phone-core --example avatar_times [edge in pixels] [genomes of each kind]
//! ```
//!
//! It needs no file and no argument, so it also runs on a phone: build it for the phone's processor, push it to
//! `/data/local/tmp` and start it there. The numbers of an emulator say nothing.

use std::time::{Duration, Instant};

use phone_core::{Library, Mood, Painter};
use phone_pictures::{Drawing, Kind};

/// The chosen Fonso in the dock, on a phone with two pixels for each of Android's units of length.
const EDGE: u32 = 132;
const GENOMES: u64 = 20;

/// Any bytes are a creature, so these are as good as real ones.
fn genome(kind: &str, number: u64) -> Vec<u8> {
    let length = if kind == "creature.classic" {
        1_024
    } else {
        16_384
    };
    // SplitMix64.
    let mut state = number;
    let mut next = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (mixed ^ (mixed >> 31)) as u8
    };
    (0..length).map(|_| next()).collect()
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1_000.0
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let mut number = |otherwise: u64| {
        let argument = arguments.next();
        argument.map_or(otherwise, |text| text.parse().expect("a number"))
    };
    let edge = u32::try_from(number(EDGE.into())).expect("a size in pixels");
    let genomes = number(GENOMES).max(1);
    println!(
        "{edge} pixels, {genomes} genomes of each kind, in five moods. Milliseconds for one picture:"
    );
    println!(
        "{:<26} {:>8} {:>8} {:>8} {:>8}",
        "", "least", "middle", "most", "color"
    );
    for Kind { name, versions } in Library::kinds() {
        let version = *versions.last().expect("each has one");
        let (mut times, mut colors) = (Vec::new(), Vec::new());
        for number in 0..genomes {
            let genome = genome(&name, number);
            let began = Instant::now();
            Library.color(&genome, &name, version).expect("a color");
            colors.push(began.elapsed());
            for mood in [
                Mood::Neutral,
                Mood::Working,
                Mood::Waiting,
                Mood::Blocked,
                Mood::Sleepy,
            ] {
                let drawing = Drawing {
                    file: "".into(),
                    genome: genome.clone().into(),
                    kind: name.as_str().into(),
                    version,
                    mood,
                    pixels: edge,
                    shadow: true,
                    with_color: false,
                };
                let began = Instant::now();
                Library.draw(&drawing).expect("it's drawn");
                times.push(began.elapsed());
            }
        }
        times.sort_unstable();
        colors.sort_unstable();
        println!(
            "{:<26} {:>8.2} {:>8.2} {:>8.2} {:>8.3}",
            format!("{name} {version}"),
            milliseconds(times[0]),
            milliseconds(times[times.len() / 2]),
            milliseconds(times[times.len() - 1]),
            milliseconds(colors[colors.len() / 2]),
        );
    }
}
