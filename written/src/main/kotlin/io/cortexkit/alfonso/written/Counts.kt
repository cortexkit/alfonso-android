package io.cortexkit.alfonso.written

import java.util.concurrent.atomic.AtomicInteger

/**
 * How much was done, for the tests: work is counted there and never timed. In the app [now] is always null, and then nothing is counted.
 *
 * @property blocks measured: those of a text itself, not the ones inside of them.
 * @property texts of which every letter was measured. A long text counts once for each of its parts.
 * @property lay texts that were broken into lines.
 */
internal class Counts {
    val blocks = AtomicInteger()
    val texts = AtomicInteger()
    val lay = AtomicInteger()

    /** Blocks that Android couldn't measure, so that only their plain words are there. */
    val troubles = AtomicInteger()

    // Only on the main thread.
    var pieces = 0
    var lines = 0
    var spans = 0

    /** Texts that got other colors. */
    var dressed = 0

    fun reset() {
        blocks.set(0)
        texts.set(0)
        lay.set(0)
        troubles.set(0)
        pieces = 0
        lines = 0
        spans = 0
        dressed = 0
    }

    companion object {
        @Volatile
        var now: Counts? = null
    }
}
