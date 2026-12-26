package io.cortexkit.alfonso.host

/** What Android says about one network. */
internal data class ReportedNetwork(
    val connection: Long,
    /** Wi-Fi, mobile and so on, by Android's numbers. A VPN also names those of the networks below it. */
    val transports: Set<Int>,
    val isVpn: Boolean,
    val isMetered: Boolean,
    val addresses: Set<PhoneAddress>,
)

/**
 * The state that the core hears about: [default] and, when it is a VPN, the networks
 * below it, because the phone is still at home when a VPN runs over the home's Wi-Fi.
 *
 * Android doesn't tell an ordinary app which networks lie below a VPN. It does tell
 * their kinds, so [others] of the same kinds count. When none fits, all of them do.
 *
 * @param others the networks that aren't VPNs. [default] may be among them.
 * @param proxy the one that the app has to use now.
 */
internal fun networkState(default: ReportedNetwork?, others: Collection<ReportedNetwork>, proxy: PhoneProxy?): NetworkState {
    if (default == null) return NetworkState.None
    val below = when {
        !default.isVpn -> emptyList()
        else -> others.filter { other -> other.transports.any { it in default.transports } }.ifEmpty { others }
    }
    val all = listOf(default) + below
    return NetworkState.Connected(
        connections = all.map { it.connection }.toSet(),
        addresses = all.flatMap { it.addresses }.toSet(),
        // A VPN says itself what it costs, by the networks below it.
        isMetered = default.isMetered,
        proxy = proxy,
    )
}

/** The question which proxy the app has to use now, or none. Android answers it. */
internal fun interface ProxyQuestion {
    /**
     * Asks soon and gives the answer to [then], on the thread of the callbacks but **after the one that runs now**: Android says that the answer
     * inside of one can still be about the network before.
     */
    fun ask(then: (PhoneProxy?) -> Unit)
}

/** Android's callbacks for one registration, without Android's own types. */
internal interface NetworkReports {
    fun available(connection: Long)
    fun abilities(connection: Long, transports: Set<Int>, isVpn: Boolean, isMetered: Boolean)
    fun addresses(connection: Long, addresses: Set<PhoneAddress>)
    fun lost(connection: Long)
}

/**
 * Puts the callbacks of Android together. For one change of the network, Android
 * calls three times: the network is there, its abilities, its addresses. Only after
 * the last of them the state is complete. Then the proxy is asked for, and with it the
 * state goes to [present]. It can go there several times unchanged.
 *
 * None of the callbacks speaks of the proxy, and one for the whole phone changes without
 * any of them, so there is [proxyChanged] as well. An answer that was a moment too old is
 * put right with the next report.
 *
 * Right after the registrations, Android reports all networks that are there. The two
 * registrations have separate channels, so a VPN can arrive before the Wi-Fi below it
 * and would look like a phone that isn't at home. Until [settle] is called, reports are
 * therefore only collected.
 *
 * All callbacks come on one thread, so there is no lock.
 */
internal class NetworkTracker(private val proxy: ProxyQuestion, private val present: (NetworkState) -> Unit) {
    private class Incoming(val connection: Long) {
        var transports: Set<Int>? = null
        var isVpn = false
        var isMetered = false
        var addresses: Set<PhoneAddress>? = null

        /** Null while a part is still on its way. */
        fun complete(): ReportedNetwork? =
            ReportedNetwork(connection, transports ?: return null, isVpn, isMetered, addresses ?: return null)
    }

    private var default: Incoming? = null
    private var heardOfDefault = false
    private var settled = false

    /** One question is on its way, and its answer is about everything that comes before it. */
    private var hasAsked = false
    private val others = linkedMapOf<Long, Incoming>()

    val defaultReports = object : NetworkReports {
        override fun available(connection: Long) {
            heardOfDefault = true
            // Android moves to another network without saying that the old one is lost.
            if (default?.connection != connection) default = Incoming(connection)
        }

        override fun abilities(connection: Long, transports: Set<Int>, isVpn: Boolean, isMetered: Boolean) = update(ofDefault(connection)) {
            it.transports = transports
            it.isVpn = isVpn
            it.isMetered = isMetered
        }

        override fun addresses(connection: Long, addresses: Set<PhoneAddress>) = update(ofDefault(connection)) {
            it.addresses = addresses
        }

        override fun lost(connection: Long) {
            if (default?.connection != connection) return
            default = null
            tell()
        }

        private fun ofDefault(connection: Long) = default?.takeIf { it.connection == connection }
    }

    /** For every network that isn't a VPN, the default one included. */
    val otherReports = object : NetworkReports {
        override fun available(connection: Long) {
            if (connection !in others) others[connection] = Incoming(connection)
        }

        override fun abilities(connection: Long, transports: Set<Int>, isVpn: Boolean, isMetered: Boolean) = update(others[connection]) {
            it.transports = transports
            it.isVpn = isVpn
            it.isMetered = isMetered
        }

        override fun addresses(connection: Long, addresses: Set<PhoneAddress>) = update(others[connection]) {
            it.addresses = addresses
        }

        override fun lost(connection: Long) {
            if (others.remove(connection) != null) tell()
        }
    }

    /** The first reports have had their time: from now on, every state is presented as it comes. */
    fun settle() {
        settled = true
        tell()
    }

    /** Android says that the proxy may be another one. */
    fun proxyChanged() = tell()

    private fun update(network: Incoming?, change: (Incoming) -> Unit) {
        change(network ?: return)
        tell()
    }

    private fun tell() {
        // Silence about the default network isn't "no network".
        if (!settled || !heardOfDefault || hasAsked) return
        when (val now = default) {
            null -> present(NetworkState.None)
            else -> if (now.complete() != null) askForTheProxy()
        }
    }

    private fun askForTheProxy() {
        hasAsked = true
        proxy.ask { answer ->
            hasAsked = false
            // The network can be another one by now. When that isn't complete yet, its last report asks again.
            val now = default
            val complete = now?.complete()
            if (now == null || complete != null) {
                present(networkState(complete, others.values.mapNotNull { it.complete() }, answer))
            }
        }
    }
}
