// Made by rust/phone-mirror from rust/phone-shells/src/list.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.shells

import io.cortexkit.alfonso.bridge.ComputerId

/** The commands of a Fonso, as they are now. Of two that are equal, both look the same. */
data class Commands(
    /** The Fonso. */
    val fonso: String,
    /** The computer that its rows are of. None while nobody knows where the Fonso is. */
    val computer: ComputerId?,
    /** Whose commands it has. */
    val choice: Choice,
    /** How it stands. */
    val state: ListState,
    /** The computer doesn't answer. */
    val isSilent: Boolean,
    /** How many aren't over: the number at the tab. None until the list was read once. */
    val runs: Long?,
    /** What isn't over, then what is, each the newest first. */
    val rows: List<ShellRow>,
    /** The computer has more than the phone reads, and these are so many: "Showing the newest 500." */
    val cut: Long?,
)

/** How the list stands. */
enum class ListState {
    /** It's being read for the first time. There are no rows, because they come only when all are here. */
    Reading,

    /** It's as the computer has it. Without rows, there is nothing. */
    Current,

    /** These are the rows that were read last, and nobody has tried in vain to read newer ones. */
    Older,

    /**
     * The last reading has failed, and it's tried again by itself. The rows are those that were read last. When
     * [Commands.runs] is None, there never were any.
     */
    Failed,

    /** The computer tells phones nothing about commands, so there is no such tab. */
    NotOffered,
}
