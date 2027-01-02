// Made by rust/phone-mirror from rust/phone-computers/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.computers

import io.cortexkit.alfonso.bridge.ComputerKey

/** One of the four pages. */
sealed interface At {
    /** The list of the computers. */
    data object List : At

    /** The page of one computer. */
    data class Computer(val computer: ComputerKey) : At

    /** The page with the parts of one computer. */
    data class Parts(val computer: ComputerKey) : At

    /** The page with the updates. */
    data object Updates : At
}

/** What the person does where several computers are updated. */
sealed interface OnUpdate {
    /** They have pressed the button that opens the sheet. */
    data object Opens : OnUpdate

    /** They want this computer among those that are updated, or not any more. */
    data class Ticks(
        /** Which [sheet][UpdateSheet.id] they saw. */
        val sheet: Long,
        /** The computer. */
        val computer: ComputerKey,
        /** What they want. */
        val isTicked: Boolean,
    ) : OnUpdate

    /** They have pressed the button of the sheet. */
    data class Presses(
        /** Which sheet they saw. */
        val sheet: Long,
        /**
         * [What stood in it][UpdateSheet.stamp] when the finger came down. **With any other number than the newest one
         * nothing is signed.**
         */
        val stamp: Long,
    ) : OnUpdate

    /** They have closed the sheet. */
    data class Cancels(val number: Long) : OnUpdate

    /** "Update Birch all the same", with both computers that stood in the question and its number. */
    data class GoesOn(
        /** The one in the way. */
        val about: ComputerKey,
        /** The one that begins then. */
        val then: ComputerKey,
        /**
         * [Which question][UpdatesAll.AsksToGoOn.stamp] they saw. **An older one changes nothing:** a computer that was
         * away then can be back and broken by now, and nobody has asked about that.
         */
        val stamp: Long,
    ) : OnUpdate
}
