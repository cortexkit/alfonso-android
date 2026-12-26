// Made by rust/phone-mirror from rust/phone-views/src/input.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** Whether a computer can be talked to. The caller decides it; here it's only shown. */
sealed interface Reach {
    /** It answers. */
    data object Answering : Reach

    /**
     * Nobody can say yet whether it will answer: the first seconds after a start or a long absence. It can also last
     * for minutes, when the computer is there and none of its services has said anything yet.
     */
    data class Connecting(
        /** When it has answered last, in Unix milliseconds. `null` if it never has. */
        val lastAnswer: Long?,
    ) : Reach

    /** It doesn't answer. What it said last stays on the page. */
    data class Silent(
        /** When it has answered last, in Unix milliseconds. `null` if it never has. */
        val lastAnswer: Long?,
        /** A more specific explanation, shown on the computer's own page. */
        val reason: SilentReason,
    ) : Reach

    /**
     * One of its services, or the whole computer, is being updated and will be back within two minutes. The computer is
     * there, so what it said last still counts, but nobody can say what its Fonsos do right now.
     */
    data object Updating : Reach

    /** It doesn't accept this phone any more, and waiting won't change that. What it said last stays on the page. */
    data class Refused(
        /** When it has answered last, in Unix milliseconds. `null` if it never has. */
        val lastAnswer: Long?,
    ) : Reach

    /** The phone no longer has a pairing for this computer in this account. */
    data class NotPaired(
        /** When it has answered last, in Unix milliseconds. `null` if it never has. */
        val lastAnswer: Long?,
    ) : Reach

    /**
     * It and this app can't talk to each other until one of the two is updated, and then it answers by itself again.
     * What it said last stays on the page. "Update the app to use this computer", or "Update CortexKit on studio".
     */
    data class TooOld(
        /** Which one needs the update. */
        val older: Older,
        /** When it has answered last, in Unix milliseconds. `null` if it never has. */
        val lastAnswer: Long?,
    ) : Reach
}

/** What the phone can say about a computer that isn't answering. */
enum class SilentReason {
    /** No more specific explanation is known. */
    NoAnswer,

    /** The phone couldn't set up a session, for example because the pairing store couldn't be read. */
    Failed,

    /** The computer's address has been closing the connection without a reply. */
    MayBeUnpaired,

    /** The account connection was down, so the phone couldn't ask for a route. */
    AccountUnreachable,
}

/** Which of two sides that can't talk to each other is the older one, and so the one that needs an update. */
enum class Older {
    /** This app. */
    ThisApp,

    /** The other side: a computer, or the account's service. */
    TheOther,
}

/** What the person does with the dock. */
sealed interface DockCommand {
    /** `true` when a finger is put on it, `false` when it leaves. */
    data class Touched(val on: Boolean) : DockCommand

    /**
     * This Fonso has just come into the middle, and the thumb may go on. To be said for each one, however fast they go
     * by.
     *
     * Its page is there at once, as the phone has it. Nothing is asked for and nothing is written. When it has stood in
     * the middle for 300 ms, it's the chosen one, and its board is brought up to date.
     */
    data class Passes(val fonso: FonsoId) : DockCommand

    /**
     * The person has picked a Fonso, for example by a tap on an alert. It's the chosen one at once. The dock shows it
     * also when its filter would hide it, for as long as it's the chosen one.
     */
    data class Chosen(val fonso: FonsoId) : DockCommand

    /** The person chooses something in the filter of the dock, or takes it out again. */
    data class Filter(
        /** What. */
        val value: FilterValue,
        /** Whether it's chosen from now on. */
        val isChosen: Boolean,
    ) : DockCommand

    /** Nothing is chosen in the filter any more. */
    data object ClearFilter : DockCommand
}

/** Which end of the time the bell begins with. Whatever stops a Fonso comes first in both. */
enum class BellOrder {
    /** What has waited longest comes first. */
    OldestFirst,

    /** What came last comes first. */
    NewestFirst,
}
