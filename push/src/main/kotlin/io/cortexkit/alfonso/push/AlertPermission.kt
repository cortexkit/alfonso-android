package io.cortexkit.alfonso.push

import android.Manifest
import android.app.Activity
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import androidx.core.content.edit
import io.cortexkit.alfonso.bridge.alerts.Group
import kotlin.concurrent.thread

/** Whether the app may show notifications, and what still helps when it may not. */
enum class AlertPermission {
    Allowed,

    /** Asking shows Android's question: nobody was asked yet, or the person has said no only once. */
    NotAsked,

    /** Android shows no question any more. Only the way to its settings helps, see [settings]. */
    OnlyInSettings;

    companion object {
        /** The number under which [ask] asks, for the page's `onRequestPermissionsResult`. */
        const val REQUEST = 0xa1e

        /**
         * Finds out how it stands, and calls [then] with it on the main thread. Look when the page appears and after each question, because
         * Android itself doesn't remember enough to tell the cases apart later.
         *
         * It's about the app as a whole. A person can also switch off a single group, and that is their choice and no matter of this.
         */
        fun look(activity: Activity, then: (AlertPermission) -> Unit) {
            val canBeAsked = Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
            val refusedOnce = canBeAsked && activity.shouldShowRequestPermissionRationale(Manifest.permission.POST_NOTIFICATIONS)
            val application = activity.applicationContext
            // What was remembered lies in a file, and the main thread never waits for one.
            thread(name = "alert-permission") {
                val isAllowed = application.getSystemService(NotificationManager::class.java).areNotificationsEnabled()
                val memory = application.getSharedPreferences("alert_permission", Context.MODE_PRIVATE)
                val before = memory.getBoolean(DECIDED, false)
                val decided = before || isAllowed || refusedOnce
                if (decided != before) memory.edit { putBoolean(DECIDED, true) }
                val state = permissionOf(isAllowed, canBeAsked, refusedOnce, before)
                Handler(Looper.getMainLooper()).post { then(state) }
            }
        }

        /**
         * Shows Android's question, if Android still shows it. When it's answered, the activity gets `onRequestPermissionsResult` with [REQUEST].
         * Then [look] again. The core hears of the decision by itself. Before Android 13 there's no question, and this does nothing.
         */
        fun ask(activity: Activity) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                activity.requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), REQUEST)
            }
        }

        /** The page of Android's settings with the notifications of this app and its three groups. */
        fun settings(context: Context): Intent =
            Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)

        /** Android's page with the switch and the sound of one group. */
        fun settings(context: Context, group: Group): Intent =
            Intent(Settings.ACTION_CHANNEL_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName).putExtra(Settings.EXTRA_CHANNEL_ID, group.id)

        private const val DECIDED = "decided"
    }
}

/**
 * Android says only whether the app is allowed and whether the person has [refusedOnce]. That second one is false both before the first
 * question and after the last one. So the app remembers whether it was ever allowed or refused: after that, "not allowed" without
 * [refusedOnce] means that Android doesn't ask any more.
 */
internal fun permissionOf(isAllowed: Boolean, canBeAsked: Boolean, refusedOnce: Boolean, decidedBefore: Boolean) = when {
    isAllowed -> AlertPermission.Allowed
    !canBeAsked -> AlertPermission.OnlyInSettings
    refusedOnce || !decidedBefore -> AlertPermission.NotAsked
    else -> AlertPermission.OnlyInSettings
}
