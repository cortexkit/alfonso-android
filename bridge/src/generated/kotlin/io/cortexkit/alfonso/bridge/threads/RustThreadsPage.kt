// Made by rust/phone-mirror from rust/phone-threads/src/page.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.threads

import io.cortexkit.alfonso.bridge.words.Written

/** What the screen does while showing the conversation. */
sealed interface OnThread {
    /** The screen is close to the top. */
    data object Older : OnThread

    /** The screen is close to the bottom of the loaded messages. */
    data object Newer : OnThread

    /** Whether the last loaded message is in view. Only when there is no newer cursor is this the end. */
    data class AtEnd(val on: Boolean) : OnThread

    /** The person taps to read earlier messages after an automatic read failed. */
    data object RetryOlder : OnThread

    /** Read again after a failure. */
    data object Retry : OnThread
}

/** The result of reading the conversation, apart from an older-page failure. */
enum class Phase {
    /** No answer yet. */
    Loading,

    /** The computer answered, possibly with no messages. */
    Read,

    /**
     * No usable answer to what the person has opened or scrolled to. Messages that were read before can still be shown.
     * A look at the newest ones that fails isn't one of these, because it's repeated by itself.
     */
    Failed,

    /** This computer does not allow this phone to read the conversation. */
    Refused,
}

/** What the phone has asked for now. */
enum class Reading {
    /** The initial page, at the tapped message or at the end. */
    Opening,

    /** At the top. */
    Older,

    /** At the bottom of an older window. */
    Newer,

    /** Rechecking the latest messages. */
    Refresh,
}

/** Each message stands on its author's side. */
enum class Side {
    /** The Fonso whose chat opened the conversation, on the right. */
    Chat,

    /** The other Fonso, on the left. */
    Other,
}

/** The urgency that a message shows. */
enum class Urgency {
    /** High urgency. */
    High,

    /** Low priority. */
    Low,
}

/** A finished message, with its stable list key and Markdown blocks. */
data class Message(
    /** Its peer message id, not its chat row's id. */
    val id: String,
    /** Unix milliseconds, from the computer that holds the message. */
    val sentAt: Long,
    /** What the Fonso wrote. */
    val words: Written,
    /** Only priorities that get a label. */
    val urgency: Urgency?,
)

/** Adjacent messages by one author, oldest first. */
data class Group(
    /** Which Fonso wrote them. */
    val side: Side,
    /** Their messages, oldest first. */
    val messages: List<Message>,
    /** The time below the group, that of its last message. */
    val sentAt: Long,
)

/** The whole conversation window; rows stay while new pages are read. */
data class ThreadPage(
    /** Whether the conversation has been read or cannot be read. */
    val phase: Phase,
    /** The one read in flight, if any. */
    val reading: Reading?,
    /** The tapped message if the opening answer had it. The screen scrolls and briefly marks it once per opening. */
    val anchor: String?,
    /** The loaded part of the conversation, oldest first. */
    val groups: List<Group>,
    /** There is more at the top. */
    val moreOlder: Boolean,
    /** There is more at the bottom. */
    val moreNewer: Boolean,
    /** Reading earlier messages failed; offer an explicit retry at the top. */
    val olderFailed: Boolean,
)
