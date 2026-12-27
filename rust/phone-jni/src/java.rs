//! The functions that Java finds by their names, and nothing else. Kotlin's side is `NativeLibrary.kt`.
//!
//! The names and the types have to be the same on both sides, and no compiler checks that. The tests of `bridge/` call each
//! of them in an ordinary Java program.

// The export of a name is unsafe, because a second function with the same name would be a mistake that only the linker
// could see. `Java_…` with the full name of a class of ours is taken by nobody else.
#![allow(unsafe_code)]

use std::any::Any;

use jni::errors::{Error, ErrorPolicy, Result};
use jni::objects::{JByteArray, JObject, JString};
use jni::sys::{jbyte, jint, jlong};
use jni::{Env, EnvUnowned};
use phone_core::Zeroizing;

use crate::bridge::BRIDGE;
use crate::record;

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_open")]
extern "system" fn open<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    config: JByteArray<'a>,
) -> jlong {
    record::listen_for_panics();
    let open = |env: &mut Env<'a>| -> Result<_> { Ok(BRIDGE.open(&bytes(env, &config)?)) };
    env.with_env(open).resolve::<ExceptionWithoutWords>()
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_close")]
extern "system" fn close<'a>(mut env: EnvUnowned<'a>, _: JObject<'a>, handle: jlong) {
    env.with_env(|_| -> Result<_> {
        BRIDGE.close(handle);
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_command")]
extern "system" fn command<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    handle: jlong,
    id: jlong,
    command: JByteArray<'a>,
) {
    env.with_env(|env| -> Result<_> {
        BRIDGE.command(handle, id, &bytes(env, &command)?);
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_nextBatch")]
extern "system" fn next_batch<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    handle: jlong,
    again: JByteArray<'a>,
) -> JByteArray<'a> {
    env.with_env(|env| -> Result<_> {
        let again = bytes(env, &again)?;
        env.byte_array_from_slice(&BRIDGE.next_batch(handle, &again))
    })
    .resolve::<ExceptionWithoutWords>()
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_signal")]
extern "system" fn signal<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    handle: jlong,
    signal: JByteArray<'a>,
) {
    env.with_env(|env| -> Result<_> {
        BRIDGE.signal(handle, &bytes(env, &signal)?);
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// Empty when the file isn't to be had.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_pageFile")]
extern "system" fn page_file<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    handle: jlong,
    page: jlong,
    file: jlong,
) -> JByteArray<'a> {
    env.with_env(|env| -> Result<_> {
        match BRIDGE.page_file(handle, page, file) {
            Some(stored) => env.byte_array_from_slice(&stored),
            None => env.byte_array_from_slice(&[]),
        }
    })
    .resolve::<ExceptionWithoutWords>()
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_video")]
extern "system" fn video<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    handle: jlong,
    page: jlong,
) -> jlong {
    env.with_env(|_| -> Result<_> { Ok(BRIDGE.video(handle, page)) })
        .resolve::<ExceptionWithoutWords>()
}

// ---- An alert, for which no core has to run ----

/// `null` when there's none.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_alertKey")]
extern "system" fn alert_key<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    folder: JString<'a>,
    app_version: JString<'a>,
) -> JByteArray<'a> {
    env.with_env(|env| -> Result<_> {
        let (folder, app_version) = (folder.try_to_string(env)?, app_version.try_to_string(env)?);
        match BRIDGE.alert_key(folder.as_ref(), &app_version) {
            Some(key) => env.byte_array_from_slice(&key),
            None => Ok(JByteArray::null()),
        }
    })
    .resolve::<ExceptionWithoutWords>()
}

/// `key` can be `null`.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_alert")]
extern "system" fn alert<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    folder: JString<'a>,
    app_version: JString<'a>,
    message: JByteArray<'a>,
    key: JByteArray<'a>,
    now: jlong,
) -> JByteArray<'a> {
    env.with_env(|env| -> Result<_> {
        let (folder, app_version) = (folder.try_to_string(env)?, app_version.try_to_string(env)?);
        let message = bytes(env, &message)?;
        let key = if key.is_null() {
            None
        } else {
            Some(bytes(env, &key)?)
        };
        let says = BRIDGE.alert(folder.as_ref(), &app_version, &message, key, now);
        env.byte_array_from_slice(&says)
    })
    .resolve::<ExceptionWithoutWords>()
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_alertDone")]
extern "system" fn alert_done<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    folder: JString<'a>,
    app_version: JString<'a>,
    receipt: jlong,
) {
    env.with_env(|env| -> Result<_> {
        let (folder, app_version) = (folder.try_to_string(env)?, app_version.try_to_string(env)?);
        BRIDGE.alert_done(folder.as_ref(), &app_version, receipt);
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// `null` for a ticket that nobody knows. It comes from an intent, so it can be anything.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_tap")]
extern "system" fn tap<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    folder: JString<'a>,
    app_version: JString<'a>,
    ticket: JByteArray<'a>,
) -> JByteArray<'a> {
    env.with_env(|env| -> Result<_> {
        let (folder, app_version) = (folder.try_to_string(env)?, app_version.try_to_string(env)?);
        let ticket = bytes(env, &ticket)?;
        let ticket = std::str::from_utf8(&ticket).unwrap_or_default();
        match BRIDGE.tap(folder.as_ref(), &app_version, ticket) {
            Some(target) => env.byte_array_from_slice(&target),
            None => Ok(JByteArray::null()),
        }
    })
    .resolve::<ExceptionWithoutWords>()
}

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_wasOpened")]
extern "system" fn was_opened<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    folder: JString<'a>,
    app_version: JString<'a>,
    ticket: JByteArray<'a>,
) {
    env.with_env(|env| -> Result<_> {
        let (folder, app_version) = (folder.try_to_string(env)?, app_version.try_to_string(env)?);
        let ticket = bytes(env, &ticket)?;
        let ticket = std::str::from_utf8(&ticket).unwrap_or_default();
        BRIDGE.was_opened(folder.as_ref(), &app_version, ticket);
        Ok(())
    })
    .resolve::<ExceptionWithoutWords>()
}

