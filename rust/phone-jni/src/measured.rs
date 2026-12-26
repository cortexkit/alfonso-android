//! What an app that is built for measuring orders of its invented computers. Kotlin's side is `World.kt` in `app/src/measured`.

#![allow(unsafe_code)]

use jni::EnvUnowned;
use jni::errors::Result;
use jni::objects::{JObject, JString};
use jni::sys::jboolean;

use crate::bridge::BRIDGE;
use crate::java::ExceptionWithoutWords;

/// Plays a reply into the open chat, or ends the one that is played: `quick`, `tools`, `long`, `correction` or `stop`. False when it can't
/// be done now.
#[unsafe(export_name = "Java_io_cortexkit_alfonso_measured_World_play")]
extern "system" fn play<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    name: JString<'a>,
) -> jboolean {
    env.with_env(|env| -> Result<_> {
        Ok(BRIDGE.world_plays(&name.try_to_string(env)?) as jboolean)
    })
    .resolve::<ExceptionWithoutWords>()
}
