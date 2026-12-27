package io.cortexkit.alfonso.bridge

/**
 * The functions of the Rust core. The real ones are [NativeLibrary]; tests bring their own.
 *
 * Every array belongs to whoever has made it. The library keeps none and changes none.
 */
internal interface Library {
    /** Opens a core and always gives a number. What went wrong is told by the first [nextBatch]. */
    fun open(opening: ByteArray): Long

    /** Ends a core and waits until its threads are gone, at most two seconds. */
    fun close(handle: Long)

    /** Returns at once and says nothing: the answer is a reply. */
    fun command(handle: Long, id: Long, command: ByteArray)

    /**
     * Waits for the next thing. In front it returns within 20 seconds even when nothing has happened.
     *
     * @param again the page that has to come whole, or nothing.
     */
    fun nextBatch(handle: Long, again: ByteArray): ByteArray

    /** Returns at once. */
    fun signal(handle: Long, signal: ByteArray)

    /** Waits up to 30 seconds for a file of the page of the web that is open. Empty when it isn't to be had. */
    fun pageFile(handle: Long, page: Long, file: Long): ByteArray

    /** The number of the video of this page, or 0 when it has none. The next "Try again" gives it another one. */
    fun video(handle: Long, page: Long): Long

    /**
     * Fills [into] with bytes of a video from [at] on, and waits up to so many milliseconds for the first one.
     *
     * @return how many, or one of the numbers in [LoadingVideo].
     */
    fun fillVideo(video: Long, into: ByteArray, at: Long, patience: Long): Int

    // The five below are for alerts, and no core has to run for them. See [AlertFile]. The folder is that of `alerts.db`.

    /** Null when there's no key. */
    fun alertKey(folder: String, appVersion: String): ByteArray?

    /** The answer is an [AlertSays], also after a panic. */
    fun alert(folder: String, appVersion: String, arrived: ByteArray, key: ByteArray?, now: Long): ByteArray
    fun alertDone(folder: String, appVersion: String, receipt: Long)

    /** The ticket is a text in UTF-8, and it can be anything, because it comes from an intent. Null when nobody knows it. */
    fun tap(folder: String, appVersion: String, ticket: ByteArray): ByteArray?
    fun wasOpened(folder: String, appVersion: String, ticket: ByteArray)
}

/** The Rust side is `rust/phone-jni/src/java.rs`. */
internal object NativeLibrary : Library {
    init {
        System.loadLibrary("phone_jni")
    }

    external override fun open(opening: ByteArray): Long
    external override fun close(handle: Long)
    external override fun command(handle: Long, id: Long, command: ByteArray)
    external override fun nextBatch(handle: Long, again: ByteArray): ByteArray
    external override fun signal(handle: Long, signal: ByteArray)
    external override fun pageFile(handle: Long, page: Long, file: Long): ByteArray
    external override fun video(handle: Long, page: Long): Long
    external override fun fillVideo(video: Long, into: ByteArray, at: Long, patience: Long): Int
    external override fun alertKey(folder: String, appVersion: String): ByteArray?
    external override fun alert(folder: String, appVersion: String, arrived: ByteArray, key: ByteArray?, now: Long): ByteArray
    external override fun alertDone(folder: String, appVersion: String, receipt: Long)
    external override fun tap(folder: String, appVersion: String, ticket: ByteArray): ByteArray?
    external override fun wasOpened(folder: String, appVersion: String, ticket: ByteArray)
}
