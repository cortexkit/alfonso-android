package io.cortexkit.alfonso.viewer

import io.cortexkit.alfonso.viewer.video.VideoBytes
import java.io.File
import java.io.IOException
import java.util.concurrent.CopyOnWriteArrayList

/** A file whose bytes are there only as far as the test says. */
internal class TestBytes(file: File) : VideoBytes {
    val content = file.readBytes()

    /** Where the player has asked, in the order in which it did. */
    val asked = CopyOnWriteArrayList<Long>()

    /** For each byte whether it's there. */
    @Volatile var isThere: (Long) -> Boolean = { true }
    @Volatile var isBroken = false

    /** So long each new piece of 4 KB takes. */
    @Volatile var delay = 0L
    private val loaded = HashSet<Long>()

    override fun fill(into: ByteArray, at: Long): Int {
        asked += at
        if (at >= content.size) return -1
        if (delay > 0 && synchronized(loaded) { loaded.add(at / 4096) }) Thread.sleep(delay)
        while (!isThere(at)) {
            if (isBroken) throw IOException("on purpose")
            // Being interrupted ends it, as it should.
            Thread.sleep(10)
        }
        var count = 1
        while (count < into.size && at + count < content.size && isThere(at + count)) count++
        System.arraycopy(content, at.toInt(), into, 0, count)
        return count
    }
}
