package io.cortexkit.alfonso.voice

import java.io.Closeable
import java.io.File
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executor
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference

/** What was heard goes into the file after so many milliseconds. Twice in a tenth of a second, because no more may ever be missing. */
internal const val ROUND = 50L

/**
 * After so many silenced rounds in a row, the microphone counts as taken away. A single one isn't enough: Android can say so for a
 * moment while it still works out who may listen.
 */
private const val SILENT_ROUNDS = 4

/** Without a single sample for three seconds, the microphone hangs. */
private const val EMPTY_ROUNDS = 60

/** How much room there is, is looked at once a second. */
private const val ROOM_ROUNDS = 20

/** The phone's microphone. A test has one that is slow, stops, or is taken away. */
internal interface Microphone {
    /** Switches it on. When that fails, it throws and has let go of everything. */
    fun open(): OpenMicrophone
}

/** All of it is used from one thread. */
internal interface OpenMicrophone : Closeable {
    /** Whether Android gives silence in place of the sound, because something else may listen and we may not. */
    val isSilenced: Boolean

    /** Fills [sound] with whole samples that were heard since the last time. Never waits. Returns the count of bytes, or 0. */
    fun read(sound: ByteArray): Int
}

/** Asks other apps to be quiet. */
internal interface Quiet {
    /** The others go on after the result is closed. A no is no hindrance: it's only less quiet then. */
    fun ask(onTaken: () -> Unit): Closeable
}

internal class RecorderParts(
    val microphone: Microphone,
    val quiet: Quiet,
    val storage: Storage,
    val isCall: () -> Boolean,
    /** Waits for one round, or until the latch is open. */
    val pause: (CountDownLatch) -> Unit = { it.await(ROUND, TimeUnit.MILLISECONDS) },
)

/**
 * One recording. [run] does all of it from the beginning to the end on one thread, so that nothing can be let go twice or forgotten.
 * From outside it can only be asked to end. The first reason counts.
 */
internal class Recording(
    private val file: File,
    private val parts: RecorderParts,
    private val listener: Recorder.Listener,
    private val onMainThread: Executor,
) : Runnable {
    private val reason = AtomicReference<Why?>()
    private val wake = CountDownLatch(1)
    @Volatile private var isUnwanted = false
    private val meter = Meter { level ->
        // Whoever has stopped a recording has taken the line away already.
        onMainThread.execute { if (!isOver) listener.onLevel(level) }
    }

    /** It has ended or is just about to, and hears nothing new. */
    val isOver get() = reason.get() != null

    fun end(why: Why) {
        reason.compareAndSet(null, why)
        wake.countDown()
    }

    fun discard() {
        isUnwanted = true
        end(Why.Asked)
    }

    override fun run() {
        var wav: WavFile? = null
        var wasSilenced = false
        try {
            if (!isOver) {
                parts.quiet.ask(onTaken = { end(Why.SoundTaken) }).use {
                    // The microphone comes before the file: it keeps what is said while a slow storage makes the file.
                    parts.microphone.open().use { microphone ->
                        val new = WavFile.create(parts.storage, file)
                        wav = new
                        wasSilenced = listen(microphone, new)
                    }
                }
            }
            // Whoever stops a recording wants to read its file next. So there is one, even if the microphone wasn't on yet.
            if (reason.get() == Why.Asked && wav == null && !isUnwanted) wav = WavFile.create(parts.storage, file)
        } catch (e: Throwable) {
            // Errors, too: a recording whose end isn't told would keep the screen waiting for ever.
            end(whyOf(e))
        }
        val end = finish(wav, wasSilenced && !meter.hasHeard)
        onMainThread.execute { listener.onEnd(end) }
    }

    /** Returns when somebody or something has ended it. Says whether Android gave nothing but silence at the end. */
    private fun listen(microphone: OpenMicrophone, wav: WavFile): Boolean {
        val sound = ByteArray(SAMPLES_A_SECOND / 5 * BYTES_A_SAMPLE)
        var rounds = 0
        var silent = 0
        var empty = 0
        while (true) {
            // Looked at before reading, so that the last words before a stop are still taken.
            val isLast = isOver
            if (isUnwanted) return false
            val hasSound = takeAll(microphone, wav, sound)
            if (isLast) return microphone.isSilenced
            rounds++
            silent = if (microphone.isSilenced) silent + 1 else 0
            empty = if (hasSound) 0 else empty + 1
            when {
                wav.left == 0L -> end(Why.TimeIsUp)
                silent == SILENT_ROUNDS -> end(Why.MicrophoneTaken)
                empty == EMPTY_ROUNDS -> end(Why.MicrophoneFails)
                rounds % ROOM_ROUNDS == 0 && !wav.hasRoom -> end(Why.StorageFull)
                else -> parts.pause(wake)
            }
        }
    }

    private fun takeAll(microphone: OpenMicrophone, wav: WavFile, sound: ByteArray): Boolean {
        var hasSound = false
        do {
            val count = microphone.read(sound)
            val fits = minOf(count.toLong(), wav.left).toInt()
            if (fits > 0) {
                hasSound = true
                wav.add(sound, fits)
                meter.hear(sound, fits)
            }
        } while (count == sound.size && wav.left > 0)
        return hasSound
    }

    private fun finish(wav: WavFile?, hasOnlySilence: Boolean): RecordingEnd {
        val why = theCallBehind(reason.get()!!)
        val hasSomething = wav != null && (why == Why.Asked || !wav.isEmpty && !hasOnlySilence)
        wav?.close(isNeeded = hasSomething && !isUnwanted)
        // Read only once: it can change at any moment, and what is told has to be what became of the file.
        val isDiscarded = isUnwanted
        val isKept = hasSomething && !isDiscarded
        if (wav != null && !isKept) file.delete()
        return when {
            isDiscarded -> RecordingEnd.Discarded
            isKept -> RecordingEnd.Kept(why)
            else -> RecordingEnd.NotBegun(why)
        }
    }

    /** Android says only that the sound or the microphone is gone. Whether that's a call, it says a moment later and only when asked. */
    private fun theCallBehind(why: Why) =
        if ((why == Why.SoundTaken || why == Why.MicrophoneTaken) && parts.isCall()) Why.Call else why
}
