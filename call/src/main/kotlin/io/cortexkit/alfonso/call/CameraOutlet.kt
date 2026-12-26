package io.cortexkit.alfonso.call

import org.webrtc.CapturerObserver
import org.webrtc.VideoFrame

/**
 * The voice gets one picture in this many milliseconds, as from the iPhone. It looks at what is held in front of the camera and
 * needs no film, and a cheap phone has the time for the sound instead.
 */
internal const val PICTURE_PAUSE = 1_000L

/**
 * Stands between the camera and WebRTC. The person's own small picture gets every frame, because it never leaves the phone. What
 * goes out passes the gate first.
 *
 * WebRTC calls it on the thread of the camera.
 */
internal class CameraOutlet(
    private val call: CallNumber,
    private val gate: HeldGate,
    private val steady: () -> Long,
    private val onFirst: () -> Unit,
    private val show: (VideoFrame) -> Unit,
    private val send: (VideoFrame) -> Unit,
) : CapturerObserver {
    private var hasPicture = false
    private var lastSent: Long? = null

    override fun onFrameCaptured(frame: VideoFrame) {
        if (!hasPicture) {
            hasPicture = true
            onFirst()
        }
        show(frame)
        if (!gate.letsPicture(call)) return
        val now = steady()
        val last = lastSent
        if (last != null && now - last < PICTURE_PAUSE) return
        lastSent = now
        send(frame)
    }

    // That the camera has opened says nothing yet. Only a picture does.
    override fun onCapturerStarted(success: Boolean) = Unit

    override fun onCapturerStopped() = Unit
}
