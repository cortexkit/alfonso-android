package io.cortexkit.alfonso.scan

import org.junit.Assert.assertEquals
import org.junit.Test

class OnceEachTest {
    private val once = OnceEach()

    @Test
    fun aCodeThatStaysIsToldOnce() {
        assertEquals(listOf(0L), (0L..20_000L step 100).filter { once.isNew("a", it) })
    }

    @Test
    fun aFewBadPicturesDoNotTellItAgain() {
        assertEquals(listOf(true, false, false), listOf(0L, 1_999L, 3_998L).map { once.isNew("a", it) })
    }

    @Test
    fun afterTwoSecondsAwayItIsToldAgain() {
        assertEquals(listOf(true, true), listOf(0L, 2_000L).map { once.isNew("a", it) })
    }

    @Test
    fun afterAnotherCodeItIsToldAgain() {
        assertEquals(listOf(true, true, true), listOf("a" to 0L, "b" to 100L, "a" to 200L).map { (text, now) -> once.isNew(text, now) })
    }
}
