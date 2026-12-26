package io.cortexkit.alfonso.host

import android.app.Activity
import android.app.Application
import android.content.BroadcastReceiver
import android.content.ComponentCallbacks2
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.res.Configuration
import android.os.Bundle

/** Hands on what Android says about the life of the app. All of it arrives on the main thread. */
internal class AndroidLife(
    private val application: Application,
    private val signals: PhoneSignals,
    private val onScreenStarted: () -> Unit,
) {
    private val screens = object : Application.ActivityLifecycleCallbacks {
        override fun onActivityStarted(activity: Activity) {
            signals.screenStarted()
            onScreenStarted()
        }

        override fun onActivityStopped(activity: Activity) = signals.screenStopped()
        override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
        override fun onActivityResumed(activity: Activity) = Unit
        override fun onActivityPaused(activity: Activity) = Unit
        override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
        override fun onActivityDestroyed(activity: Activity) = Unit
    }

    private val memory = object : ComponentCallbacks2 {
        override fun onTrimMemory(level: Int) {
            if (saysLowMemory(level)) signals.lowMemory()
        }

        @Deprecated("Android 14 and newer don't call it any more, older ones do.")
        override fun onLowMemory() = signals.lowMemory()
        override fun onConfigurationChanged(newConfig: Configuration) = Unit
    }

    private val clock = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = signals.timeChanged()
    }

    fun listen() {
        application.registerActivityLifecycleCallbacks(screens)
        application.registerComponentCallbacks(memory)
        val changes = IntentFilter(Intent.ACTION_TIME_CHANGED).apply { addAction(Intent.ACTION_TIMEZONE_CHANGED) }
        application.registerReceiver(clock, changes)
    }

    fun stop() {
        application.unregisterActivityLifecycleCallbacks(screens)
        application.unregisterComponentCallbacks(memory)
        application.unregisterReceiver(clock)
    }
}

/**
 * The levels don't only grow with the need. TRIM_MEMORY_UI_HIDDEN lies in the middle
 * and comes each time the app leaves the screen, also when there is plenty of memory.
 */
@Suppress("DEPRECATION") // Android 14 and newer don't send most of them any more, older ones do.
fun saysLowMemory(level: Int) =
    level >= ComponentCallbacks2.TRIM_MEMORY_RUNNING_LOW && level != ComponentCallbacks2.TRIM_MEMORY_UI_HIDDEN
