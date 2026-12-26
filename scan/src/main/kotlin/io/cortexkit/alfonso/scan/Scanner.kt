package io.cortexkit.alfonso.scan

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.content.pm.PackageManager
import android.view.MotionEvent
import android.view.View
import android.widget.FrameLayout
import androidx.camera.view.PreviewView

/**
 * Opens the camera, shows its picture in [view], and tells the text of every QR code that it sees. Whether a text is
 * one of ours is decided in the Rust code, so the camera goes on after each one until [stop].
 *
 * The camera is on only while the scanner is started and [view] is on the screen. When the page goes, for whatever
 * reason, the camera goes off by itself, and it comes back with the page. So a page can't forget it, and nothing
 * has to be passed on from the life of the activity.
 *
 * Everything here belongs to the main thread, and [listener] is called there. The pictures are searched on another one.
 */
class Scanner(private val activity: Activity, private val listener: Listener) {
    interface Listener {
        /**
         * A code with this text is in the picture. Said once for each code, and again when another one was read or
         * it has been away for two seconds. A pairing's code contains a secret, so it must not get into a record.
         */
        fun onText(text: String)

        /** Said each time the state changes. Before the first time it is [ScannerState.Off]. */
        fun onState(state: ScannerState)
    }

    /** What the camera sees. The page puts it where it likes, in any size. A tap on it focuses there. */
    val view: View get() = frame

    /** For trying out a phone: is called on the main thread after each picture. */
    var onPicture: ((SearchedPicture) -> Unit)? = null

    private val picture = PreviewView(activity)
    private val frame = ScannerView(activity)
    private var started = false
    private var onScreen = false
    private var session: CameraSession? = null
    private var state: ScannerState = ScannerState.Off

    init {
        frame.addView(picture)
    }

    /** Looks for codes from now on, whenever [view] is on the screen. Call it again after the permission was given. */
    fun start() {
        started = true
        refresh()
    }

    /** Lets go of the camera. No text comes after this, also none that was read a moment before. */
    fun stop() {
        started = false
        refresh()
    }

    /** Switches the light on or off. It goes off with the camera. Without a light nothing happens. */
    fun light(on: Boolean) {
        session?.light(on)
    }

    private fun refresh() {
        if (started && onScreen) {
            if (session == null) open()
        } else {
            session?.close()
            session = null
            tell(ScannerState.Off)
        }
    }

    private fun open() {
        if (!activity.packageManager.hasSystemFeature(PackageManager.FEATURE_CAMERA_ANY)) return tell(ScannerState.NoCamera)
        // This looks at more than the permission. Android also keeps a switch for each app and what it may use ("app
        // ops"), and it can be off for the camera while the permission counts as given. Opening the camera would then
        // fail with the same error as on a phone whose owner forbids the camera to all apps.
        if (!CameraPermission.isGiven(activity)) return tell(ScannerState.NotAllowed)
        tell(ScannerState.Opening)
        session = CameraSession(activity.applicationContext, picture, ::tell, listener::onText) { onPicture?.invoke(it) }
            .apply { open() }
    }

    private fun tell(new: ScannerState) {
        // While another app holds the camera, each new try would otherwise take the sentence about it away for a moment.
        if (new == state || new == ScannerState.Opening && state == ScannerState.NotFree) return
        state = new
        listener.onState(new)
    }

    private inner class ScannerView(context: Context) : FrameLayout(context) {
        /** Android calls this also when the whole page goes to the back, is taken apart, or the phone is locked. */
        override fun onVisibilityAggregated(isVisible: Boolean) {
            super.onVisibilityAggregated(isVisible)
            onScreen = isVisible
            refresh()
        }

        override fun onTouchEvent(event: MotionEvent): Boolean {
            if (event.action == MotionEvent.ACTION_UP) {
                performClick()
                session?.focus(event.x, event.y)
            }
            return true
        }

        // Lint wants to see it beside onTouchEvent. A click without a place has nothing to focus on.
        @SuppressLint("RedundantOverride")
        override fun performClick() = super.performClick()
    }
}
