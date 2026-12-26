// Made by rust/phone-mirror from alfonso-rules/crates/phone-approval/src/lasting.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.approval

import io.cortexkit.alfonso.bridge.signed.Lasts
import io.cortexkit.alfonso.bridge.signed.OnlyNo
import io.cortexkit.alfonso.bridge.signed.Permission
import io.cortexkit.alfonso.bridge.signed.PermissionLine

/** What a yes with one option signs, all with one signature. */
data class Signs(
    /**
     * What stands behind the option itself. **Its words are what stands on the option:** the sentences of
     * [ForGood.lines], and small below them the names of
     * [Permission.computers][io.cortexkit.alfonso.bridge.signed.Permission.computers], never "all". `null` if only the
     * ticks have something, and then the option keeps its label.
     */
    val choice: ForGood?,
    /**
     * The rows that have to be read to their end before this yes counts. `null` if there's nothing to read but the
     * words on the option itself.
     */
    val rows: Rows?,
)

/**
 * One permission that a yes gives for good, as the page shows it. All of it was read from the bytes that are signed.
 */
data class ForGood(
    /** The section whose ticks it's for. `null` if it stands behind the option itself. */
    val section: String?,
    /**
     * One sentence for each row, in the order of [Permission.rows][io.cortexkit.alfonso.bridge.signed.Permission.rows].
     * They name neither the computers nor how long it lasts.
     */
    val lines: List<PermissionLine>,
    /** The same as facts, with its computers. */
    val permission: Permission,
    /** How long it lasts. */
    val lasts: Lasts,
)

/**
 * The rows that a yes signs. **As long as their last one wasn't on the screen, the yes can't be tapped,** and a no
 * always can.
 */
data class Rows(
    /** Their number. When the words are others, it's another one, and nobody has read that yet. */
    val id: RowsId,
    /**
     * They are too many for the page. So the button opens a sheet with all of them, those of the option included, and
     * the yes stands at its end. Otherwise they stand on the page, below the ticks: those of [TicksAllow.These].
     */
    val onASheet: Boolean,
    /**
     * Their last one has been on the screen. Whoever draws them says it with `Event::RowsWereRead`, also when all of
     * them were in sight at once.
     */
    val wasRead: Boolean,
)

/** Names the words of some [Rows]. */
@JvmInline
value class RowsId(val number: Long)

/** Why an option stands there pale. **It's never answered in another way,** also not for this computer alone. */
sealed interface Pale {
    /**
     * What it would sign can't be read, or isn't what it should be. The screen says "This version can't read it." and
     * means this version of the app. The [Offer.label] is then the card's own word, and this option can never be
     * tapped.
     */
    data class CannotBeSigned(val why: OnlyNo) : Pale

    /**
     * "Update CortexKit on studio to approve this here." It would sign several things, and the computer of the card
     * takes no signature for more than one.
     */
    data object ComputerTooOld : Pale

    /** Whether that computer takes one, only a reading of the card says, and it's under way. */
    data object NotReadYet : Pale

    /**
     * This phone can't sign for the card's computer, or not yet. **It's only about that one:** another computer of the
     * permission that doesn't know the device's key says so by itself, on the Permissions page.
     */
    data class NotHere(val why: io.cortexkit.alfonso.bridge.approval.NotHere) : Pale
}

/** What the ticks allow for good. */
sealed interface TicksAllow {
    /** The computer is asked, or will be in a moment. No yes can be tapped until its answer is there. */
    data object Reading : TicksAllow

    /** These permissions, each with its section, its rows and its computers. Never empty. */
    data class These(val permissions: List<ForGood>) : TicksAllow

    /** "Couldn't read what this allows. Try again." The latter is `Event::LookAgain`, and another tick does it, too. */
    data object NotRead : TicksAllow

    /** The computer has said something that this device can't sign. No yes can be tapped with these ticks. */
    data class CannotBeSigned(val why: OnlyNo) : TicksAllow
}
