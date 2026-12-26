package io.cortexkit.alfonso.sheets

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Bundle
import io.cortexkit.alfonso.bridge.join.Secret
import java.util.concurrent.Executor

/** With this in the intent, a browser that knows it opens the page as a tab in our own task. AndroidX has a library for more than that. */
private const val TAB = "android.support.customtabs.extra.SESSION"

/**
 * Lets the page that was opened lead back to the app without a tap. Chrome otherwise keeps every address of that first way for itself, because
 * the intent names it. Then whoever has nothing left to confirm at GitHub ends on our page there, and the app hears nothing.
 */
private const val MAY_LEAVE = "android.support.customtabs.extra.SEND_TO_EXTERNAL_HANDLER"
private const val TAB_SERVICE = "android.support.customtabs.action.CustomTabsService"

internal class AndroidBrowsers(
    private val packages: PackageManager,
    private val worker: Executor,
    private val main: Executor,
) : Browsers<Activity> {
    override fun find(then: (Browser) -> Unit) = worker.execute {
        val browser = try {
            look()
        } catch (_: RuntimeException) {
            // The list was too long for Android to hand over, or its service has died. Then Android chooses.
            Browser(null, isTab = false)
        }
        main.execute { then(browser) }
    }

    @Suppress("DEPRECATION") // The newer ways need Android 13.
    private fun look(): Browser {
        // No address: only a browser says that it opens all of them.
        val any = Intent(Intent.ACTION_VIEW, Uri.fromParts("http", "", null)).addCategory(Intent.CATEGORY_BROWSABLE)
        return chooseBrowser(
            default = packages.resolveActivity(any, PackageManager.MATCH_DEFAULT_ONLY)?.activityInfo?.packageName,
            all = packages.queryIntentActivities(any, PackageManager.MATCH_ALL).map { it.activityInfo.packageName }.distinct(),
            tabs = packages.queryIntentServices(Intent(TAB_SERVICE), 0).mapTo(HashSet()) { it.serviceInfo.packageName },
        )
    }

    override fun open(screen: Activity, address: Secret, browser: Browser): Boolean {
        val intent = Intent(Intent.ACTION_VIEW, Uri.parse(address.text))
            .addCategory(Intent.CATEGORY_BROWSABLE)
            .setPackage(browser.app)
            .putExtras(Bundle().apply { putBinder(TAB, null) })
            .putExtra(MAY_LEAVE, true)
        return try {
            screen.startActivity(intent)
            true
        } catch (_: ActivityNotFoundException) {
            false
        } catch (_: SecurityException) {
            // An app that says it's a browser and lets nobody start it.
            false
        }
    }
}
