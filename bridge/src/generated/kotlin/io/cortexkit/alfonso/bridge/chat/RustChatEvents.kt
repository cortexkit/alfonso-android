// Made by rust/phone-mirror from rust/phone-chat/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.chat

/** Where a page should open, or where an open one should go. */
sealed interface Aim {
    /** Where the person left it, or at the newest message. The rule is in [Place]. */
    data object Usual : Aim

    /** At one place, because the person has tapped an alert about it, or a link. */
    data class At(
        /** The place. */
        val goal: Goal,
        /**
         * When the alert was sent, in milliseconds since 1970, if there was one. An alert can be faster than its
         * message. So as long as the chat has nothing that is newer than the alert, a message that isn't there is still
         * on its way.
         */
        val sent: Long?,
    ) : Aim

    /** At the end, because the person has just sent something. */
    data object End : Aim
}

/** What a page can go to. */
sealed interface Goal {
    /** A message, by its stored name. */
    data class Message(
        /** Its name. */
        val message: String,
    ) : Goal

    /**
     * What a call has made: the call itself, or what the Fonso has sent the person with it. By its key, which is all
     * that an alert about a message knows.
     */
    data class Call(
        /** The key. */
        val key: String,
    ) : Goal
}

/**
 * A place on a page.
 *
 * A chat opens, in this order: at the message of an alert that was tapped, or at the end after the person has sent
 * something; where the person left it, if that was less than an hour ago, in this run of the app, and not at the end,
 * and if the row is still there; else at the end.
 */
sealed interface Place {
    /** The newest message. */
    data object End : Place

    /** This row. */
    data class Row(
        /** The row. */
        val key: String,
        /** How far its top is from the top of the screen, in the unit in which `Event::Sees` has said it. */
        val offset: Long,
    ) : Place
}

/** Where a page opens. */
data class Opens(
    /** The place. */
    val at: Place,
    /** Something new has come below it since the person left. The page doesn't go there by itself. */
    val hasNewsBelow: Boolean,
)

/** What the person sees of a page. */
data class Window(
    /** The first visible row. */
    val first: String,
    /** How far its top is from the top of the screen, in whatever unit the screen likes. It's only handed back. */
    val offset: Long,
    /** The last visible row. */
    val last: String,
    /** The page stands at its end and follows it. */
    val isAtEnd: Boolean,
    /** The person has moved the page, so nothing may do it any more. */
    val byHand: Boolean,
)
