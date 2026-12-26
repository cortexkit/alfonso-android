//! Draws a diagram for Java. Kotlin's side is `NativeDiagrams.kt` in `diagram/`, and no compiler compares the two: the names
//! and the types have to be the same. The tests of `diagram/` call this in an ordinary Java program.
//!
//! Kotlin calls Rust with a source and an object that knows how wide words are. Rust asks this object on the same thread, as
//! often as it needs to, and gives back the drawing as bytes. Whatever goes wrong on either side, Kotlin gets `null` and never
//! an exception: the diagram can't be drawn, and the reply shows its source.

use std::any::Any;
use std::sync::Once;
use std::time::{Duration, Instant};

use alfonso_diagram::{Break, Face, Widths, Words, draw};
use jni::errors::{Error, ErrorPolicy, Result};
use jni::objects::{Global, JByteArray, JFloatArray, JObject, JValue};
use jni::sys::{jboolean, jfloat, jlong};
use jni::{Env, EnvUnowned, JavaVM, jni_sig, jni_str};

// The export of a name is unsafe, because a second function with the same name would be a mistake that only the linker
// could see. `Java_…` with the full name of a class of ours is taken by nobody else.
#[allow(unsafe_code)]
#[unsafe(export_name = "Java_io_cortexkit_alfonso_diagram_NativeDiagrams_draw")]
extern "system" fn draw_for_java<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    source: JByteArray<'a>,
    width: jfloat,
    is_dark: jboolean,
    longest: jlong,
    words: JObject<'a>,
) -> JByteArray<'a> {
    say_nothing_about_panics();
    env.with_env(|env| -> Result<_> {
        let Ok(source) = String::from_utf8(env.convert_byte_array(&source)?) else {
            return Ok(JByteArray::default());
        };
        let longest = Duration::from_millis(u64::try_from(longest).unwrap_or(0));
        let words = Kotlin {
            until: Instant::now() + longest.min(LONGEST),
            java: env.get_java_vm()?,
            words: env.new_global_ref(&words)?,
        };
        match draw(&source, width, is_dark, words) {
            Some(drawing) => env.byte_array_from_slice(&drawing.to_bytes()),
            None => Ok(JByteArray::default()),
        }
    })
    .resolve::<NothingInstead>()
}

/// More than this isn't asked for, and a sum of times could be too large for the clock.
const LONGEST: Duration = Duration::from_secs(3_600);

/// The object that Kotlin has given for one diagram.
struct Kotlin {
    until: Instant,
    java: JavaVM,
    words: Global<JObject<'static>>,
}

impl Words for Kotlin {
    fn measure(&self, text: &str, face: Face) -> Option<Widths> {
        // Java has called us on this thread, so it needn't be attached. The frame takes back the few objects of each question.
        // Without it a large diagram would have thousands of them at its end, and Android ends the app before that.
        let answer = self.java.with_local_frame(8, |env| -> Result<_> {
            let answer = self.ask(env, text, face);
            if answer.is_err() {
                // An exception of Kotlin would come up at the next call of Java, whatever that is.
                env.exception_clear();
            }
            answer
        });
        widths(text, &answer.ok()??)
    }

    fn go_on(&self) -> bool {
        Instant::now() < self.until
    }
}

impl Kotlin {
    fn ask(&self, env: &mut Env<'_>, text: &str, face: Face) -> Result<Option<Vec<jfloat>>> {
        let text = env.new_string(text)?;
        let arguments = [
            JValue::Object(&text),
            JValue::Float(face.size),
            JValue::Int(face.weight.into()),
            JValue::Bool(face.is_slanted),
            JValue::Bool(face.is_code),
        ];
        let name = jni_str!("measure");
        let kinds = jni_sig!("(Ljava/lang/String;FIZZ)[F");
        let answer = env.call_method(&self.words, name, kinds, &arguments)?.l()?;
        if answer.is_null() {
            return Ok(None);
        }
        let answer = env.cast_local::<JFloatArray>(answer)?;
        let mut numbers = vec![0.0; answer.len(env)?];
        answer.get_region(env, 0, &mut numbers)?;
        Ok(Some(numbers))
    }
}

/// Reads an answer: how far the letters go up and down, and then three numbers for each place where the text may break. Java
/// counts such a place in units of UTF-16, and here it's a byte.
fn widths(text: &str, answer: &[f32]) -> Option<Widths> {
    let [ascent, descent, places @ ..] = answer else {
        return None;
    };
    let (places, []) = places.as_chunks::<3>() else {
        return None;
    };
    let mut signs = text.chars();
    let mut units = 0;
    let mut breaks = Vec::with_capacity(places.len());
    for [at, width, seen] in places {
        while (units as f32) < *at {
            units += signs.next()?.len_utf16();
        }
        breaks.push(Break {
            at: text.len() - signs.as_str().len(),
            width: *width,
            seen: *seen,
        });
    }
    Some(Widths {
        ascent: *ascent,
        descent: *descent,
        breaks,
    })
}

/// Rust writes the text of each panic, and that can quote what a Fonso has written. A diagram that ends as a panic is one that
/// can't be drawn, and that isn't worth a line in the log of the phone.
fn say_nothing_about_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::panic::set_hook(Box::new(|_| {})));
}

/// `null` in place of an exception.
#[derive(Debug)]
struct NothingInstead;

impl<T: Default> ErrorPolicy<T, Error> for NothingInstead {
    type Captures<'unowned: 'native, 'native> = ();

    fn on_error<'unowned: 'native, 'native>(
        env: &mut Env<'unowned>,
        (): &mut Self::Captures<'unowned, 'native>,
        _: Error,
    ) -> Result<T> {
        env.exception_clear();
        Ok(T::default())
    }

    fn on_panic<'unowned: 'native, 'native>(
        env: &mut Env<'unowned>,
        (): &mut Self::Captures<'unowned, 'native>,
        _: Box<dyn Any + Send + 'static>,
    ) -> Result<T> {
        env.exception_clear();
        Ok(T::default())
    }
}
