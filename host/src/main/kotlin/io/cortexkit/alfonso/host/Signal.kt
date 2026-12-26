package io.cortexkit.alfonso.host

import java.net.InetAddress

/** What the phone tells the core without being asked. */
sealed interface Signal {
    /** The app came to the front. At a return, the present [Network] has been told just before. */
    data object Front : Signal

    data object Back : Signal

    /**
     * The state after a change, or the present one at a return to the front.
     *
     * Each true state is told at once, so one move can bring several. On a simulated
     * phone with Android 10, there was no network at all for 271 to 422 ms between Wi-Fi
     * and the mobile network, and IPv6 addresses came up to 1.8 s after the first ones.
     * When only addresses were added and [NetworkState.Connected.connections] is the
     * same, connections that are open stay good.
     */
    data class Network(val state: NetworkState) : Signal

    /**
     * Whether Android lets the app connect to devices in the network at home. It comes after each decision of the person, and is
     * a part of [Answer.OpeningState] before that. Before Android 17 there is nothing to decide.
     */
    data class LocalNetwork(val isAllowed: Boolean) : Signal

    /**
     * The display has gone dark, and the phone has a screen lock. Android tells no app when the lock itself closes, which can
     * be a few seconds later. So this is said a little too early rather than not at all.
     */
    data object Locked : Signal

    /**
     * The screen lock is open. Only this ends a [Locked]. It comes when the person has opened the lock, and whenever a screen of the app is
     * started or resumed while the lock is open. The second one is for a display that was lit again before the lock had closed, because
     * Android tells nothing then. So it often comes when nothing was locked.
     */
    data object Unlocked : Signal

    /** The clock or the time zone of the phone was changed. */
    data object TimeChanged : Signal

    data object LowMemory : Signal
}

sealed interface NetworkState {
    /** No network at all. */
    data object None : NetworkState

    /**
     * The network that new connections of the app use. It counts even when it
     * doesn't reach the internet.
     *
     * @property connections Android's numbers for this network and, when it is a VPN,
     *   for the ones below it. A network that was left and joined again has another
     *   number, also when the phone gets the same addresses in it.
     * @property addresses the phone's own addresses in these networks.
     * @property isMetered whether Android calls the network metered. One that is only slow isn't.
     * @property proxy the one over which everything to the internet has to go. **Null says that there is none,** and the core believes it: whoever
     *   doesn't know it yet has no state to tell.
     */
    data class Connected(
        val connections: Set<Long>,
        val addresses: Set<PhoneAddress>,
        val isMetered: Boolean,
        val proxy: PhoneProxy?,
    ) : NetworkState
}

/** One address of the phone, and how many of its first bits name the network. */
data class PhoneAddress(val address: InetAddress, val prefixLength: Int)

/**
 * A proxy as Android names it.
 *
 * @property port 0 when Android has none for it yet: it gives a small helper of its own for a script that chooses the proxy, and that one has
 *   its port only when it runs.
 * @property exceptions for whom it isn't, in Android's own form, such as `*.example.com`.
 */
data class PhoneProxy(val host: String, val port: Int, val exceptions: List<String>) {
    /** Without its name, which tells where somebody works. */
    override fun toString() = "PhoneProxy(..)"
}
