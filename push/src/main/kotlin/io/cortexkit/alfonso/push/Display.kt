package io.cortexkit.alfonso.push

import io.cortexkit.alfonso.bridge.alerts.Gone
import io.cortexkit.alfonso.bridge.alerts.Group
import io.cortexkit.alfonso.bridge.alerts.Show

/**
 * The app's notifications as Android has them. Tests have a screen of their own.
 *
 * Every function asks another process and can take a few milliseconds, so none belongs on the main thread. Each can throw what Android
 * throws.
 */
internal interface Display {
    fun showing(): List<Showing>

    /** @param endsIn after so many milliseconds it goes by itself. */
    fun show(show: Show, endsIn: Long?)

    /** The last resort, for a moment in which nobody knows what has come. */
    fun showSomething()
    fun remove(tag: String)
    fun removeAll()

    /** Whether the person allows notifications, and at least one of the two groups that wait for an answer. */
    fun isAllowed(): Boolean
}

/**
 * One of them.
 *
 * @property ticket what it carries for a tap.
 * @property group null for one of a group that this version doesn't know.
 * @property since when it was shown, by the time of day.
 */
internal data class Showing(val tag: String, val ticket: String?, val group: Group?, val since: Long)

/** Whether this is the notification that has to go. Another one with its tag has taken its place meanwhile, and stays. */
internal fun Showing.isMeantBy(gone: Gone) = tag == gone.tag && ticket == gone.ticket.text

/**
 * Android shows only so many notifications of one app, on Android 10 twenty-five and on newer ones fifty, and drops each further one without
 * a word. So the oldest one goes before that. A few places stay free, because Android counts the ones that it makes for a whole group, and
 * takes a moment to forget one that was taken away.
 */
internal const val MOST_SHOWING = 20

/** Those that make room for a new one: notices first, because everybody else waits for an answer, and the oldest first. */
internal fun toMakeRoom(showing: List<Showing>): List<Showing> {
    val tooMany = showing.size + 1 - MOST_SHOWING
    if (tooMany <= 0) return emptyList()
    return showing.sortedWith(compareBy({ it.group != null && it.group != Group.Notices }, { it.since })).take(tooMany)
}
