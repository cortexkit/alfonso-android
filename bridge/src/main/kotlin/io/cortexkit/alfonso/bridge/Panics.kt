package io.cortexkit.alfonso.bridge

/** How the next core is opened after a panic. */
internal sealed interface Reopening {
    /** @property wait how long to wait before. */
    data class Open(val wait: Long, val freshCache: Boolean) : Reopening

    /** Not at all. The page stays, and the person can start the app again. */
    data object Stay : Reopening
}

/**
 * Keeps a panic that comes back from turning in circles. The most likely cause of one is a damaged page on the storage.
 * So the third time within ten minutes, the next core begins with an empty cache: it throws away the answers of the
 * computers that the phone has kept. They can all be read again.
 */
internal class Panics {
    /** The last ones, on [Phone.steady]. */
    private val before = ArrayDeque<Long>()

    fun next(now: Long): Reopening {
        before.removeAll { now - it >= TOGETHER }
        val wait = if (before.lastOrNull()?.let { now - it < SOON } == true) PAUSE else 0
        before.addLast(now)
        return if (before.size > 3) Reopening.Stay else Reopening.Open(wait, freshCache = before.size == 3)
    }

    private companion object {
        const val SOON = 60_000L
        const val PAUSE = 5_000L
        const val TOGETHER = 600_000L
    }
}
