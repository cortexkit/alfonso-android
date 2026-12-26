//! The core of the app as Java calls it: its functions, the clocks of the phone, and its log.
//!
//! | File | What it has |
//! |---|---|
//! | `java` | the functions that Java finds by their names. With `clock` and `record` the only `unsafe` of our own |
//! | `bridge` | what they do, in ordinary Rust: bytes in, bytes out |
//! | `driver` | who talks to the computers: the real driver, a demo, or the test world in its place |
//! | `clock`, `record` | the time and the log of the phone |
//! | `hooks` | only for the tests of `bridge/` |
//! | `measured` | only with the test world: what `app/src/measured` orders from outside |
//!
//! It knows no rule of the app and no layout of the bytes. Kotlin's side is `NativeLibrary.kt` in `bridge/`.
//!
//! # A panic never reaches Java
//!
//! One in the core ends the core, and Kotlin opens the next one. One in these functions would be a mistake in this crate;
//! it becomes a Java exception. What a panic says is never written down and never becomes the text of an exception, because
//! it can quote what the person has written. The log gets its place in the code.

mod bridge;
mod clock;
mod driver;
#[cfg(feature = "test-hooks")]
mod hooks;
mod java;
#[cfg(all(test, feature = "net", target_os = "linux"))]
mod kept_apart;
#[cfg(feature = "test-world")]
mod measured;
mod record;

/// The formats of the files on the phone, for `scripts/release_checks.py`, which looks for them in the finished library.
/// Being exported keeps the linker from leaving out what no code reads.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
static ALFONSO_FILES: [u8; phone_store::FORMATS.len()] = phone_store::FORMATS;

#[cfg(test)]
mod tests {
    /// With a second crate type, Cargo builds the released library without link-time optimization and says nothing. Built that way, the
    /// library is a fifth larger than with it.
    #[test]
    fn the_library_is_the_only_crate_type() {
        let types: Vec<_> = include_str!("../Cargo.toml")
            .lines()
            .filter(|line| line.starts_with("crate-type"))
            .collect();
        assert_eq!(types, [r#"crate-type = ["cdylib"]"#]);
    }
}
