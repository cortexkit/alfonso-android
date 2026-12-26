package io.cortexkit.alfonso.viewer.video

import android.media.MediaDataSource
import java.io.IOException
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.thread
import kotlin.concurrent.withLock

/** The player asks for up to 64 KB at a time. */
private const val MOST_AT_ONCE = 64 * 1024

/**
 * Carries the bytes from [VideoBytes] to Android's player, whose processes read and decode them. This process only
 * passes them on and never looks at them.
 *
 * Android's player waits for each answer and can do nothing else meanwhile, not even end. So the waiting for
 * [VideoBytes] happens on a thread of its own, and [abandon] sets the player free at once, whatever that thread does.
 */
internal class PatientBytes(
    private val bytes: VideoBytes,
    private val length: Long,
    /** Milliseconds that only go up. */
    private val clock: () -> Long,
    private val onFailed: () -> Unit,
) {
    private val lock = ReentrantLock()
    private val changed = lock.newCondition()

    /** What the player waits for: from where and how much. */
    private var asked: Pair<Long, Int>? = null
    private var answer = 0
    private var isOver = false
    private var since = 0L
    private var last = clock()

    // Its own buffer: a call that was given up may still write into it when the player's one is long used for something else.
    private val buffer = ByteArray(MOST_AT_ONCE)

    private val loader = thread(name = "video-bytes", isDaemon = true, block = ::load)

    /** What Android's player takes. */
    fun source() = object : MediaDataSource() {
        override fun getSize() = length
        override fun readAt(position: Long, into: ByteArray, offset: Int, size: Int) = read(position, into, offset, size)

        // Android calls it when the player lets go.
        override fun close() = abandon()
    }

    /** Fills [into] as far as there are bytes, and waits for them. -1 when there is none or won't be. */
    fun read(position: Long, into: ByteArray, offset: Int, size: Int): Int {
        var done = 0
        while (done < size) {
            val came = wait(position + done, minOf(size - done, MOST_AT_ONCE), into, offset + done)
            if (came < 0) break
            done += came
        }
        return if (done == 0 && size > 0) -1 else done
    }

    /** Asks for one piece and waits for it. -1 when there is nothing or there won't be. */
    private fun wait(position: Long, count: Int, into: ByteArray, offset: Int): Int = lock.withLock {
        if (isOver || length in 0..position) return -1
        asked = position to count
        since = clock()
        changed.signalAll()
        while (asked != null && !isOver) changed.awaitUninterruptibly()
        since = 0
        last = clock()
        if (isOver) return -1
        if (answer > 0) System.arraycopy(buffer, 0, into, offset, answer)
        answer
    }

    private fun load() {
        while (true) {
            val (position, count) = lock.withLock {
                while (asked == null && !isOver) changed.awaitUninterruptibly()
                if (isOver) return
                asked!!
            }
            val target = if (count == MOST_AT_ONCE) buffer else ByteArray(count)
            val came = try {
                bytes.fill(target, position)
            } catch (_: IOException) {
                return fail()
            } catch (_: InterruptedException) {
                return fail()
            }
            lock.withLock {
                if (isOver) return
                if (target !== buffer && came > 0) System.arraycopy(target, 0, buffer, 0, came)
                // Zero would be asked for again at once, for as long as it takes.
                answer = if (came <= 0) -1 else came
                asked = null
                changed.signalAll()
            }
        }
    }

    private fun fail() {
        lock.withLock {
            if (isOver) return
            isOver = true
        }
        // Before the player hears of it, because it then takes the video for finished or broken.
        onFailed()
        lock.withLock { changed.signalAll() }
    }

    /** For how long the player has been waiting for the same bytes, in milliseconds. 0 when it isn't. */
    fun waitsFor(): Long = lock.withLock { if (since == 0L) 0 else maxOf(1, clock() - since) }

    /** For how long it hasn't asked for anything. */
    fun restsFor(): Long = lock.withLock { if (since != 0L) 0 else clock() - last }

    /** The player gets no byte any more and stops waiting. */
    fun abandon() {
        lock.withLock {
            isOver = true
            changed.signalAll()
        }
        loader.interrupt()
    }
}
