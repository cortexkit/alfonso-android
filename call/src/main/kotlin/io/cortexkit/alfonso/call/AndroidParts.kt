package io.cortexkit.alfonso.call

import android.Manifest
import android.app.AppOpsManager
import android.content.Context
import android.content.pm.PackageManager
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.os.Process
import java.util.concurrent.Executor
import kotlinx.coroutines.asCoroutineDispatcher

/** No call lasts longer than an hour. If everything else failed, the screen would be the person's again after this time. */
private const val LONGEST_DARK = 70 * 60_000L

/** The real parts of a call. */
internal class AndroidParts(
    private val place: ConnectionPlace,
    private val ask: (then: () -> Unit) -> Unit,
) : Parts {
    private val context get() = place.context
    private val thread get() = place.thread
    private val main = Handler(Looper.getMainLooper())
    private val telecom = TelecomCalls(AndroidTelecom(context), Executor(thread::post).asCoroutineDispatcher())

    override fun askForMicrophone(then: (Boolean) -> Unit) {
        if (mayUseMicrophone()) {
            thread.post { then(true) }
        } else {
            // What counts is what Android says afterwards, and not what the page has understood.
            main.post { ask { thread.post { then(mayUseMicrophone()) } } }
        }
    }

    private fun mayUseMicrophone() = mayUse(Manifest.permission.RECORD_AUDIO, AppOpsManager.OPSTR_RECORD_AUDIO)

    override fun mayUseCamera() = mayUse(Manifest.permission.CAMERA, AppOpsManager.OPSTR_CAMERA)

    /**
     * Below the permission, Android has a second switch for each app, and some makers let a person turn off only that one.
     * The microphone then gives nothing but silence, although the permission counts as given.
     */
    @Suppress("DEPRECATION") // The newer name doesn't exist on Android 10.
    private fun mayUse(permission: String, switch: String): Boolean {
        if (context.checkSelfPermission(permission) != PackageManager.PERMISSION_GRANTED) return false
        val switches = context.getSystemService(AppOpsManager::class.java)
        val mode = switches.unsafeCheckOpRawNoThrow(switch, Process.myUid(), context.packageName)
        return mode != AppOpsManager.MODE_IGNORED && mode != AppOpsManager.MODE_ERRORED
    }

    override fun beginService(call: CallNumber, who: Who, events: ServiceEvents): RunningService =
        ServiceRun(context, thread, CallNotice(context, call, who), events)

    override fun beginSystemCall(who: Who, events: SystemCallEvents): SystemCall = telecom.begin(who, events)

    /** Null on a phone or tablet that has no sensor beside the screen. */
    private val ear by lazy {
        val power = context.getSystemService(PowerManager::class.java)
        if (power.isWakeLockLevelSupported(PowerManager.PROXIMITY_SCREEN_OFF_WAKE_LOCK)) {
            power.newWakeLock(PowerManager.PROXIMITY_SCREEN_OFF_WAKE_LOCK, "alfonso:call").apply { setReferenceCounted(false) }
        } else {
            null
        }
    }

    override fun darkAtEar(isWanted: Boolean) {
        if (isWanted) ear?.acquire(LONGEST_DARK) else ear?.release()
    }

    override fun openConnection(call: CallNumber, kind: Kind, events: ConnectionEvents): Connection =
        WebRtcConnection(place, call, kind, events)

    override fun later(milliseconds: Long, then: () -> Unit) {
        thread.postDelayed(then, milliseconds)
    }
}
