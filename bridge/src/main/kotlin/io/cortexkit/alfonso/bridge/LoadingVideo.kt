package io.cortexkit.alfonso.bridge

import java.io.IOException
import java.io.InterruptedIOException

/**
 * The bytes of the video on the page of a document, which may still be on their way, see [Core.video]. What is asked for here is loaded
 * next. The core keeps nothing of it in memory, and nobody has to close it.
 */
class LoadingVideo internal constructor(private val library: Library, private val number: Long) {
    /**
     * Fills [into] with the bytes from [at] on, at most 64 KB, and waits until there is at least one. For a thread that is there for
     * nothing else. To let go of it, interrupt it.
     *
     * @return how many bytes were written to the start of [into], or -1 when the video ends before [at].
     * @throws IOException when these bytes will never come: the page is closed or was tried again, the video is damaged, or the phone can't
     *   store it. The page says which.
     */
    @Throws(IOException::class)
    fun fill(into: ByteArray, at: Long): Int {
        while (true) {
            // A thread that waits in Rust can't be interrupted, so it only waits for a moment at a time.
            if (Thread.interrupted()) throw InterruptedIOException()
            when (val filled = library.fillVideo(number, into, at, PATIENCE)) {
                NOT_YET -> {}
                IS_OVER -> throw IOException("the rest of the video will never come")
                else -> return filled
            }
        }
    }

    internal companion object {
        /** Milliseconds. */
        private const val PATIENCE = 200L

        /** The answers that are no count of bytes. `rust/phone-jni/src/bridge.rs` has the same numbers. */
        const val NOT_YET = 0
        const val AT_THE_END = -1
        const val IS_OVER = -2
    }
}