/// The most bytes of a video that go across at once. The player asks for no more.
const AT_ONCE: usize = 64 * 1024;

#[unsafe(export_name = "Java_io_cortexkit_alfonso_bridge_NativeLibrary_fillVideo")]
extern "system" fn fill_video<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    video: jlong,
    into: JByteArray<'a>,
    at: jlong,
    patience: jlong,
) -> jint {
    env.with_env(|env| -> Result<_> {
        let mut bytes = vec![0; into.len(env)?.min(AT_ONCE)];
        let filled = BRIDGE.fill(video, &mut bytes, at, patience);
        if let Ok(count @ 1..) = usize::try_from(filled) {
            let signed: Vec<jbyte> = bytes[..count]
                .iter()
                .map(|byte| byte.cast_signed())
                .collect();
            into.set_region(env, 0, &signed)?;
        }
        Ok(filled)
    })
    .resolve::<ExceptionWithoutWords>()
}

/// A copy of what Java has sent, wiped when it's dropped: it can be a key, or what the person has written.
pub(crate) fn bytes(env: &mut Env<'_>, array: &JByteArray<'_>) -> Result<Zeroizing<Vec<u8>>> {
    env.convert_byte_array(array).map(Zeroizing::new)
}

/// What Java gets when something in here goes wrong: an exception without the text of the panic, because that can quote what
/// the person has written, and an exception that nobody catches ends in the log of the phone.
#[derive(Debug)]
pub(crate) struct ExceptionWithoutWords;

impl<T: Default> ErrorPolicy<T, Error> for ExceptionWithoutWords {
    type Captures<'unowned: 'native, 'native> = ();

    fn on_error<'unowned: 'native, 'native>(
        env: &mut Env<'unowned>,
        (): &mut Self::Captures<'unowned, 'native>,
        _: Error,
    ) -> Result<T> {
        // Java may have thrown one of its own already, for example because it has no memory left.
        if !env.exception_check() {
            let _ = env.throw("Java has refused something to the core");
        }
        Ok(T::default())
    }

    fn on_panic<'unowned: 'native, 'native>(
        env: &mut Env<'unowned>,
        (): &mut Self::Captures<'unowned, 'native>,
        _: Box<dyn Any + Send + 'static>,
    ) -> Result<T> {
        let _ = env.throw("a panic in the bridge of the core, see the log for its place");
        Ok(T::default())
    }
}
