package io.cortexkit.alfonso.scan

/** A code that was away for so long, in milliseconds, counts as shown anew. */
private const val AWAY = 2_000L

/**
 * A camera reads the same code many times in a second, and the page should hear of it once. It hears of it again
 * only after another code was read, or after two seconds in which nothing was read.
 */
internal class OnceEach {
    private var last: String? = null
    private var lastSeen = 0L

    /** Whether the page has to hear of [text], which was read at this moment. [now] is in milliseconds and only goes forward. */
    fun isNew(text: String, now: Long): Boolean {
        val again = text == last && now - lastSeen < AWAY
        last = text
        lastSeen = now
        return !again
    }
}
