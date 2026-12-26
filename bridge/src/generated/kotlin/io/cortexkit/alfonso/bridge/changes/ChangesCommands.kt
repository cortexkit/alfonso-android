// Made by rust/phone-mirror from rust/phone-changes/src/commands.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

import io.cortexkit.alfonso.bridge.Json

/**
 * Runs a command that the person has seen a preview of.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class RunCommand(
    /** The part of the computer that has the command. */
    val module: String,
    /** The command. */
    val command: String,
    /** What it's about, as the computer has named it, for example a chat. */
    val subject: Json,
    /** What the person has filled in: a JSON object. */
    val args: Json,
    /** The version of the preview that the person saw. */
    val preview: String,
) {
    override fun toString() = "RunCommand(..)"
}

/** Lets notices through again that were muted. */
data class Unmute(
    /** The number that the computer has given the mute. */
    val mute: Long,
)
