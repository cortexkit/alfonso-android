// Made by rust/phone-mirror from rust/phone-chat/src/why.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/**
 * Why a chat can't be read.
 *
 * The cases are those in which the shared rules have a sentence of their own (`alfonso_chat::list::words`), so all apps
 * tell the same things apart.
 */
sealed interface Why {
    /** Its owner lets no app read it. */
    data object Private : Why

    /** The Fonso is in the archive. */
    data object Archived : Why

    /** The Fonso lives on another computer now, and the phone's lists don't know it yet. */
    data object LivesElsewhere : Why

    /** The computer's CortexKit doesn't know how to serve a chat this way. It has to be updated. */
    data object TooOld : Why

    /** The chat is still locked after a restart. That ends by itself. */
    data object Unlocking : Why

    /** The chat isn't kept any more. */
    data object NoLongerKept : Why

    /** The computer doesn't let this app read it. */
    data object NotAllowed : Why

    /**
     * The program that runs the chat is off, or it isn't ready yet. Chat Views itself is fine, and the chat goes on by
     * itself when the program is back. It has the program's name for a person, such as "Model Runner".
     */
    data class ProgramIsOff(val name: String) : Why

    /** Chat Views is busy. */
    data object Busy : Why

    /** Chat Views is starting, or doesn't run. */
    data object NotRunning : Why

    /** Chat Views can't be reached, or it says nothing. */
    data object Unreachable : Why

    /** Anything else. The code is in the record. */
    data object Failed : Why
}
