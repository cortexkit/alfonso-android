package io.cortexkit.alfonso.bridge

import org.junit.Assert.assertEquals
import org.junit.Test

class PanicsTest {
    private val panics = Panics()

    @Test
    fun `at once, after five seconds, without the old answers, and then not at all`() {
        assertEquals(Reopening.Open(0, freshCache = false), panics.next(0))
        assertEquals(Reopening.Open(5_000, freshCache = false), panics.next(59_999))
        assertEquals(Reopening.Open(0, freshCache = true), panics.next(200_000))
        assertEquals(Reopening.Stay, panics.next(599_999))
    }

    @Test
    fun `what is ten minutes ago doesn't count`() {
        panics.next(0)
        panics.next(100_000)
        assertEquals(Reopening.Open(0, freshCache = false), panics.next(600_000))
    }
}
