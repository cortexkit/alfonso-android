package io.cortexkit.alfonso

import org.junit.Assert.assertEquals
import org.junit.Test

class PictureRateTest {
    private fun shows(id: Int, rate: Float, wide: Int = 720) = DisplayShows(id, wide, high = 1_640, rate)

    @Test
    fun `the way closest to 60 is taken, and never one of another size`() {
        val now = shows(3, 120f)
        fun taken(vararg all: DisplayShows) = sixtyOf(now, all.toList())
        assertEquals(2, taken(shows(1, 90f), shows(2, 60.000004f), now, shows(4, 60f, wide = 540)))
        assertEquals("a display that knows only its own rate", 3, taken(now))
    }

    @Test
    fun `a phone with 4 GB counts as weak, and one with 6 doesn't`() =
        assertEquals(listOf(true, true, false), listOf(2_830_000L, 3_820_000, 5_630_000).map { isWeak(it * 1_024) })
}
