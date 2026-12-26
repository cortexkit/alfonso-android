package io.cortexkit.alfonso.measured

import android.os.Build
import android.os.Handler
import android.os.HandlerThread
import android.view.FrameMetrics
import android.view.Window
import java.io.File

/**
 * Collects every frame of a window, because the limits need single frames: the longest gap, and two late frames in a row.
 *
 * All memory is taken before a scene starts. While it runs, a frame costs three numbers in an array, written on a thread of its own.
 */
internal class FrameLog(private val window: Window) {
    private val thread = HandlerThread("frame-log").apply { start() }
    private val handler = Handler(thread.looper)
    private val values = LongArray(CAPACITY * FIELDS)
    private var frames = 0

    /** Frames that Android didn't report, or for which there was no place left. */
    private var lost = 0
    private var isListening = false

    private val listener = Window.OnFrameMetricsAvailableListener { _, metrics, dropped ->
        lost += dropped
        if (frames == CAPACITY) lost++ else {
            val at = frames++ * FIELDS
            values[at] = metrics.getMetric(FrameMetrics.INTENDED_VSYNC_TIMESTAMP)
            values[at + 1] = metrics.getMetric(FrameMetrics.TOTAL_DURATION)
            // Before Android 12 a frame doesn't say when it was due. The report then takes the time between two frames.
            values[at + 2] = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) metrics.getMetric(FrameMetrics.DEADLINE) else 0
        }
    }

    /** Forgets everything and records from the next frame on. Main thread. */
    fun start() {
        handler.post {
            frames = 0
            lost = 0
        }
        // Android throws when a listener is removed that isn't there, and calls it twice when it's added twice.
        if (!isListening) window.addOnFrameMetricsAvailableListener(listener, handler)
        isListening = true
    }

    /** Stops recording and writes [file] with [notes] at its top, then calls [written] on another thread, with false when the file can't be written. */
    fun stop(file: File, notes: Map<String, Any>, written: (Boolean) -> Unit) {
        // Android reports a frame a moment after it was drawn.
        handler.postDelayed({
            if (isListening) window.removeOnFrameMetricsAvailableListener(listener)
            isListening = false
            written(runCatching { write(file, notes) }.isSuccess)
        }, LATE_REPORTS_MS)
    }

    private fun write(file: File, notes: Map<String, Any>) = file.bufferedWriter().use { out ->
        for ((name, value) in notes + ("lost" to lost)) out.append("# $name=$value\n")
        out.append("intended_vsync_ns,total_ns,deadline_ns\n")
        for (frame in 0 until frames) {
            val at = frame * FIELDS
            out.append("${values[at]},${values[at + 1]},${values[at + 2]}\n")
        }
    }

    fun close() = thread.quitSafely()

    private companion object {
        /** More than two minutes at 120 frames a second. */
        const val CAPACITY = 16_384
        const val FIELDS = 3
        const val LATE_REPORTS_MS = 250L
    }
}
