// Made by rust/phone-mirror from rust/phone-changes/src/stop.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

/** Stops one reply. */
data class Stop(
    /** What runs the chat, as the computer calls it. */
    val harness: String,
    /** The chat. */
    val session: String,
    /** The reply. A late stop can't end the next one, because it names this one. */
    val run: String,
)
