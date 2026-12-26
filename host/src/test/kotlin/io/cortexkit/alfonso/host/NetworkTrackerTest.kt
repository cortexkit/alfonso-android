package io.cortexkit.alfonso.host

import java.net.InetAddress
import org.junit.Assert.assertEquals
import org.junit.Test

private const val MOBILE = 0
private const val WIFI = 1

class NetworkTrackerTest {
    private val presented = mutableListOf<NetworkState>()
    private var last: NetworkState? = null
    private val android = PlayedProxy()
    private val tracker = NetworkTracker(android) { if (it != last) presented += it; last = it }.apply { settle() }

    /** The three callbacks with which Android announces a network. */
    private fun NetworkReports.join(connection: Long, vararg transports: Int, vpn: Boolean = false, addresses: Set<PhoneAddress>) {
        available(connection)
        abilities(connection, transports.toSet(), vpn, isMetered = false)
        addresses(connection, addresses)
    }

    /** The different states since the last call. */
    private fun presented() = presented.toList().also { presented.clear() }

    @Test
    fun threeCallbacksAreOneChange() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        assertEquals(listOf(connected(setOf(1), HOME)), presented())
    }

    @Test
    fun aStrongerSignalIsNoChange() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()
        repeat(3) { tracker.defaultReports.abilities(1, setOf(WIFI), false, isMetered = false) }
        tracker.defaultReports.available(1)
        assertEquals(emptyList<NetworkState>(), presented())
    }

    @Test
    fun theMoveFromWifiToMobileIsOneChangeWithoutAGap() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()
        tracker.defaultReports.join(2, MOBILE, addresses = PROVIDER)
        // Android can report the end of the old network late or never.
        tracker.defaultReports.lost(1)
        assertEquals(listOf(connected(setOf(2), PROVIDER)), presented())
    }

    @Test
    fun aLostNetworkIsNoNetwork() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()
        tracker.defaultReports.lost(1)
        assertEquals(listOf(NetworkState.None), presented())
    }

    @Test
    fun aNetworkThatIsLostBeforeItWasCompleteIsNoNetwork() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()
        tracker.defaultReports.available(2)
        tracker.defaultReports.lost(2)
        assertEquals(listOf(NetworkState.None), presented())
    }

    @Test
    fun anotherNetworkWithTheSameAddressesIsAChange() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()
        tracker.defaultReports.join(2, WIFI, addresses = HOME)
        assertEquals(listOf(connected(setOf(2), HOME)), presented())
    }

    @Test
    fun aNewAddressInTheSameNetworkIsAChange() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()
        tracker.defaultReports.addresses(1, HOME + PROVIDER)
        assertEquals(listOf(connected(setOf(1), HOME + PROVIDER)), presented())
    }

    @Test
    fun aNetworkBesideTheDefaultOneIsNoChange() {
        tracker.otherReports.join(2, MOBILE, addresses = PROVIDER)
        assertEquals("nothing is known of the default one yet", emptyList<NetworkState>(), presented())
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()
        tracker.otherReports.lost(2)
        tracker.otherReports.join(3, MOBILE, addresses = PROVIDER)
        assertEquals(emptyList<NetworkState>(), presented())
    }

    @Test
    fun aVpnBringsTheAddressesOfTheNetworkBelowIt() {
        tracker.otherReports.join(1, WIFI, addresses = HOME)
        tracker.otherReports.join(2, MOBILE, addresses = PROVIDER)
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()

        tracker.defaultReports.join(3, WIFI, vpn = true, addresses = TAILSCALE)
        assertEquals(listOf(connected(setOf(1, 3), HOME + TAILSCALE)), presented())

        // Out of the house: the VPN stays and runs over the mobile network now.
        tracker.defaultReports.abilities(3, setOf(MOBILE), true, isMetered = false)
        tracker.otherReports.lost(1)
        assertEquals(listOf(connected(setOf(2, 3), PROVIDER + TAILSCALE)), presented())

        tracker.defaultReports.join(2, MOBILE, addresses = PROVIDER)
        assertEquals(listOf(connected(setOf(2), PROVIDER)), presented())
    }

    /** The reports about the VPN and about the other networks come over two channels. */
    @Test
    fun aVpnThatIsReportedBeforeTheNetworkBelowItIsNeverPresentedAlone() {
        val states = mutableListOf<NetworkState>()
        val new = NetworkTracker(PlayedProxy()) { states += it }
        new.defaultReports.join(3, WIFI, vpn = true, addresses = TAILSCALE)
        new.otherReports.join(2, MOBILE, addresses = PROVIDER)
        new.otherReports.join(1, WIFI, addresses = HOME)
        new.settle()
        assertEquals(listOf(connected(setOf(1, 3), HOME + TAILSCALE)), states)
    }

    @Test
    fun withoutAnyReportNothingIsPresentedInTheEndEither() {
        val states = mutableListOf<NetworkState>()
        NetworkTracker(PlayedProxy()) { states += it }.settle()
        assertEquals(emptyList<NetworkState>(), states)
    }

    @Test
    fun aVpnThatNamesNoKnownNetworkBelowItBringsAll() {
        tracker.otherReports.join(1, WIFI, addresses = HOME)
        tracker.otherReports.join(2, MOBILE, addresses = PROVIDER)
        tracker.defaultReports.join(3, vpn = true, addresses = TAILSCALE)
        assertEquals(listOf(connected(setOf(1, 2, 3), HOME + PROVIDER + TAILSCALE)), presented())
    }

    @Test
    fun theProxyIsAskedForAfterTheCallbacksAndOnceForAllOfThem() {
        android.waits = true
        android.proxy = OLD
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        assertEquals("nothing is known of the proxy yet", emptyList<NetworkState>(), presented())
        // Inside of the callback, Android would still have named the one of the network before.
        android.proxy = FIRM
        android.answers()
        assertEquals(listOf(connected(setOf(1), HOME, FIRM)), presented())
        assertEquals(1, android.asked)
    }

    @Test
    fun anotherProxyWithoutNewsOfTheNetworkIsAChange() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()
        android.proxy = FIRM
        tracker.proxyChanged()
        tracker.proxyChanged()
        android.proxy = null
        tracker.proxyChanged()
        assertEquals(listOf(connected(setOf(1), HOME, FIRM), connected(setOf(1), HOME)), presented())
    }

    @Test
    fun anAnswerThatWasTooOldIsPutRightWithTheNextReport() {
        android.proxy = OLD
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        android.proxy = FIRM
        tracker.defaultReports.abilities(1, setOf(WIFI), isVpn = false, isMetered = false)
        assertEquals(listOf(connected(setOf(1), HOME, OLD), connected(setOf(1), HOME, FIRM)), presented())
    }

    /** The proxy of a network that isn't complete says nothing about the one before it. */
    @Test
    fun anAnswerIsAboutTheNetworkThatIsThereByThen() {
        android.waits = true
        android.proxy = FIRM
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        tracker.defaultReports.available(2)
        android.answers()
        assertEquals(emptyList<NetworkState>(), presented())
        tracker.defaultReports.join(2, MOBILE, addresses = PROVIDER)
        android.proxy = null
        android.answers()
        assertEquals(listOf(connected(setOf(2), PROVIDER)), presented())

        tracker.defaultReports.abilities(2, setOf(MOBILE), isVpn = false, isMetered = false)
        tracker.defaultReports.lost(2)
        android.answers()
        assertEquals(listOf(NetworkState.None), presented())
    }

    private companion object {
        val OLD = PhoneProxy("old.example", 3128, emptyList())
        val FIRM = PhoneProxy("proxy.example", 8080, listOf("*.example"))

        fun address(text: String, prefix: Int) = PhoneAddress(InetAddress.getByName(text), prefix)

        val HOME = setOf(address("192.168.1.20", 24), address("fe80::20", 64))
        val PROVIDER = setOf(address("100.72.3.4", 30))
        val TAILSCALE = setOf(address("100.101.102.103", 32), address("fd7a:115c:a1e0::1", 128))
    }

    /** Only the network that the app uses says what it costs, also when it's a VPN. */
    @Test
    fun whetherItIsMeteredIsAChangeOfTheState() {
        tracker.defaultReports.join(1, WIFI, addresses = HOME)
        presented()

        tracker.defaultReports.abilities(1, setOf(WIFI), isVpn = false, isMetered = true)

        assertEquals(listOf(NetworkState.Connected(setOf(1), HOME, isMetered = true, proxy = null)), presented())
    }

    private fun connected(connections: Set<Long>, addresses: Set<PhoneAddress>, proxy: PhoneProxy? = null) =
        NetworkState.Connected(connections, addresses, isMetered = false, proxy = proxy)
}

/** Android's answer about the proxy: at once, or when the test says so. */
private class PlayedProxy : ProxyQuestion {
    var proxy: PhoneProxy? = null
    var waits = false
    var asked = 0
    private var waiting: ((PhoneProxy?) -> Unit)? = null

    override fun ask(then: (PhoneProxy?) -> Unit) {
        asked++
        if (waits) waiting = then else then(proxy)
    }

    fun answers() {
        val then = waiting ?: error("nobody has asked")
        waiting = null
        then(proxy)
    }
}
