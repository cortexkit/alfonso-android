package io.cortexkit.alfonso.host

import android.content.Intent
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.net.NetworkCapabilities
import android.net.VpnService
import android.os.Build
import android.os.SystemClock
import androidx.test.ext.junit.runners.AndroidJUnit4
import java.net.InetAddress
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** Long enough for an address that a network hands out late. */
private const val SETTLE = 8_000L

/**
 * Switches the networks of the simulated phone. Its mobile network is off, except
 * where a test says otherwise, so that Wi-Fi is the only one.
 */
@RunWith(AndroidJUnit4::class)
class NetworksOnPhoneTest {
    private val manager = application.getSystemService(ConnectivityManager::class.java)
    private lateinit var host: TestHost

    @Before
    fun openWithWifiOnly() {
        requireUnlockedPhone()
        airplaneMode(false)
        shell("svc wifi enable")
        shell("svc data disable")
        waitUntil("Wi-Fi alone") { transports() == setOf(NetworkCapabilities.TRANSPORT_WIFI) && manager.networks().size == 1 }
        SystemClock.sleep(SETTLE)
        host = TestHost()
        openScreen()
        assertEquals(present(), host.open().network)
        // The callbacks of the registration arrive after the answer and are no change.
        host.assertTold()
    }

    @After
    fun allNetworksOn() {
        if (::host.isInitialized) host.stop()
        airplaneMode(false)
        shell("svc wifi enable")
        shell("svc data enable")
        pressHome()
    }

    @Test
    fun wifiOffAndOnTellsEachStateOnce() {
        shell("svc wifi disable")
        assertEquals(listOf(NetworkState.None), host.toldNetworks(SETTLE))

        shell("svc wifi enable")
        assertMovedTo(NetworkCapabilities.TRANSPORT_WIFI)
    }

    @Test
    fun theMoveToTheMobileNetworkAndBackTellsEachStateOnce() {
        shell("svc data enable")
        // It comes up beside Wi-Fi, which stays the default network: nothing to tell.
        waitUntil("the mobile network beside Wi-Fi") { manager.networks().size == 2 }
        host.assertTold(settle = SETTLE)

        shell("svc wifi disable")
        assertMovedTo(NetworkCapabilities.TRANSPORT_CELLULAR)

        shell("svc wifi enable")
        assertMovedTo(NetworkCapabilities.TRANSPORT_WIFI)
    }

    @Test
    fun airplaneModeOnAndOffTellsEachStateOnce() {
        airplaneMode(true)
        assertEquals(listOf(NetworkState.None), host.toldNetworks(SETTLE))

        airplaneMode(false)
        assertMovedTo(NetworkCapabilities.TRANSPORT_WIFI)
    }

    @Test
    fun changesInTheBackAreToldAtTheReturn() {
        pressHome()
        host.assertTold(Signal.Back)
        shell("svc wifi disable")
        waitUntil("no network") { manager.activeNetwork == null }
        host.assertTold()

        openScreen()
        host.assertTold(Signal.Network(NetworkState.None), Signal.Front)
    }

    /** The one for the whole phone, as a company sets it. It changes without any news of the network. */
    @Test
    fun aProxyForTheWholePhoneIsToldWhenItComesAndWhenItGoes() {
        val wifi = present() as NetworkState.Connected
        try {
            shell("settings put global http_proxy proxy.example:8080")
            val told = host.toldNetworks(SETTLE)
            assertEquals(listOf(wifi.copy(proxy = PhoneProxy("proxy.example", 8080, emptyList()))), told)
        } finally {
            shell("settings put global http_proxy :0")
        }
        assertEquals(listOf(wifi), host.toldNetworks(SETTLE))
    }

