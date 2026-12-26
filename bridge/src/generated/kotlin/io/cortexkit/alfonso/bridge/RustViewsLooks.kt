// Made by rust/phone-mirror from rust/phone-views/src/looks.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Where the chat of a Fonso is, by the last word of the computers. */
sealed interface ChatOf {
    /** Here. The Fonso needn't be at work, or even awake. */
    data class At(
        /** The computer. */
        val computer: ComputerKey,
        /** The program that runs it, as the computer calls it. */
        val harness: String,
        /** The session, as the computer names it. */
        val session: String,
    ) : ChatOf

    /** The Fonso is on its way to another computer or another program. */
    data object Moving : ChatOf

    /** The Fonso lives on a computer that this phone isn't paired with. */
    data object OutOfReach : ChatOf

    /** It rests in an archive. */
    data object Archived : ChatOf

    /**
     * Nobody can say it: no computer has told it since the start, the computers contradict each other, or the Fonso has
     * no session at the moment.
     */
    data object Unknown : ChatOf
}
