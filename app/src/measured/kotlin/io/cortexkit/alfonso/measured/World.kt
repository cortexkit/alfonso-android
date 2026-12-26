package io.cortexkit.alfonso.measured

/**
 * The invented computers behind the app. They live in the native library, which the core has loaded long before anybody orders something here.
 * Its side is `rust/phone-jni/src/measured.rs`.
 */
internal object World {
    /**
     * Plays a reply into the open chat, `quick`, `tools`, `long` or `correction`, or ends the one that is played: `stop`.
     *
     * @return false when that can't be done now: no chat is open, or another reply is being written.
     */
    external fun play(name: String): Boolean
}
