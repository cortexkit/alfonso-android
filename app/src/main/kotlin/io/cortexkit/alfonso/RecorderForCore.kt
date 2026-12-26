package io.cortexkit.alfonso

import android.app.Application
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnVoice
import io.cortexkit.alfonso.bridge.RecorderOrder
import io.cortexkit.alfonso.bridge.voice.RecordingId
import io.cortexkit.alfonso.voice.Recorder
import io.cortexkit.alfonso.voice.RecordingEnd
import io.cortexkit.alfonso.voice.Why
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch

/**
 * Gives the core's orders to the recorder, and tells the core how each recording has ended. It decides nothing: whether something may be
 * recorded is the core's business, and what ends a recording from outside is the recorder's.
 *
 * There is one for the life of the app, and each core gets the same. When a core ends in the middle of a recording, the bridge gives the
 * order to stop, and the file stays for the next one.
 *
 * @param start begins a recording into a new file, and gives what stops it.
 */
class RecorderForCore internal constructor(
    private val start: (File, Recorder.Listener) -> () -> Unit,
    private val say: (OnVoice) -> Unit,
) {
    /**
     * What the page with the field does while something is recorded. All of it is said on the main thread.
     *
     * That page also asks for the microphone, with `voice.MicrophonePermission`, before it gives [OnVoice.Begin].
     */
    interface Page {
        /** How loud it is, from 0 to 1, ten times a second. */
        fun onLevel(recording: RecordingId, level: Float)

        /**
         * The recording is over, or has never begun. The page tells its `voice.Hold`: `timeIsUp()` after [Why.TimeIsUp], and `ended()`
         * after everything else that nobody has asked for.
         *
         * **The page hears it before the core does.** After ten minutes only the page knows whether the finger is still on the button. So it
         * gives what `timeIsUp()` says at once, in this function, and what comes later counts for nothing.
         */
        fun onEnd(recording: RecordingId, end: RecordingEnd)
    }

    /** The page that is on the screen. It sets this when it starts, and null when it stops. Without one everything is recorded all the same. */
    var page: Page? = null

    /** What stops each recording that has begun. The orders come on another thread than the ends, so it's used only with its own lock. */
    private val stops = HashMap<RecordingId, () -> Unit>()

    /**
     * Does these orders for as long as the process lives. Each one is done on the thread that gives it, before anything else happens there:
     * a stop waits neither for a busy main thread nor for a free one.
     */
    internal fun follow(orders: Flow<RecorderOrder>) {
        CoroutineScope(Dispatchers.Unconfined).launch { orders.collect(::give) }
    }

    private fun give(order: RecorderOrder) {
        when (order) {
            // With the lock, because the recording can end before its stop is written down here.
            is RecorderOrder.Record -> synchronized(stops) { stops[order.recording] = start(File(order.file), Ends(order.recording)) }
            // Never `discard`: only the core deletes files.
            is RecorderOrder.Stop -> takeStop(order.recording)?.invoke()
        }
    }

    private fun takeStop(recording: RecordingId) = synchronized(stops) { stops.remove(recording) }

    private inner class Ends(private val recording: RecordingId) : Recorder.Listener {
        override fun onLevel(level: Float) {
            page?.onLevel(recording, level)
        }

        override fun onEnd(end: RecordingEnd) {
            takeStop(recording)
            page?.onEnd(recording, end)
            end.forCore(recording).forEach(say)
        }
    }
}

/** What the core hears of this end, one after the other. */
internal fun RecordingEnd.forCore(recording: RecordingId): List<OnVoice> = when (this) {
    is RecordingEnd.NotBegun -> listOf(OnVoice.NoMicrophone(recording))
    RecordingEnd.Discarded -> listOf(OnVoice.IsOff(recording))
    is RecordingEnd.Kept -> when (why) {
        // The core knows of the first, and of the second the page has just told it. Without a page, `IsOff` alone counts as cut off.
        Why.Asked, Why.TimeIsUp -> listOf(OnVoice.IsOff(recording))
        Why.Call, Why.MicrophoneTaken, Why.SoundTaken, Why.LeftScreen, Why.StorageFull, Why.MicrophoneFails, Why.NotAllowed,
        Why.NoMicrophone, Why.AnotherRuns, Why.FileExists, is Why.Other,
        -> listOf(OnVoice.CutOff(recording), OnVoice.IsOff(recording))
    }
}

/** Makes the app's one recorder. In `Application.onCreate`, before the first screen, because it counts the screens. */
internal fun recorderFor(application: Application, core: Core): RecorderForCore {
    val recorder = Recorder(application)
    val its = RecorderForCore({ file, listener -> recorder.start(file, listener)::stop }) { core.command(Kind.Voice(it)) }
    its.follow(core.recorderOrders)
    return its
}
