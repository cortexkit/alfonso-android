// Made by rust/phone-mirror from rust/phone-chat/src/step/first.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

import io.cortexkit.alfonso.bridge.shells.Text

/** What the call was asked to do. */
sealed interface First {
    /** Nothing is known of it, or it has no arguments. */
    data object Nothing : First

    /** A command. */
    data class Command(
        /** The command itself. */
        val command: Text,
        /** The folder in which it runs. */
        val folder: String?,
        /** What the Fonso says that it's for. */
        val about: Text?,
    ) : First

    /** Files were changed. */
    data class Change(val change: FileChange) : First

    /** A file was read. */
    data class Read(
        /** The file. */
        val path: String,
        /** From which line to which one, if not all of it. Without an end, up to the file's end. */
        val lines: Pair<Long, Long?>?,
    ) : First

    /** The arguments of a tool that the app knows, in the order in which a person looks for them. */
    data class Fields(val list: List<Field>) : First

    /** The arguments as they were written, because the app doesn't know the tool or can't read them. */
    data class Arguments(val text: Text) : First
}

/**
 * What was changed. The lines themselves are a text like any other, in which each says what it is
 * ([What][io.cortexkit.alfonso.bridge.shells.What]).
 */
data class FileChange(
    /** The file, if there's only one. */
    val path: String?,
    /** How many files. */
    val files: Long,
    /** How many places in them. */
    val changes: Long,
    /** So many lines are new. */
    val added: Long,
    /** So many lines went. */
    val removed: Long,
    /** The lines, with a [What.Head][io.cortexkit.alfonso.bridge.shells.What.Head] before each place. */
    val lines: Text,
)

/** An argument of a call. */
data class Field(
    /** What it's called, in words that a person understands. */
    val name: String,
    /** Its value. */
    val value: Text,
)
