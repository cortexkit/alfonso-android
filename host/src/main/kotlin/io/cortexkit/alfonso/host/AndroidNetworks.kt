package io.cortexkit.alfonso.host

import android.app.Application
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.Proxy
import android.net.ProxyInfo
import android.os.Build
import android.os.Handler

/**
 * The kinds of network that can lie below a VPN. A kind that is missing here does no
 * harm: when none fits, [networkState] takes all networks.
 */
private val TRANSPORTS = listOf(
    NetworkCapabilities.TRANSPORT_CELLULAR,
    NetworkCapabilities.TRANSPORT_WIFI,
    NetworkCapabilities.TRANSPORT_BLUETOOTH,
    NetworkCapabilities.TRANSPORT_ETHERNET,
)

/**
 * What Android knows already arrived 250 ms after a registration on a simulated phone.
 * This leaves room for slower ones.
 */
private const val FIRST_REPORTS_MILLISECONDS = 1_000L

/**
 * Listens to the phone's networks. The callbacks arrive on the thread of [handler], the
 * main one. The functions here are called on the thread that answers questions.
 */
internal class AndroidNetworks(
    private val application: Application,
    private val handler: Handler,
    present: (NetworkState) -> Unit,
) {
    private val manager = application.getSystemService(ConnectivityManager::class.java)
    private val tracker = NetworkTracker({ then -> handler.post { then(proxy()) } }, present)
    private var others: Callback? = null
    private var default: Callback? = null
    private var hearsOfProxies = false

    private val proxies = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = tracker.proxyChanged()
    }

    /**
     * Starts to listen, unless that has worked already. Some phones with Android 11
     * refuse it at times with a SecurityException. An app must not end because of that
     * or stay closed, so the next return to the front tries again.
     */
    fun listen() {
        try {
            if (others == null) {
                val callback = Callback(tracker.otherReports)
                manager.registerNetworkCallback(internetWithoutVpn(), callback, handler)
                others = callback
            }
            if (default == null) {
                val callback = Callback(tracker.defaultReports)
                manager.registerDefaultNetworkCallback(callback, handler)
                default = callback
                handler.postDelayed(tracker::settle, FIRST_REPORTS_MILLISECONDS)
            }
            if (!hearsOfProxies) {
                // One that a company has set for the whole phone changes without any news of a network.
                application.registerReceiver(proxies, IntentFilter(Proxy.PROXY_CHANGE_ACTION), null, handler)
                hearsOfProxies = true
            }
        } catch (_: RuntimeException) {
        }
    }

    fun stop() {
        if (hearsOfProxies) application.unregisterReceiver(proxies)
        hearsOfProxies = false
        listOfNotNull(others, default).forEach(manager::unregisterNetworkCallback)
        others = null
        default = null
    }

    /**
     * Asks Android instead of waiting for the callbacks: without any network none ever
     * comes, and the first ones can be incomplete. Not for the main thread.
     */
    fun read(): NetworkState {
        val default = manager.activeNetwork?.let(::report)
        // The callbacks say the same without this old function, but only later.
        @Suppress("DEPRECATION")
        val others = if (default?.isVpn == true) manager.allNetworks.filter(::isInternetWithoutVpn).mapNotNull(::report) else emptyList()
        return networkState(default, others, proxy())
    }

    /**
     * Android's own page about proxies names this question for an app: it knows the proxy of the whole phone as well as that of the network, and
     * for a script the small helper of Android that runs it.
     */
    private fun proxy(): PhoneProxy? = manager.defaultProxy?.let(::proxy)

    /** The same choice as [internetWithoutVpn], or the first callbacks would look like a change. */
    private fun isInternetWithoutVpn(network: Network): Boolean {
        val abilities = manager.getNetworkCapabilities(network) ?: return false
        return abilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) && !isVpn(abilities)
    }

    /** Null when the network has gone in the meantime. */
    private fun report(network: Network): ReportedNetwork? {
        val abilities = manager.getNetworkCapabilities(network) ?: return null
        val properties = manager.getLinkProperties(network) ?: return null
        return ReportedNetwork(network.networkHandle, transports(abilities), isVpn(abilities), isMetered(abilities), addresses(properties))
    }
}

/**
 * A request finds no VPN unless it asks for one. "Internet" is what a network is
 * meant for, not whether it works now. It leaves out the ones that the phone opens
 * beside the others for picture messages or calls.
 */
private fun internetWithoutVpn() = NetworkRequest.Builder()
    .addCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
    .build()

private class Callback(private val reports: NetworkReports) : ConnectivityManager.NetworkCallback() {
    override fun onAvailable(network: Network) = reports.available(network.networkHandle)

    override fun onCapabilitiesChanged(network: Network, networkCapabilities: NetworkCapabilities) =
        reports.abilities(network.networkHandle, transports(networkCapabilities), isVpn(networkCapabilities), isMetered(networkCapabilities))

    override fun onLinkPropertiesChanged(network: Network, linkProperties: LinkProperties) =
        reports.addresses(network.networkHandle, addresses(linkProperties))

    override fun onLost(network: Network) = reports.lost(network.networkHandle)
}

private fun isVpn(abilities: NetworkCapabilities) = abilities.hasTransport(NetworkCapabilities.TRANSPORT_VPN)

/** From Android 11 on, a provider can lift the limit for a while, for example at night. */
private fun isMetered(abilities: NetworkCapabilities): Boolean {
    val isFreeForNow = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R &&
        abilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_TEMPORARILY_NOT_METERED)
    return !isFreeForNow && !abilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED)
}

private fun transports(abilities: NetworkCapabilities): Set<Int> = TRANSPORTS.filter(abilities::hasTransport).toSet()

/** Null for one without a name, which is how Android sometimes says that there is none. */
internal fun proxy(android: ProxyInfo): PhoneProxy? {
    val host = android.host?.takeIf { it.isNotBlank() } ?: return null
    return PhoneProxy(host, android.port.takeIf { it in 1..65_535 } ?: 0, android.exclusionList.orEmpty().toList())
}

/** All of them, whatever their kind: which ones say something about a home network is decided by the core. */
internal fun addresses(properties: LinkProperties): Set<PhoneAddress> =
    properties.linkAddresses.map { PhoneAddress(it.address, it.prefixLength) }.toSet()
