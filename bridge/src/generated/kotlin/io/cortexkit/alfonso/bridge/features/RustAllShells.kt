// Made by rust/phone-mirror from rust/phone-all/src/shells.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.shells.Choice
import io.cortexkit.alfonso.bridge.shells.Commands
import io.cortexkit.alfonso.bridge.shells.ShellPage
import io.cortexkit.alfonso.bridge.shells.StepLines

/** Whose commands. */
data class OpenShells(
    /** The Fonso. */
    val fonso: FonsoId,
)

/** What the person does on the page. */
sealed interface OnShells {
    /** The tab with the commands is in front, or another tab of the same page is. It's in front when the page opens. */
    data class InFront(val on: Boolean) : OnShells

    /** They choose whose commands they see, for every Fonso and for good. */
    data class Choose(val choice: Choice) : OnShells

    /** A tap on the row of this command opens its page over the list. */
    data class Open(val command: String) : OnShells

    /** They leave that page. */
    data object Close : OnShells

    /** They have held "Stop" on it. */
    data object Stop : OnShells

    /** They look at this part of what the command prints. */
    data class LookAt(val part: Part) : OnShells

    /** "Copy". */
    data object Copy : OnShells

    /** "Share". */
    data object Share : OnShells
}

/** A part of what a command prints. The page has up to 200 lines of it, and at most 64 KB. */
sealed interface Part {
    /** The newest lines, and those that follow. So it is when the page of a command opens. */
    data object End : Part

    /** The lines from this one on. */
    data class From(val number: Long) : Part

    /** The lines right before this one. */
    data class Before(val number: Long) : Part
}

/** The page. */
data class ShellsPage(
    /** The computer that the Fonso is on. `null` while nobody knows it. */
    val computer: ComputerName?,
    /** The list. `null` until something is known. */
    val list: Commands?,
    /** The open command. */
    val shell: ShellPage?,
    /**
     * The lines of its output that the person looks at. They belong to the text whose number the open command names.
     */
    val lines: Lines?,
    /** What "Copy" or "Share" has brought last. */
    val taken: Taken?,
)

/** A part of an output. */
data class Lines(
    /** Which part was asked for. */
    val part: Part,
    /** The lines. */
    val lines: StepLines,
)

/** Something for the clipboard or for another app. */
data class Taken(
    /** Rises with each tap, so that the screen takes each once. */
    val nth: Long,
    /** What. */
    val what: Whole,
)

/** All of an output that the phone has. */
sealed interface Whole {
    /** For the clipboard. */
    data class Copied(val copied: io.cortexkit.alfonso.bridge.shells.Copied) : Whole

    /** For a file that goes to another app. */
    data class Shared(val text: String) : Whole
}
