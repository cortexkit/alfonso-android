package io.cortexkit.alfonso.call

import android.annotation.SuppressLint
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper

/**
 * The service in the foreground: as long as it runs, Android lets the app live and gives it the microphone behind other
 * apps, too. It does nothing by itself. [ServiceRun] begins and ends it.
 */
class CallService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val run = ServiceRun.present
        if (run == null || !run.isStarted(this, intent)) stopSelf(startId)
        // Android must not start it again after it has ended the app. The call is gone then, too.
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        ServiceRun.present?.isDestroyed(this)
        super.onDestroy()
    }
}

/** What the service says it does. Android 10 knows only the first of the two, and refuses a start that names another. */
@SuppressLint("InlinedApi") // It's a plain number, and Android 10 never gets it.
internal fun serviceTypes(sdk: Int): Int {
    val call = ServiceInfo.FOREGROUND_SERVICE_TYPE_PHONE_CALL
    return if (sdk < Build.VERSION_CODES.R) call else call or ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE
}

/** The service for one call. Its own work happens on the main thread, where Android calls the service. */
internal class ServiceRun(
    private val context: Context,
    private val thread: Handler,
    private val notice: CallNotice,
    private val events: ServiceEvents,
) : RunningService {
    private val main = Handler(Looper.getMainLooper())
    private var service: CallService? = null
    private var isOver = false

    init {
        main.post(::begin)
    }

    private fun begin() {
        if (isOver) return
        present = this
        val isStarting = try {
            // Not startForegroundService: Android ends the whole app when a service that was started that way is stopped
            // before it has shown its notification, and a person can hang up that quickly. The plain way works as long as the
            // app is on the screen, and a call begins only there.
            context.startService(Intent(context, CallService::class.java)) != null
        } catch (_: RuntimeException) {
            false
        }
        if (!isStarting) refuse()
    }

    /** Returns whether the service is still needed. */
    fun isStarted(by: CallService, intent: Intent?): Boolean {
        if (isOver) return false
        if (service === by) {
            if (intent?.action == CallNotice.HANG_UP && notice.isOurs(intent)) thread.post(events::hangUp)
            return true
        }
        service = by
        if (show()) thread.post(events::began) else refuse()
        return !isOver
    }

    /** Puts the service into the foreground, or changes its notification. Returns whether Android allows it. */
    private fun show(): Boolean {
        val service = service ?: return false
        return try {
            service.startForeground(CallNotice.NUMBER, notice.make(), serviceTypes(Build.VERSION.SDK_INT))
            true
        } catch (_: RuntimeException) {
            // From Android 12 on it isn't allowed behind another app, and from Android 14 on not without the permissions.
            false
        }
    }

    private fun refuse() {
        finish()
        thread.post(events::refused)
    }

    fun isDestroyed(service: CallService) {
        if (service !== this.service || isOver) return
        finish()
        thread.post(events::gone)
    }

    override fun runs() {
        main.post {
            if (isOver) return@post
            notice.runs()
            show()
        }
    }

    override fun end() {
        main.post { if (!isOver) finish() }
    }

    private fun finish() {
        isOver = true
        if (present === this) present = null
        // One that hasn't started yet finds nobody in [present], and stops itself.
        val service = service ?: return
        service.stopForeground(Service.STOP_FOREGROUND_REMOVE)
        service.stopSelf()
    }

    companion object {
        /** The service is made by Android and knows only this. Belongs to the main thread. */
        @SuppressLint("StaticFieldLeak") // It holds the app itself and no page of it, and only while a call is there.
        var present: ServiceRun? = null
            private set
    }
}
