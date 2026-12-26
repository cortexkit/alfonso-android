package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.features.ThreadsPage
import io.cortexkit.alfonso.bridge.threads.Phase
import io.cortexkit.alfonso.bridge.threads.Side
import io.cortexkit.alfonso.bridge.threads.ThreadPage
import io.cortexkit.alfonso.bridge.threads.Urgency

/** The words for the messages between two Fonsos. */
object ThreadWords {
    /** "Juniper ⇄ Moss". The one whose chat was open is the first. */
    fun title(page: ThreadsPage): Sentence = say(R.string.thread_title, name(page.name), name(page.otherName))

    fun name(page: ThreadsPage, side: Side): Sentence = fonsoName(if (side == Side.Chat) page.name else page.otherName)

    /** The button that leads to the other one. */
    fun open(page: ThreadsPage): Sentence = say(R.string.thread_open, name(page.otherName))

    fun urgency(urgency: Urgency): Sentence = when (urgency) {
        Urgency.High -> say(R.string.room_urgent)
        Urgency.Low -> say(R.string.thread_low)
    }

    /** Why nothing comes. Null when it could be read, and as long as nobody knows. */
    fun trouble(page: ThreadPage): Sentence? = when (page.phase) {
        Phase.Loading, Phase.Read -> null
        Phase.Failed -> say(R.string.thread_failed)
        Phase.Refused -> say(R.string.thread_refused)
    }

    private fun name(name: String?): Filling = nameOf(name) ?: words(R.string.fonso)
}
