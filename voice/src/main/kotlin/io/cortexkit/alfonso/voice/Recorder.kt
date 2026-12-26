package io.cortexkit.alfonso.voice

import android.app.Application
import java.io.File
import java.util.concurrent.Executor

/**
 * Records what a person says into a WAV file: 16,000 samples a second with 16 bits, one channel. The file is written while it
 * records and is complete at every moment, so an end of the app costs no more than the last tenth of a second.
 *
 * It decides by itself only when it can't go on: somebody calls, something else takes the microphone, the app leaves the screen,
 * the storage is full, or ten minutes are over. The file then stays, and [Listener.onEnd] says why. Who begins and ends a recording,
 * and what becomes of the file, is the business of the caller.
 *
 * **Make one for the whole app, in `Application.onCreate`,** before the first screen starts. It counts the screens to know whether
 * the app is in front, and it makes sure that two recordings never run at once.
 *
 * Its functions can be called from any thread and return at once.
 */
class Recorder internal constructor(
    private val parts: RecorderParts,
    private val onVoiceThread: Executor,
    private val onMainThread: Executor,
) {
    constructor(application: Application) : this(partsOf(application), voiceThread, MainThread) {
        application.registerActivityLifecycleCallbacks(ScreenCounter(Screens(MainThread::later, ::screenIs)))
    }

    /** Everything is said on the main thread. */
    interface Listener {
        /** How loud it is, from 0 to 1, ten times for each second of sound. None comes after [Running.stop] or [onEnd]. */
        fun onLevel(level: Float)

        /** Said exactly once for each [start], also when nothing has begun. The microphone is off and the file closed by then. */
        fun onEnd(end: RecordingEnd)
    }

    private val lock = Any()
    private var isOnScreen = false
    private var last: Recording? = null

    /**
     * Begins at once, into a new file. Its folder is made if it's missing. When the one before was stopped but still writes its
     * end, this one waits for it. When another one runs, that one goes on, and this one ends with [Why.AnotherRuns].
     */
    fun start(file: File, listener: Listener): Running {
        val new = Recording(file, parts, listener, onMainThread)
        val hindrance = synchronized(lock) {
            when {
                last?.isOver == false -> Why.AnotherRuns
                !isOnScreen -> Why.LeftScreen
                else -> null.also { last = new }
            }
        }
        if (hindrance == null) {
            onVoiceThread.execute(new)
        } else {
            // Not on the other thread, where it would wait for the one that runs. One that has ended already only says so.
            new.end(hindrance)
            onMainThread.execute(new)
        }
        return Running(new)
    }

    internal fun screenIs(there: Boolean) = synchronized(lock) {
        isOnScreen = there
        if (!there) last?.end(Why.LeftScreen)
    }
}

/** A recording that was started. After its end, both functions do nothing. */
class Running internal constructor(private val recording: Recording) {
    /** Everything that was said until now is in the file when [Recorder.Listener.onEnd] comes. */
    fun stop() = recording.end(Why.Asked)

    /** Also deletes the file. When it comes after [stop] and the file is finished already, the file stays. */
    fun discard() = recording.discard()
}
