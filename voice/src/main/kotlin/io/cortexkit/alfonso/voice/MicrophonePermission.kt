package io.cortexkit.alfonso.voice

import android.Manifest
import android.app.Activity
import android.app.AppOpsManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.hardware.SensorPrivacyManager
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.provider.Settings

/** Whether the app may use the microphone, and what still helps when it may not. */
enum class MicrophonePermission {
    /** Nobody was asked yet, or the question was closed without an answer. Asking shows Android's question. */
    NeverAsked,

    /** The person has said no once. Asking shows Android's question again. */
    Refused,

    /** Android doesn't show its question any more. Only the way to the phone's settings helps, see [settings]. */
    RefusedForGood,

    Given;

    companion object {
        /** The number under which [ask] asks, for the page's `onRequestPermissionsResult`. */
        const val REQUEST = 0x401

        /**
         * Finds out how it stands, and calls [then] with it on the main thread. Look when the page appears and
         * after each question, because Android itself doesn't remember enough to tell the cases apart later.
         */
        fun look(activity: Activity, then: (MicrophonePermission) -> Unit) {
            val given = isGiven(activity)
            val switchedOff = given && isSwitchedOff(activity)
            val refusedOnce = activity.shouldShowRequestPermissionRationale(Manifest.permission.RECORD_AUDIO)
            val application = activity.applicationContext
            // What was remembered lies in a file, and the main thread never waits for one.
            permissionThread.execute {
                val memory = application.getSharedPreferences("microphone_permission", Context.MODE_PRIVATE)
                val before = memory.getBoolean(REFUSED, false)
                val refused = remembersRefusal(given, refusedOnce, before)
                if (refused != before) memory.edit().putBoolean(REFUSED, refused).apply()
                val state = permissionOf(given, switchedOff, refusedOnce, refused)
                Handler(Looper.getMainLooper()).post { then(state) }
            }
        }

        /**
         * Shows Android's question, if Android still shows it. When it's answered, the activity gets
         * `onRequestPermissionsResult` with [REQUEST]. Then [look] again.
         *
         * After a way to the settings, ask instead of only looking: a person can choose "Ask every time" there, and
         * nothing but a question shows that.
         */
        fun ask(activity: Activity) = activity.requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), REQUEST)

        /** The page of the phone's settings where a person can still allow the microphone. */
        fun settings(context: Context) =
            Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", context.packageName, null))

        /** Whether it was given. For the moment in which a hold begins: a question that Android answers at once. */
        fun isGiven(context: Context) =
            context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED

        /**
         * Below the permission, Android has a second switch for each app. The two can differ: some makers let a person
         * turn off only this one in a security app of their own. The recorder then gets only silence, although the
         * permission counts as given.
         */
        @Suppress("DEPRECATION") // The newer name doesn't exist on Android 10.
        private fun isSwitchedOff(context: Context): Boolean {
            if (hasSwitchForAllApps(context)) return false
            val switches = context.getSystemService(AppOpsManager::class.java)
            val mode = switches.unsafeCheckOpRawNoThrow(AppOpsManager.OPSTR_RECORD_AUDIO, Process.myUid(), context.packageName)
            return mode == AppOpsManager.MODE_IGNORED || mode == AppOpsManager.MODE_ERRORED
        }

        /**
         * From Android 12 on, a person can turn the microphone off for all apps at once, and Android gives the same answer
         * for that as for the switch of one app. The page of this app in the settings wouldn't help then. Beginning to
         * record does: Android shows its own question, whether to turn the microphone on again.
         */
        private fun hasSwitchForAllApps(context: Context) = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
            context.getSystemService(SensorPrivacyManager::class.java)
                ?.supportsSensorToggle(SensorPrivacyManager.Sensors.MICROPHONE) == true

        private const val REFUSED = "refused"
    }
}

/** Not the thread that records, because a look must not wait until a recording is over. */
private val permissionThread = oneThread("voice-permission")

/**
 * Android says only whether the permission is [given] and whether it was [refusedOnce]. That second one is false both
 * before the first question and after the last one, so the app has to remember that there was a refusal in between.
 * [switchedOff] means that the permission is given and the microphone is closed to the app all the same.
 */
internal fun permissionOf(given: Boolean, switchedOff: Boolean, refusedOnce: Boolean, refusedBefore: Boolean) = when {
    // Android wouldn't show its question, because to it the permission is given.
    switchedOff -> MicrophonePermission.RefusedForGood
    given -> MicrophonePermission.Given
    refusedOnce -> MicrophonePermission.Refused
    refusedBefore -> MicrophonePermission.RefusedForGood
    else -> MicrophonePermission.NeverAsked
}

/** What to remember for the next look. A permission that was given and has ended since ("Only this time") begins anew. */
internal fun remembersRefusal(given: Boolean, refusedOnce: Boolean, refusedBefore: Boolean) = !given && (refusedOnce || refusedBefore)
