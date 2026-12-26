//! Where the lines of the app go: into Android's own log, for whoever has the phone at a computer, and into the record that the person can
//! look at and share. No word of a person may get into either. The log gets more: which computer it was by its key, and the words of the
//! system.

use std::fmt::Write as _;
use std::panic;
use std::sync::{Arc, Once, OnceLock};

use phone_core::Note;
use phone_core::phone_record::{Line, Recorder};

/// Under this name the lines stand in the log. Kotlin's side uses the same one.
#[cfg(target_os = "android")]
const TAG: &std::ffi::CStr = c"alfonso-core";

/// Writes down what the core has noted. None of its notes holds a word, a name or a secret. The core itself brings it into the record.
pub(crate) fn note(note: Note) {
    line(&format!("{note:?}"));
}

/// Writes down what the driver has noted. Only the words of a panic can quote somebody, and those don't get in here.
#[cfg(feature = "net")]
pub(crate) fn net(noted: phone_net::Line, recorder: &Recorder) {
    phone_net::record(&noted, recorder);
    match noted {
        phone_net::Line::Died(_) => line("net: Died(..)"),
        noted => line(&format!("net: {noted:?}")),
    }
}

/// How far the phone's own time is ahead of UTC at this time of day, in minutes. 0 when the system doesn't know it.
pub(crate) fn zone(real: i64) -> i32 {
    #[allow(
        irrefutable_let_patterns,
        clippy::useless_conversion,
        reason = "phones with 32 bits have a shorter time_t"
    )]
    let Ok(seconds) = libc::time_t::try_from(real.div_euclid(1_000)) else {
        return 0;
    };
    let mut local = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: both places live until the call is over, and `localtime_r` keeps nothing of them.
    #[allow(unsafe_code)]
    let written = unsafe { libc::localtime_r(&raw const seconds, local.as_mut_ptr()) };
    if written.is_null() {
        return 0;
    }
    // SAFETY: the answer wasn't null, so the system has filled all of it.
    #[allow(unsafe_code)]
    let local = unsafe { local.assume_init() };
    i32::try_from(local.tm_gmtoff / 60).unwrap_or(0)
}

/// The record that gets what happens outside of a core: panics and alerts. It's the first one of this process, and there is another one
/// only for a demo.
static OF_THE_PROCESS: OnceLock<Arc<Recorder>> = OnceLock::new();

pub(crate) fn is_there(recorder: &Arc<Recorder>) {
    let _ = OF_THE_PROCESS.set(recorder.clone());
}

/// Notes something that happens outside of a core. While no core was opened yet in this process, nobody knows where the record lies, and
/// only Android's log has it.
pub(crate) fn says(line: Line) {
    if let Some(recorder) = OF_THE_PROCESS.get() {
        recorder.write(line);
    }
}

/// Writes one line. On Android it goes to the system's log, which takes it into memory, so nobody waits for the storage.
#[cfg(target_os = "android")]
pub(crate) fn line(text: &str) {
    use std::ffi::{CString, c_char, c_int};

    #[link(name = "log")]
    #[allow(unsafe_code)]
    unsafe extern "C" {
        fn __android_log_write(priority: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    }
    const INFO: c_int = 4;

    let text = CString::new(text.replace('\0', " ")).unwrap_or_default();
    // SAFETY: both texts end with a zero and live until the call is over, and the system copies them.
    #[allow(unsafe_code)]
    unsafe {
        __android_log_write(INFO, TAG.as_ptr(), text.as_ptr());
    }
}

/// Writes one line. On a computer it goes to where the tests write.
#[cfg(not(target_os = "android"))]
pub(crate) fn line(text: &str) {
    eprintln!("alfonso-core: {text}");
}

/// From now on, a panic is written down by its place in the code.
///
/// Rust would write its text, too. That can quote a person: cutting a text at a wrong place is a panic that says which text
/// it was. So only a text that stands in our code as it is gets into the log.
pub(crate) fn listen_for_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        panic::set_hook(Box::new(|panic| {
            let mut text = String::from("panic");
            if let Some(name) = std::thread::current().name() {
                let _ = write!(text, " in {name}");
            }
            if let Some(place) = panic.location() {
                let _ = write!(text, " at {}:{}", place.file(), place.line());
            }
            if let Some(fixed) = panic.payload().downcast_ref::<&'static str>() {
                let _ = write!(text, ": {fixed}");
            }
            line(&text);
            let words = Line::new("a part of the app has failed");
            says(match panic.location() {
                Some(place) => words.and("at").place(place.file(), place.line()),
                None => words,
            });
        }));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zone_of_the_phone_is_a_whole_number_of_minutes_within_a_day() {
        for real in [0, 1_798_190_042_000, 1_782_000_000_000, i64::MIN, i64::MAX] {
            assert!(zone(real).abs() <= 24 * 60, "{real}");
        }
    }
}
