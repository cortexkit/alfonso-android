package io.cortexkit.alfonso.sheets

import io.cortexkit.alfonso.bridge.join.AndroidAnswer
import io.cortexkit.alfonso.bridge.join.Secret
import java.net.URI
import java.net.URISyntaxException
import java.util.Locale

/** The browsers of the phone. Tests play them. */
internal interface Browsers<in S> {
    /** Looks for the one to take, on another thread. [then] comes on the main thread. */
    fun find(then: (Browser) -> Unit)

    /** Returns false when nothing on this phone opens the address. */
    fun open(screen: S, address: Secret, browser: Browser): Boolean
}

/**
 * @property app the browser by the name of its app. Without one, Android chooses.
 * @property isTab whether it can lie in our own task, as a "Custom Tab".
 */
internal data class Browser(val app: String?, val isTab: Boolean)

/**
 * Which browser opens the page of a sign-in. It's always named if possible: otherwise the app of GitHub, which opens addresses of its web
 * site, could take this one, too.
 *
 * @param default what Android opens addresses with. It's a part of Android itself that asks the person when they have chosen none.
 * @param all every browser, in Android's order.
 * @param tabs those that can lie in our own task.
 */
internal fun chooseBrowser(default: String?, all: List<String>, tabs: Set<String>): Browser {
    if (default in all) return Browser(default, default in tabs)
    val first = all.firstOrNull { it in tabs }
    return Browser(first, isTab = first != null)
}

/** Where a sign-in begins. The address comes from outside, so nothing else is opened. */
private val SIGN_IN_AT = setOf("github.com", "appleid.apple.com", "account.cortexkit.io")

internal fun mayOpen(address: Secret): Boolean {
    val uri = try {
        // It takes less than a browser does. So no address looks like one place here and leads to another one there.
        URI(address.text)
    } catch (_: URISyntaxException) {
        return false
    }
    return uri.scheme.equals("https", ignoreCase = true) && uri.host?.lowercase(Locale.ROOT) in SIGN_IN_AT &&
        uri.rawUserInfo == null && (uri.port == -1 || uri.port == 443)
}

/** The person signs in on a web page. Its way back is an address of ours, see [AndroidPages.returned]. */
internal class BrowserErrand<S>(
    override val number: Long,
    private val address: Secret,
    private val android: Browsers<S>,
    private val answer: (AndroidAnswer) -> Unit,
) : Errand<S> {
    override val kind = "browser"

    override fun open(screen: S, opening: Opening) {
        if (!mayOpen(address)) return opening.ended(gaveUp("not an address of a sign-in"))
        android.find { browser ->
            when {
                !opening.mayShow() -> opening.ended(End.NotShown)
                android.open(screen, address, browser) -> opening.shown(if (browser.isTab) Shown.Tab else Shown.Elsewhere) {}
                else -> opening.ended(gaveUp("no browser"))
            }
        }
    }

    override fun left() = End.Decided("left without an address") { answer(AndroidAnswer.Cancelled) }
    override fun gaveUp(name: String) = End.Decided(name) { answer(AndroidAnswer.NotAvailable) }
}
