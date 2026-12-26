package io.cortexkit.alfonso.viewer.video

import java.io.IOException

/** Where the bytes of a video come from. They may still be on their way to the phone. */
fun interface VideoBytes {
    /**
     * Fills [into] with the bytes of the video from [at] on, and waits until there is at least one. Whatever is asked
     * for here is needed at once, so it's what should be loaded next.
     *
     * It's called on a thread that is there for nothing else. When the person has moved on to another place, that thread
     * is interrupted, and the next call can come on another thread before this one has returned.
     *
     * @return how many bytes were written to the start of [into], or -1 when the video ends before [at].
     * @throws IOException when these bytes will never come. The video ends with [VideoState.StoppedLoading] then.
     */
    @Throws(IOException::class)
    fun fill(into: ByteArray, at: Long): Int
}
