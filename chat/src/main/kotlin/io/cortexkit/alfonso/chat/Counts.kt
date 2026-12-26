package io.cortexkit.alfonso.chat

import java.util.concurrent.atomic.AtomicInteger

/**
 * How much was done, for the tests: work is counted there and never timed. In the app [now] is always null.
 *
 * @property rows rows of the core that were made into pieces.
 * @property blocks blocks of their words that were measured.
 * @property onMain texts that were measured on the main thread, which must never be.
 * @property composed pieces that were composed. Only on the main thread.
 */
internal class Counts {
    val rows = AtomicInteger()
    val blocks = AtomicInteger()
    val onMain = AtomicInteger()
    var composed = 0

    fun reset() {
        rows.set(0)
        blocks.set(0)
        onMain.set(0)
        composed = 0
    }

    companion object {
        @Volatile
        var now: Counts? = null
    }
}
