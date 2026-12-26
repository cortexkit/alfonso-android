package io.cortexkit.alfonso.voice

import java.io.Closeable
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.ConcurrentLinkedQueue
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue

/** The samples that a microphone hears while the recorder waits once. */
internal const val ROUND_SAMPLES = (ROUND * SAMPLES_A_SECOND / 1000).toInt()

/** The sample at this place. Each one says where it belongs, so a hole, a repetition or a mix-up is seen. */
internal fun sampleAt(place: Long) = (place % 30_011 + 1).toInt().toShort()

/** A microphone that hears only as much as a test lets it. */
internal class MadeUpMicrophone : Microphone {
    val opened = AtomicInteger()
    val closed = AtomicInteger()
    val openAtOnce = AtomicInteger()
    val mostAtOnce = AtomicInteger()

    /** So much was said since the microphone went on. */
    val said = AtomicLong()
    @Volatile var isSilenced = false
    var onOpen: () -> Unit = {}
    var onRead: () -> Unit = {}
    var onClose: () -> Unit = {}

    /** The most samples that one reading gives. */
    var most = Int.MAX_VALUE

    override fun open(): OpenMicrophone {
        onOpen()
        opened.incrementAndGet()
        mostAtOnce.accumulateAndGet(openAtOnce.incrementAndGet(), ::maxOf)
        said.set(0)
        return Open()
    }

    private inner class Open : OpenMicrophone {
        private var taken = 0L
        override val isSilenced get() = this@MadeUpMicrophone.isSilenced

        override fun read(sound: ByteArray): Int {
            onRead()
            val count = minOf(said.get() - taken, sound.size / 2L, most.toLong()).toInt()
            val into = ByteBuffer.wrap(sound).order(ByteOrder.LITTLE_ENDIAN)
            repeat(count) {
                val sample = sampleAt(taken++)
                into.putShort(if (isSilenced) 0 else sample)
            }
            return count * 2
        }

        override fun close() {
            openAtOnce.decrementAndGet()
            closed.incrementAndGet()
            onClose()
        }
    }
}

internal class MadeUpQuiet : Quiet {
    val asked = AtomicInteger()
    val givenBack = AtomicInteger()
    @Volatile var take: () -> Unit = {}

    override fun ask(onTaken: () -> Unit): Closeable {
        asked.incrementAndGet()
        take = onTaken
        return Closeable { givenBack.incrementAndGet() }
    }
}

/** Real files, on a storage that can become full and that shows each single write. */
internal class MadeUpStorage : Storage {
    /** So many bytes of sound still go in. Of the write that is too large, a part goes in all the same, as on a real one. */
    @Volatile var room = Long.MAX_VALUE
    @Volatile var hasSpare = true
    var onCreate: () -> Unit = {}
    var afterWrite: (File) -> Unit = {}
    var onSync: () -> Unit = {}

    override fun create(file: File): Place {
        onCreate()
        val real = Disk.create(file)
        return object : Place by real {
            override val hasRoom get() = hasSpare

            override fun sync() {
                onSync()
                real.sync()
            }

            override fun write(at: Long, bytes: ByteArray, count: Int) {
                if (at > 0) {
                    if (count > room) {
                        real.write(at, bytes, room.toInt())
                        room = 0
                        throw Hindrance(Why.StorageFull)
                    }
                    room -= count
                }
                real.write(at, bytes, count)
                afterWrite(file)
            }
        }
    }
}

/** Everything that a listener hears. */
internal class Heard(private val phone: MadeUpPhone? = null) : Recorder.Listener {
    val levels = ConcurrentLinkedQueue<Float>()
    val ends = ConcurrentLinkedQueue<RecordingEnd>()
    val end: RecordingEnd get() = ends.single()
    @Volatile var levelsAfterEnd = 0

    override fun onLevel(level: Float) {
        if (ends.isNotEmpty()) levelsAfterEnd++
        levels += level
    }

    override fun onEnd(end: RecordingEnd) {
        // The end is only told when the next app can have the microphone.
        phone?.let { assertEquals(it.microphone.opened.get(), it.microphone.closed.get()) }
        ends += end
    }
}

/**
 * A phone without threads and without time. [Recorder.start] only puts the work aside, [goOn] does it, and in each pause of the
 * recorder a twentieth of a second is said and [inRound] is called.
 */
internal class MadeUpPhone(val file: File) {
    val microphone = MadeUpMicrophone()
    val quiet = MadeUpQuiet()
    val storage = MadeUpStorage()
    var isCall = false
    var saidInRound = ROUND_SAMPLES
    var inRound: (Int) -> Unit = {}
    private var rounds = 0
    private val work = ArrayDeque<Runnable>()

    val recorder = Recorder(
        RecorderParts(microphone, quiet, storage, isCall = { isCall }) {
            microphone.said.addAndGet(saidInRound.toLong())
            inRound(++rounds)
            check(rounds < 20_000) { "nothing ends this recording" }
        },
        onVoiceThread = { work += it },
        onMainThread = { it.run() },
    ).apply { screenIs(true) }

    fun goOn() {
        while (work.isNotEmpty()) work.removeFirst().run()
    }
}

/**
 * Reads a file as strictly as a player would, and compares each sample with what was said. Returns the count of samples that its
 * size stands for, which is what the core counts.
 */
internal fun samplesIn(file: File): Long = samplesIn(file.readBytes())

/** The count of samples that the header names, which is where a player stops. */
internal fun samplesNamedIn(file: File): Long =
    ByteBuffer.wrap(file.readBytes()).order(ByteOrder.LITTLE_ENDIAN).getInt(40) / 2L

internal fun samplesIn(bytes: ByteArray): Long {
    val from = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
    fun text() = String(ByteArray(4).also(from::get))
    assertTrue("a whole header", bytes.size >= 44)
    assertEquals("RIFF", text())
    val all = from.getInt()
    assertEquals("WAVE", text())
    assertEquals("fmt ", text())
    assertEquals(16, from.getInt())
    assertEquals("not compressed", 1, from.getShort().toInt())
    assertEquals("channels", 1, from.getShort().toInt())
    assertEquals("samples a second", 16_000, from.getInt())
    assertEquals("bytes a second", 32_000, from.getInt())
    assertEquals("bytes in a sample", 2, from.getShort().toInt())
    assertEquals("bits in a sample", 16, from.getShort().toInt())
    assertEquals("data", text())
    val sound = from.getInt()
    assertEquals(36 + sound, all)
    assertTrue("the header names no more than there is", sound <= bytes.size - 44)
    assertEquals("whole samples", 0, sound % 2)
    val samples = (bytes.size - 44) / 2
    for (place in 0L until samples) {
        val sample = from.getShort()
        if (sample != sampleAt(place)) assertEquals("the sample at $place", sampleAt(place), sample)
    }
    return samples.toLong()
}
