package io.cortexkit.alfonso.written

import android.animation.ValueAnimator

/** How new words come in: from a third of their strength to all of it. They stand at their place from the beginning, so nothing moves. */
object Fading {
    /** In milliseconds. */
    const val TIME = 180L

    /**
     * How strong words are that came at the moment [since], both on the clock of the display. With "Remove animations" they are there at once.
     */
    fun strength(since: Long, now: Long): Float {
        val gone = now - since
        if (gone >= TIME || !ValueAnimator.areAnimatorsEnabled()) return 1f
        return LEAST + (1 - LEAST) * maxOf(0L, gone) / TIME
    }

    private const val LEAST = 1f / 3
}