    @Test
    fun aVpnBringsItsAddressesAndThoseBelowIt() {
        val wifi = present() as NetworkState.Connected
        shell("appops set ${application.packageName} ACTIVATE_VPN allow")
        assertEquals("this app may open a VPN", null, VpnService.prepare(application))

        vpn(TestVpn.UP)
        waitUntil("the VPN") { NetworkCapabilities.TRANSPORT_VPN in transports() }
        val state = assertOneMove(host.toldNetworks(SETTLE))
        val own = setOf(
            PhoneAddress(InetAddress.getByName(TestVpn.ADDRESS_4), 32),
            PhoneAddress(InetAddress.getByName(TestVpn.ADDRESS_6), 128),
        )
        assertTrue(state.toString(), state.addresses.containsAll(own + wifi.addresses))
        assertEquals(wifi.connections + manager.activeNetwork!!.networkHandle, state.connections)
        // Cores that are opened now ask Android themselves and must hear the same.
        // Several times, because the order of Android's first reports isn't always the same.
        repeat(10) {
            val second = TestHost()
            assertEquals(state, second.open().network)
            second.assertTold(settle = 1_500)
            second.stop()
        }

        vpn(TestVpn.DOWN)
        assertMovedTo(NetworkCapabilities.TRANSPORT_WIFI)
        assertEquals(wifi, present())
    }

    private fun assertMovedTo(transport: Int) {
        waitUntil("the network of kind $transport") { transports() == setOf(transport) }
        val last = assertOneMove(host.toldNetworks(SETTLE))
        // Asked only now, because late addresses belong to it.
        assertEquals(present(), last)
    }

    /**
     * One move can bring several states, and each is true: a moment without any network
     * between the old and the new one, then the new one, then addresses that it hands out
     * late. Returns the last state.
     */
    private fun assertOneMove(told: List<NetworkState>): NetworkState.Connected {
        val states = (if (told.first() == NetworkState.None) told.drop(1) else told).map {
            assertTrue("no second time without a network: $told", it is NetworkState.Connected)
            it as NetworkState.Connected
        }
        assertTrue("a new network: $told", states.isNotEmpty())
        assertEquals("one new network only: $told", 1, states.map { it.connections }.toSet().size)
        for ((before, after) in states.zipWithNext()) {
            assertTrue(
                "only addresses that were added, and nothing twice: $told",
                after.addresses.size > before.addresses.size && after.addresses.containsAll(before.addresses),
            )
        }
        return states.last()
    }

    private fun vpn(action: String) {
        val started = application.startService(Intent(application, TestVpn::class.java).setAction(action))
        assertNotNull("the VPN of the tests is in the manifest", started)
    }

    /** What the host should say while Wi-Fi or the mobile network is the default one. */
    private fun present(): NetworkState {
        val network = manager.activeNetwork ?: return NetworkState.None
        val properties: LinkProperties = manager.getLinkProperties(network)!!
        return NetworkState.Connected(
            setOf(network.networkHandle),
            properties.linkAddresses.map { PhoneAddress(it.address, it.prefixLength) }.toSet(),
            isMetered = manager.isActiveNetworkMetered,
            proxy = manager.defaultProxy?.let(::proxy),
        )
    }

    private fun transports(): Set<Int> {
        val abilities = manager.getNetworkCapabilities(manager.activeNetwork) ?: return emptySet()
        return listOf(NetworkCapabilities.TRANSPORT_CELLULAR, NetworkCapabilities.TRANSPORT_WIFI, NetworkCapabilities.TRANSPORT_VPN)
            .filter(abilities::hasTransport).toSet()
    }

    @Suppress("DEPRECATION") // A list at one moment is all that a test needs.
    private fun ConnectivityManager.networks(): List<Network> = allNetworks.filter {
        getNetworkCapabilities(it)?.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) == true
    }

    private fun airplaneMode(on: Boolean) {
        if (Build.VERSION.SDK_INT >= 30) {
            shell("cmd connectivity airplane-mode ${if (on) "enable" else "disable"}")
        } else {
            // Android 10 has no command for it. The simulated phone lets the shell act as root.
            shell("su 0 settings put global airplane_mode_on ${if (on) 1 else 0}")
            shell("su 0 am broadcast -a android.intent.action.AIRPLANE_MODE --ez state $on")
        }
    }
}
