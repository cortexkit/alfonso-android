package io.cortexkit.alfonso.bridge

import io.cortexkit.alfonso.bridge.alerts.Gone
import io.cortexkit.alfonso.bridge.alerts.Show

/**
 * The app's notifications, as the core needs them. `push/` has the real ones.
 *
 * Every function but [takeAllAway] returns at once, and does its work in the order of the calls.
 */
interface Notifications {
    /** Looks what is on the screen and how alerts stand. Calls [then] exactly once, whatever goes wrong. */
    fun look(then: (OnDisplay) -> Unit)

    /** Shows an alert of the app itself, and only after that gives [receipt] to [AlertFile.done]. */
    fun show(show: Show, receipt: Long)

    /** These are over. Takes each away, but only if the notification with this tag still has this ticket. */
    fun takeAway(gone: List<Gone>)

    /** The phone belongs to no account any more. Returns when nothing of the app is on the screen. */
    fun takeAllAway()
}

/**
 * What a look has found.
 *
 * @property tags the tags of the app's notifications that are on the screen.
 * @property alerts how alerts stand. Null when Google hasn't said the address yet. Then it's told as soon as it's known, with
 *   [Core.alertsAre].
 */
class OnDisplay(val tags: List<String>, val alerts: AlertsAre?)

/** For a phone on which nobody shows any. */
object NoNotifications : Notifications {
    override fun look(then: (OnDisplay) -> Unit) = then(OnDisplay(emptyList(), AlertsAre.NotAvailable))
    override fun show(show: Show, receipt: Long) = Unit
    override fun takeAway(gone: List<Gone>) = Unit
    override fun takeAllAway() = Unit
}

/** For a demo. It doesn't say that alerts can't come either, because nobody waits for one there. */
internal object NoneInADemo : Notifications by NoNotifications {
    override fun look(then: (OnDisplay) -> Unit) = then(OnDisplay(emptyList(), alerts = null))
}
