package io.cortexkit.alfonso.voice

import android.app.Activity
import android.app.Application
import android.os.Bundle

/** When the phone is turned, one screen ends and the next one starts. If none has come after so long, the app has left. */
private const val TURNS_WITHIN = 1_000L

/** Finds out whether the app is on the screen, by counting its own. Belongs to the main thread. */
internal class Screens(private val later: (Long, Runnable) -> Unit, private val tell: (Boolean) -> Unit) {
    private var count = 0

    fun started() {
        count++
        tell(true)
    }

    /** @param isTurned Android ends this screen only to make it anew. */
    fun stopped(isTurned: Boolean) {
        // A screen that was started before anybody counted can stop, too.
        if (count == 0) return
        count--
        if (count > 0) return
        if (isTurned) later(TURNS_WITHIN) { if (count == 0) tell(false) } else tell(false)
    }
}

internal class ScreenCounter(private val screens: Screens) : Application.ActivityLifecycleCallbacks {
    override fun onActivityStarted(activity: Activity) = screens.started()
    override fun onActivityStopped(activity: Activity) = screens.stopped(activity.isChangingConfigurations)
    override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) = Unit
    override fun onActivityResumed(activity: Activity) = Unit
    override fun onActivityPaused(activity: Activity) = Unit
    override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) = Unit
    override fun onActivityDestroyed(activity: Activity) = Unit
}
